//! One embedded catalog for declarative UI, system integration and application messages.
use std::{collections::BTreeMap, sync::{OnceLock, atomic::{AtomicU8, Ordering}}};
static LANGUAGE: AtomicU8 = AtomicU8::new(0);
static CATALOG: OnceLock<BTreeMap<String, Vec<String>>> = OnceLock::new();
fn catalog() -> &'static BTreeMap<String, Vec<String>> {
    CATALOG.get_or_init(|| serde_json::from_str(include_str!("../i18n/messages.json")).expect("embedded language catalog"))
}
pub fn language() -> i32 { LANGUAGE.load(Ordering::Relaxed) as i32 }
pub fn select(value: i32) {
    let value = value.clamp(0, 3);
    LANGUAGE.store(value as u8, Ordering::Relaxed);
    let code = match value {
        0 => "zh_CN",
        1 => "zh_TW",
        2 => "en",
        3 => "hi",
        _ => "en",
    };
    let _ = slint::select_bundled_translation(code);
}
pub fn t(source: &str) -> &str {
    let language = language();
    if language == 0 { source }
    else {
        let idx = (language - 1) as usize;
        catalog().get(source)
            .and_then(|row| row.get(idx))
            .map(|s| s.as_str())
            .unwrap_or_else(|| {
                catalog().get(source)
                    .and_then(|row| row.get(1))
                    .map(|s| s.as_str())
                    .unwrap_or(source)
            })
    }
}
fn parts(template: &str) -> Vec<&str> {
    let mut result = Vec::new(); let mut remaining = template;
    while let Some(start) = remaining.find('{') {
        let Some(end) = remaining[start..].find('}') else { break; };
        result.push(&remaining[..start]); remaining = &remaining[start + end + 1..];
    }
    result.push(remaining); result
}
fn capture<'a>(template: &str, input: &'a str) -> Option<Vec<&'a str>> {
    let pieces = parts(template);
    if pieces.len() < 2 || pieces[0].is_empty() { return None; }
    let mut remaining = input.strip_prefix(pieces[0])?;
    let mut values = Vec::new();
    for piece in &pieces[1..] {
        if piece.is_empty() { values.push(remaining); remaining = ""; }
        else {
            let position = remaining.find(piece)?;
            values.push(&remaining[..position]); remaining = &remaining[position + piece.len()..];
        }
    }
    remaining.is_empty().then_some(values)
}
// Canonical and already displayed system messages can both be refreshed when language changes.
// Callers keep user-entered names outside this translation path.
pub fn message(input: &str) -> String {
    if catalog().contains_key(input) { return t(input).into(); }
    for (source, row) in catalog() {
        if row.iter().any(|value| value == input) { return t(source).into(); }
    }
    for (source, row) in catalog().iter().filter(|(source, _)| source.contains('{')) {
        let mut candidates = vec![source.as_str()];
        for item in row { candidates.push(item.as_str()); }
        for template in candidates {
            if let Some(values) = capture(template, input) {
                let target = parts(t(source));
                if target.len() != values.len() + 1 { continue; }
                let mut output = target[0].to_owned();
                for (value, next) in values.iter().zip(&target[1..]) { output.push_str(value); output.push_str(next); }
                return output;
            }
        }
    }
    input.into()
}
pub fn date(date: chrono::NaiveDate) -> String {
    let lang = language();
    if lang == 2 || lang == 3 {
        date.format("%b %d").to_string()
    } else {
        date.format("%m月%d日").to_string()
    }
}
pub fn weekday(index: usize) -> &'static str {
    let lang = language();
    if lang == 3 {
        ["सोमवार", "मंगलवार", "बुधवार", "गुरुवार", "शुक्रवार", "शनिवार", "रविवार"][index.min(6)]
    } else {
        t(["周一", "周二", "周三", "周四", "周五", "周六", "周日"][index.min(6)])
    }
}
