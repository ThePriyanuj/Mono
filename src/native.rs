//! Small Windows boundary: tray, global shortcut, dark system frame and startup registration.
use std::{ffi::OsStr, os::windows::ffi::OsStrExt, path::Path, sync::{OnceLock, mpsc::Sender}};
use crate::i18n;
use windows_sys::Win32::{Foundation::*, System::{LibraryLoader::{GetModuleHandleW, GetProcAddress}, Threading::*, Registry::*},
    UI::{WindowsAndMessaging::*, Shell::*, Input::KeyboardAndMouse::*, Controls::MARGINS}, Graphics::{Dwm::*, Gdi::*}};

pub enum Event { Show, Quit }
static EVENTS: OnceLock<Sender<Event>> = OnceLock::new();
static TASKBAR_CREATED: OnceLock<u32> = OnceLock::new();
const CLASS: &str = "MonoMessageWindow";
const TRAY_MESSAGE: u32 = WM_APP + 31;
const SHOW_MESSAGE: u32 = WM_APP + 32;
pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> { s.as_ref().encode_wide().chain(Some(0)).collect() }
pub fn error(message: &str) {
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(i18n::message(message)).as_ptr(), wide("Mono").as_ptr(), MB_OK | MB_ICONERROR); }
}

pub struct Instance(HANDLE);
impl Instance {
    pub fn claim(show_existing: bool) -> Result<Option<Self>, String> {
        unsafe { SetLastError(0); }
        let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, wide("Local\\Mono.Native.SingleInstance.v1").as_ptr()) };
        if mutex.is_null() { return Err(i18n::t("无法建立程序实例锁。").into()); }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            let hwnd = unsafe { FindWindowW(wide(CLASS).as_ptr(), std::ptr::null()) };
            if !hwnd.is_null() {
                if show_existing { unsafe { PostMessageW(hwnd, SHOW_MESSAGE, 0, 0); } }
                unsafe { CloseHandle(mutex); }
                return Ok(None);
            }
        }
        Ok(Some(Self(mutex)))
    }
}
impl Drop for Instance { fn drop(&mut self) { unsafe { CloseHandle(self.0); } } }

pub struct Bridge { hwnd: HWND, pub hotkey: bool }
impl Bridge {
    pub fn new(sender: Sender<Event>) -> Result<Self, String> {
        let _ = EVENTS.set(sender);
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let class_name = wide(CLASS);
            let mut class: WNDCLASSW = std::mem::zeroed();
            class.lpfnWndProc = Some(window_proc);
            class.hInstance = instance;
            class.lpszClassName = class_name.as_ptr();
            RegisterClassW(&class);
            // A hidden top-level tool window also receives Explorer's TaskbarCreated broadcast.
            let _ = TASKBAR_CREATED.set(RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()));
            let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW, class_name.as_ptr(), class_name.as_ptr(), WS_POPUP,
                0, 0, 0, 0, std::ptr::null_mut(), std::ptr::null_mut(), instance, std::ptr::null());
            if hwnd.is_null() { return Err(i18n::t("无法建立托盘消息窗口。").into()); }
            add_tray(hwnd);
            let hotkey = RegisterHotKey(hwnd, 0x544E, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x54) != 0;
            Ok(Self { hwnd, hotkey })
        }
    }
    pub fn retry_hotkey(&mut self) {
        if !self.hotkey {
            self.hotkey = unsafe { RegisterHotKey(self.hwnd, 0x544E, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x54) != 0 };
        }
    }
    pub fn tooltip(&self, message: &str) {
        unsafe {
            let mut icon: NOTIFYICONDATAW = std::mem::zeroed();
            icon.cbSize = std::mem::size_of_val(&icon) as u32;
            icon.hWnd = self.hwnd; icon.uID = 1; icon.uFlags = NIF_TIP;
            put_tip(&mut icon, message); Shell_NotifyIconW(NIM_MODIFY, &icon);
        }
    }
}
unsafe fn add_tray(hwnd: HWND) {
    unsafe {
        let mut icon: NOTIFYICONDATAW = std::mem::zeroed();
        icon.cbSize = std::mem::size_of_val(&icon) as u32;
        icon.hWnd = hwnd; icon.uID = 1; icon.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        icon.uCallbackMessage = TRAY_MESSAGE;
        let cx_sm = GetSystemMetrics(SM_CXSMICON);
        let cy_sm = GetSystemMetrics(SM_CYSMICON);
        icon.hIcon = LoadImageW(GetModuleHandleW(std::ptr::null()), 1usize as _, IMAGE_ICON, cx_sm, cy_sm, LR_SHARED) as _;
        if icon.hIcon.is_null() { icon.hIcon = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION); }
        put_tip(&mut icon, i18n::t("Mono · 专注此刻"));
        Shell_NotifyIconW(NIM_ADD, &icon);
    }
}
fn put_tip(icon: &mut NOTIFYICONDATAW, message: &str) {
    // NOTIFYICONDATAW is packed on x86. Build the text in an aligned local array.
    let mut tip = [0u16; 128];
    for (target, value) in tip.iter_mut().take(127).zip(message.encode_utf16()) { *target = value; }
    icon.szTip = tip;
}
impl Drop for Bridge {
    fn drop(&mut self) { unsafe {
        UnregisterHotKey(self.hwnd, 0x544E);
        let mut icon: NOTIFYICONDATAW = std::mem::zeroed();
        icon.cbSize = std::mem::size_of_val(&icon) as u32; icon.hWnd = self.hwnd; icon.uID = 1;
        Shell_NotifyIconW(NIM_DELETE, &icon); DestroyWindow(self.hwnd);
    } }
}
unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        if message != 0 && TASKBAR_CREATED.get().is_some_and(|id| *id == message) { add_tray(hwnd); return 0; }
        if message == SHOW_MESSAGE || message == WM_HOTKEY {
            if let Some(sender) = EVENTS.get() { let _ = sender.send(Event::Show); }
            return 0;
        }
        if message == TRAY_MESSAGE {
            let event = l as u32 & 0xffff;
            if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK || event == 0x400 {
                if let Some(sender) = EVENTS.get() { let _ = sender.send(Event::Show); }
            } else if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
                let menu = CreatePopupMenu();
                AppendMenuW(menu, MF_STRING, 1, wide(i18n::t("打开 Mono")).as_ptr());
                AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
                AppendMenuW(menu, MF_STRING, 2, wide(i18n::t("退出")).as_ptr());
                let mut point: POINT = std::mem::zeroed(); GetCursorPos(&mut point);
                SetForegroundWindow(hwnd);
                let selection = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
                    point.x, point.y, 0, hwnd, std::ptr::null());
                DestroyMenu(menu);
                if let Some(sender) = EVENTS.get() {
                    if selection == 1 { let _ = sender.send(Event::Show); }
                    if selection == 2 { let _ = sender.send(Event::Quit); }
                }
                PostMessageW(hwnd, WM_NULL, 0, 0);
            }
            return 0;
        }
        DefWindowProcW(hwnd, message, w, l)
    }
}

pub fn hwnd(window: &slint::Window) -> Option<HWND> {
    use raw_window_handle::HasWindowHandle;
    let provider = window.window_handle();
    match provider.window_handle().ok()?.as_raw() {
        raw_window_handle::RawWindowHandle::Win32(handle) => Some(handle.hwnd.get() as HWND), _ => None,
    }
}
pub struct FramePalette {
    pub dark: bool,
    pub caption: slint::Color,
    pub text: slint::Color,
    pub border: slint::Color,
}
fn color_ref(color: slint::Color) -> u32 {
    // Windows COLORREF is 0x00BBGGRR, unlike Slint's ARGB representation.
    color.red() as u32 | (color.green() as u32) << 8 | (color.blue() as u32) << 16
}
pub fn apply_mini_transparent_layered(hwnd: HWND) {
    unsafe {
        // 1. Remove titlebar, borders, resize handles, and minimize/maximize buttons
        let mut style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        style &= !(WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU | WS_BORDER | WS_DLGFRAME);
        style |= WS_POPUP;
        SetWindowLongPtrW(hwnd, GWL_STYLE, style as _);
        // 2. Add WS_EX_LAYERED (for color keying) and WS_EX_TOOLWINDOW (hide from taskbar)
        let mut ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        ex_style &= !(WS_EX_WINDOWEDGE | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE | WS_EX_DLGMODALFRAME | WS_EX_APPWINDOW);
        ex_style |= WS_EX_TOOLWINDOW | WS_EX_LAYERED;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style as _);
        // 3. Disable Windows 11 rounded corners and default DWM drop shadow halos
        let ncrp_disabled: i32 = 1;
        DwmSetWindowAttribute(hwnd, 2 /* DWMWA_NCRENDERING_POLICY */, (&ncrp_disabled as *const i32).cast(), 4);
        let border_none: u32 = 0xFFFFFFFE; // DWMWA_COLOR_NONE
        DwmSetWindowAttribute(hwnd, 34 /* DWMWA_BORDER_COLOR */, (&border_none as *const u32).cast(), 4);
        let corner_square: i32 = 1; // DWMWCP_DONOTROUND
        DwmSetWindowAttribute(hwnd, 33 /* DWMWA_WINDOW_CORNER_PREFERENCE */, (&corner_square as *const i32).cast(), 4);
        let zero_margins = MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 0, cyBottomHeight: 0 };
        DwmExtendFrameIntoClientArea(hwnd, &zero_margins);
        // 4. Update window frame
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            0, 0, 0, 0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
        // 5. COLOR KEY TRANSPARENCY:
        // 0x00010101 = COLORREF for RGB(1, 1, 1) (#010101 in Slint).
        // LWA_COLORKEY tells Windows to make every pixel matching this color 100% transparent.
        SetLayeredWindowAttributes(hwnd, 0x00010101, 0, LWA_COLORKEY);
    }
}

pub fn apply_mini_layered(window: &slint::Window) {
    let Some(hwnd) = hwnd(window) else { return; };
    apply_mini_transparent_layered(hwnd);
}

pub fn theme_frame(window: &slint::Window, owner: Option<HWND>, palette: FramePalette) {
    let Some(hwnd) = hwnd(window) else { return; };
    unsafe {
        if !GetPropW(hwnd, wide(MINI_FRAME).as_ptr()).is_null() {
            apply_mini_layered(window);
            return;
        }
        set_window_icon(hwnd);
        let dark: i32 = palette.dark as i32;
        let color = color_ref(palette.caption);
        let border = color_ref(palette.border);
        let text = color_ref(palette.text);
        let corner: i32 = 1;
        // Prefer the current dark-frame attribute. Older Windows 10 builds
        // expose attribute 19 instead; unsupported attributes are harmless on 7.
        if DwmSetWindowAttribute(hwnd, 20, (&dark as *const i32).cast(), 4) < 0 {
            DwmSetWindowAttribute(hwnd, 19, (&dark as *const i32).cast(), 4);
        }
        DwmSetWindowAttribute(hwnd, 36, (&text as *const u32).cast(), 4);
        DwmSetWindowAttribute(hwnd, 35, (&color as *const u32).cast(), 4);
        DwmSetWindowAttribute(hwnd, 34, (&border as *const u32).cast(), 4);
        DwmSetWindowAttribute(hwnd, 33, (&corner as *const i32).cast(), 4);
        if let Some(owner) = owner { SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner as _); }
    }
}
pub fn initialize_process() {
    unsafe {
        let app_id = wide("PriyanujDas.Mono.Timer.v1");
        let _ = SetCurrentProcessExplicitAppUserModelID(app_id.as_ptr());
        SHChangeNotify(0x08000000 /* SHCNE_ASSOCCHANGED */, 0 /* SHCNF_IDLIST */, std::ptr::null(), std::ptr::null());
    }
}

#[repr(C)]
struct PROPERTYKEY {
    fmtid: windows_sys::core::GUID,
    pid: u32,
}

#[repr(C)]
struct PROPVARIANT {
    vt: u16,
    w_reserved1: u16,
    w_reserved2: u16,
    w_reserved3: u16,
    pwsz_val: *const u16,
    padding: [u8; 8],
}

pub fn set_window_relaunch_properties(hwnd: HWND) {
    unsafe {
        let Ok(exe_path) = std::env::current_exe() else { return; };
        let exe_str = exe_path.to_string_lossy();
        let icon_resource = format!("{},0", exe_str);

        let app_id_wide = wide("PriyanujDas.Mono.Timer.v1");
        let exe_wide = wide(&*exe_str);
        let name_wide = wide("Mono");
        let icon_wide = wide(&icon_resource);

        let iid_ipropertystore = windows_sys::core::GUID {
            data1: 0x886d8eeb, data2: 0x8cf2, data3: 0x4446,
            data4: [0x8d, 0x02, 0xcd, 0xba, 0x1d, 0xbd, 0xcf, 0x99]
        };
        let pkey_fmtid = windows_sys::core::GUID {
            data1: 0x9f4c2855, data2: 0x9f79, data3: 0x4b39,
            data4: [0xa8, 0xd0, 0xe1, 0xd4, 0x2d, 0xe1, 0xd5, 0xf3]
        };

        unsafe extern "system" {
            fn SHGetPropertyStoreForWindow(hwnd: HWND, riid: *const windows_sys::core::GUID, ppv: *mut *mut std::ffi::c_void) -> i32;
        }

        let mut store_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        if SHGetPropertyStoreForWindow(hwnd, &iid_ipropertystore, &mut store_ptr) == 0 && !store_ptr.is_null() {
            let vtbl = *(store_ptr as *const *const usize);
            let set_value: unsafe extern "system" fn(*mut std::ffi::c_void, *const PROPERTYKEY, *const PROPVARIANT) -> i32 = std::mem::transmute(*vtbl.add(6));
            let commit: unsafe extern "system" fn(*mut std::ffi::c_void) -> i32 = std::mem::transmute(*vtbl.add(7));
            let release: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32 = std::mem::transmute(*vtbl.add(2));

            let set_str = |pid: u32, wstr: &[u16]| {
                let key = PROPERTYKEY { fmtid: pkey_fmtid, pid };
                let var = PROPVARIANT {
                    vt: 31, // VT_LPWSTR
                    w_reserved1: 0, w_reserved2: 0, w_reserved3: 0,
                    pwsz_val: wstr.as_ptr(),
                    padding: [0; 8],
                };
                set_value(store_ptr, &key, &var);
            };

            set_str(5, &app_id_wide);    // PKEY_AppUserModel_ID
            set_str(2, &exe_wide);       // PKEY_AppUserModel_RelaunchCommand
            set_str(4, &name_wide);      // PKEY_AppUserModel_RelaunchDisplayNameResource
            set_str(3, &icon_wide);      // PKEY_AppUserModel_RelaunchIconResource

            commit(store_ptr);
            release(store_ptr);
        }
    }
}

pub fn set_window_icon(hwnd: HWND) {
    unsafe {
        let instance = GetModuleHandleW(std::ptr::null());
        let cx_big = GetSystemMetrics(SM_CXICON);
        let cy_big = GetSystemMetrics(SM_CYICON);
        let mut icon_big = LoadImageW(instance, 1usize as _, IMAGE_ICON, cx_big, cy_big, LR_SHARED);
        if icon_big.is_null() {
            icon_big = LoadIconW(std::ptr::null_mut(), IDI_APPLICATION);
        }
        if !icon_big.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as _, icon_big as _);
            SetClassLongPtrW(hwnd, -14 /* GCLP_HICON */, icon_big as _);
        }
        let cx_sm = GetSystemMetrics(SM_CXSMICON);
        let cy_sm = GetSystemMetrics(SM_CYSMICON);
        let mut icon_small = LoadImageW(instance, 1usize as _, IMAGE_ICON, cx_sm, cy_sm, LR_SHARED);
        if icon_small.is_null() {
            icon_small = icon_big;
        }
        if !icon_small.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as _, icon_small as _);
            SetClassLongPtrW(hwnd, -34 /* GCLP_HICONSM */, icon_small as _);
        }
        set_window_relaunch_properties(hwnd);
    }
}

pub fn show(window: &slint::Window) {
    let _ = window.show();
    if let Some(hwnd) = hwnd(window) {
        set_window_icon(hwnd);
        unsafe { ShowWindow(hwnd, SW_RESTORE); SetForegroundWindow(hwnd); }
    }
}

const FRAME_PROC: &str = "Mono.OriginalWindowProc";
const MINI_FRAME: &str = "Mono.MiniWindow";

// Keep a native resizable frame and DWM shadow/corners, while the client draws
// the caption. Each window stores its own previous procedure in a Win32 property.
pub fn configure_chrome(window: &slint::Window, mini: bool) {
    let Some(hwnd) = hwnd(window) else { return; };
    unsafe {
        if mini {
            SetPropW(hwnd, wide(MINI_FRAME).as_ptr(), 1usize as HANDLE);
            apply_mini_layered(window);
        }
        if !GetPropW(hwnd, wide(FRAME_PROC).as_ptr()).is_null() { return; }
        let original = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
        if original == 0 || SetPropW(hwnd, wide(FRAME_PROC).as_ptr(), original as HANDLE) == 0 { return; }
        SetWindowLongPtrW(hwnd, GWLP_WNDPROC, frame_proc as *const () as _);
        if !mini {
            set_window_icon(hwnd);
            let mut ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
            ex_style &= !WS_EX_TOOLWINDOW;
            ex_style |= WS_EX_APPWINDOW;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style as _);
            let mut style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
            style |= WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;
            SetWindowLongPtrW(hwnd, GWL_STYLE, style as _);
            let margins = MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 1, cyBottomHeight: 0 };
            DwmExtendFrameIntoClientArea(hwnd, &margins);
            SetWindowPos(hwnd, std::ptr::null_mut(), 0, 0, 0, 0,
                SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }
}

unsafe extern "system" fn frame_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let original = GetPropW(hwnd, wide(FRAME_PROC).as_ptr());
        if original.is_null() { return DefWindowProcW(hwnd, message, w, l); }
        let original: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT = std::mem::transmute(original);
        if !GetPropW(hwnd, wide(MINI_FRAME).as_ptr()).is_null() {
            if message == WM_NCDESTROY {
                RemovePropW(hwnd, wide(FRAME_PROC).as_ptr());
                RemovePropW(hwnd, wide(MINI_FRAME).as_ptr());
            }
            if message == WM_ERASEBKGND {
                return 1;
            }
            if message == WM_NCPAINT {
                return 0;
            }
            if message == WM_NCACTIVATE {
                return 1;
            }
            return CallWindowProcW(Some(original), hwnd, message, w, l);
        }
        if message == WM_GETICON {
            let cx = if w == ICON_BIG as WPARAM { GetSystemMetrics(SM_CXICON) } else { GetSystemMetrics(SM_CXSMICON) };
            let cy = if w == ICON_BIG as WPARAM { GetSystemMetrics(SM_CYICON) } else { GetSystemMetrics(SM_CYSMICON) };
            let icon = LoadImageW(GetModuleHandleW(std::ptr::null()), 1usize as _, IMAGE_ICON, cx, cy, LR_SHARED);
            if !icon.is_null() {
                return icon as LRESULT;
            }
        }
        if message == WM_SETICON && l == 0 {
            return 0;
        }
        if message == WM_ERASEBKGND {
            return 1;
        }
        if message == WM_NCCALCSIZE && w != 0 {
            if IsZoomed(hwnd) != 0 {
                let mut info: MONITORINFO = std::mem::zeroed(); info.cbSize = std::mem::size_of_val(&info) as u32;
                if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) != 0 {
                    (*(l as *mut NCCALCSIZE_PARAMS)).rgrc[0] = info.rcWork;
                }
            }
            return 0;
        }
        // Both windows retain native edge/corner resize handling. Keeping this
        // in non-client hit testing avoids Slint pointer capture during resizing.
        if message == WM_NCHITTEST && IsZoomed(hwnd) == 0 {
            let mut rect: RECT = std::mem::zeroed(); GetWindowRect(hwnd, &mut rect);
            let x = (l as u32 & 0xffff) as i16 as i32;
            let y = ((l as u32 >> 16) & 0xffff) as i16 as i32;
            let dpi = window_dpi(hwnd);
            let border = system_metric_for_dpi(SM_CXSIZEFRAME, dpi) + system_metric_for_dpi(SM_CXPADDEDBORDER, dpi);
            let left = x < rect.left + border; let right = x >= rect.right - border;
            let top = y < rect.top + border; let bottom = y >= rect.bottom - border;
            let hit = match (left, right, top, bottom) {
                (true, _, true, _) => HTTOPLEFT, (_, true, true, _) => HTTOPRIGHT,
                (true, _, _, true) => HTBOTTOMLEFT, (_, true, _, true) => HTBOTTOMRIGHT,
                (true, _, _, _) => HTLEFT, (_, true, _, _) => HTRIGHT,
                (_, _, true, _) => HTTOP, (_, _, _, true) => HTBOTTOM, _ => HTCLIENT,
            };
            if hit != HTCLIENT { return hit as LRESULT; }
        }
        if message == WM_NCHITTEST { return HTCLIENT as LRESULT; }
        if message == WM_NCDESTROY {
            RemovePropW(hwnd, wide(FRAME_PROC).as_ptr()); RemovePropW(hwnd, wide(MINI_FRAME).as_ptr());
        }
        CallWindowProcW(Some(original), hwnd, message, w, l)
    }
}

pub fn caption_action(window: &slint::Window, action: &str) {
    let Some(hwnd) = hwnd(window) else { return; };
    unsafe {
        match action {
            "minimize" => { ShowWindow(hwnd, SW_MINIMIZE); }
            "maximize" => { ShowWindow(hwnd, if IsZoomed(hwnd) != 0 { SW_RESTORE } else { SW_MAXIMIZE }); }
            _ => {}
        }
    }
}
pub fn maximized(window: &slint::Window) -> bool { hwnd(window).is_some_and(|hwnd| unsafe { IsZoomed(hwnd) != 0 }) }

type DpiForWindow = unsafe extern "system" fn(HWND) -> u32;
type MetricForDpi = unsafe extern "system" fn(i32, u32) -> i32;
struct DpiApis { window: Option<DpiForWindow>, metric: Option<MetricForDpi> }
fn dpi_apis() -> &'static DpiApis {
    static APIS: OnceLock<DpiApis> = OnceLock::new();
    APIS.get_or_init(|| unsafe {
        let module = GetModuleHandleW(wide("user32.dll").as_ptr());
        DpiApis {
            window: GetProcAddress(module, c"GetDpiForWindow".as_ptr().cast())
                .map(|function| std::mem::transmute::<unsafe extern "system" fn() -> isize, DpiForWindow>(function)),
            metric: GetProcAddress(module, c"GetSystemMetricsForDpi".as_ptr().cast())
                .map(|function| std::mem::transmute::<unsafe extern "system" fn() -> isize, MetricForDpi>(function)),
        }
    })
}
fn window_dpi(hwnd: HWND) -> u32 {
    unsafe {
        if let Some(function) = dpi_apis().window { return function(hwnd).max(96); }
        let dc = GetDC(hwnd);
        if dc.is_null() { return 96; }
        let dpi = GetDeviceCaps(dc, LOGPIXELSX as i32).max(96) as u32;
        ReleaseDC(hwnd, dc);
        dpi
    }
}
fn system_metric_for_dpi(metric: i32, dpi: u32) -> i32 {
    unsafe {
        if let Some(function) = dpi_apis().metric { function(metric, dpi) }
        else { GetSystemMetrics(metric) }
    }
}

pub fn pointer_position(window: &slint::Window) -> Option<slint::LogicalPosition> {
    let hwnd = hwnd(window)?;
    unsafe {
        let mut point: POINT = std::mem::zeroed();
        if GetCursorPos(&mut point) == 0 || ScreenToClient(hwnd, &mut point) == 0 { return None; }
        let scale = window.scale_factor().max(0.1);
        Some(slint::LogicalPosition::new(point.x as f32 / scale, point.y as f32 / scale))
    }
}

pub fn place_mini(window: &slint::Window, parent: &slint::Window) {
    let Some(parent_hwnd) = hwnd(parent) else { return; };
    unsafe {
        let mut info: MONITORINFO = std::mem::zeroed(); info.cbSize = std::mem::size_of_val(&info) as u32;
        if GetMonitorInfoW(MonitorFromWindow(parent_hwnd, MONITOR_DEFAULTTONEAREST), &mut info) == 0 { return; }
        let scale = window.scale_factor();
        let size = window.size();
        let margin_top = (24.0 * scale) as i32;
        let work_width = info.rcWork.right - info.rcWork.left;
        let x = (info.rcWork.left + (work_width - size.width as i32) / 2)
            .clamp(info.rcWork.left, (info.rcWork.right - size.width as i32).max(info.rcWork.left));
        let y = (info.rcWork.top + margin_top)
            .clamp(info.rcWork.top, (info.rcWork.bottom - size.height as i32).max(info.rcWork.top));
        window.set_position(slint::PhysicalPosition::new(x, y));
    }
}

pub fn startup(enabled: bool) -> Result<(), String> {
    let executable = if enabled { Some(std::env::current_exe().map_err(|e| e.to_string())?) } else { None };
    unsafe {
        let mut key: HKEY = std::ptr::null_mut();
        let result = RegCreateKeyExW(HKEY_CURRENT_USER, wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run").as_ptr(),
            0, std::ptr::null(), 0, KEY_SET_VALUE, std::ptr::null(), &mut key, std::ptr::null_mut());
        if result != 0 { return Err(i18n::t("无法修改开机启动设置。").into()); }
        let name = wide("Mono");
        let result = if enabled {
            let exe = executable.as_ref().unwrap();
            let command = wide(format!("\"{}\" --startup", exe.display()));
            RegSetValueExW(key, name.as_ptr(), 0, REG_SZ, command.as_ptr().cast(), (command.len() * 2) as u32)
        } else {
            RegDeleteValueW(key, name.as_ptr())
        };
        RegCloseKey(key);
        if enabled && result == 0 {
            // Enabling also clears this program's previous Task Manager disable flag.
            let approval = RegDeleteKeyValueW(HKEY_CURRENT_USER,
                wide("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run").as_ptr(), name.as_ptr());
            if approval != 0 && approval != ERROR_FILE_NOT_FOUND && approval != ERROR_PATH_NOT_FOUND {
                return Err(i18n::t("无法更新 Windows 的启动许可，请在任务管理器中启用 Mono。").into());
            }
        }
        if result == 0 || (!enabled && result == ERROR_FILE_NOT_FOUND) { Ok(()) }
        else { Err(i18n::t("未能保存开机启动设置。").into()) }
    }
}
pub fn startup_enabled() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false; };
    let expected = format!("\"{}\" --startup", exe.display());
    unsafe {
        let key = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        let name = wide("Mono");
        let mut size = 0u32;
        if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ,
            std::ptr::null_mut(), std::ptr::null_mut(), &mut size) != 0 || !(2..=65536).contains(&size) {
            return false;
        }
        let mut buffer = vec![0u16; (size as usize).div_ceil(2)];
        if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ,
            std::ptr::null_mut(), buffer.as_mut_ptr().cast(), &mut size) != 0 { return false; }
        let length = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
        let Ok(command) = String::from_utf16(&buffer[..length]) else { return false; };
        if !command.trim().eq_ignore_ascii_case(&expected) || !exe.is_file() { return false; }
        let mut approval = [0u8; 12]; let mut approval_size = approval.len() as u32;
        let result = RegGetValueW(HKEY_CURRENT_USER,
            wide("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run").as_ptr(),
            name.as_ptr(), RRF_RT_REG_BINARY, std::ptr::null_mut(), approval.as_mut_ptr().cast(), &mut approval_size);
        result == ERROR_FILE_NOT_FOUND || result == ERROR_PATH_NOT_FOUND || result == 0 && approval_size > 0 && approval[0] & 1 == 0
    }
}
pub fn open(path: &Path) {
    unsafe { ShellExecuteW(std::ptr::null_mut(), wide("open").as_ptr(), wide(path).as_ptr(),
        std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL); }
}
