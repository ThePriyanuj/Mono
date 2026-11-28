"""Recreate the code-native Mono icon; requires Pillow only during asset creation."""
from pathlib import Path
from PIL import Image, ImageDraw
import math

assets = Path(__file__).resolve().parent.parent / 'assets'

# Aesthetic, high-contrast, pure Black and White SVG
svg = '''<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">
<rect x="4" y="4" width="248" height="248" rx="60" fill="#000000" stroke="#FFFFFF" stroke-opacity="0.15" stroke-width="2"/>
<path d="M 172 78 A 72 72 0 1 0 198 128" fill="none" stroke="#FFFFFF" stroke-width="16" stroke-linecap="round"/>
<rect x="108" y="37" width="40" height="11" rx="5.5" fill="#FFFFFF"/>
<path d="M128 95 V139 L157 157" fill="none" stroke="#FFFFFF" stroke-width="12" stroke-linecap="round" stroke-linejoin="round"/>
<circle cx="128" cy="139" r="8" fill="#FFFFFF"/>
<circle cx="193" cy="91" r="9" fill="#FFFFFF"/>
</svg>'''

assets.joinpath('logo.svg').write_text(svg, encoding='utf-8')
assets.joinpath('logo-light.svg').write_text(svg, encoding='utf-8')

def frame(size):
    # Use 4x super-sampling for pristine anti-aliasing
    scale = 4
    n = size * scale
    k = n / 256.0
    im = Image.new('RGBA', (n, n), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)

    def box(v):
        return tuple(round(x * k) for x in v)

    # 1. Background squircle in pure black with subtle white border
    d.rounded_rectangle(box((4, 4, 252, 252)), radius=round(60 * k), fill='#000000', outline=(255, 255, 255, 38), width=max(1, round(2 * k)))

    # 2. Outer stopwatch arc sweeping clockwise
    # Using small angular steps for perfectly smooth curve
    points = []
    # from angle -52 deg sweeping around clockwise to +30 deg
    for step in range(282):
        a = math.radians(-52 - step * 1.0)
        points.append((round((128 + 72 * math.cos(a)) * k), round((135 + 72 * math.sin(a)) * k)))

    d.line(points, fill='#FFFFFF', width=max(1, round(16 * k)), joint='curve')
    for x, y in [points[0], points[-1]]:
        r = 8 * k
        d.ellipse((x - r, y - r, x + r, y + r), fill='#FFFFFF')

    # 3. Stopwatch top pusher/crown
    d.rounded_rectangle(box((108, 37, 148, 48)), radius=5.5 * k, fill='#FFFFFF')

    # 4. Clock hands (vertical hour and angled minute)
    d.line([box((128, 95)), box((128, 139)), box((157, 157))], fill='#FFFFFF', width=max(1, round(12 * k)), joint='curve')
    for x, y in [(128, 95), (157, 157)]:
        d.ellipse(box((x - 6, y - 6, x + 6, y + 6)), fill='#FFFFFF')

    # 5. Center pivot hub
    d.ellipse(box((120, 131, 136, 147)), fill='#FFFFFF')

    # 6. Floating focus dot in the top-right notch
    d.ellipse(box((184, 82, 202, 100)), fill='#FFFFFF')

    return im.resize((size, size), Image.Resampling.LANCZOS)

# Standard Windows icon sizes (from 16px tray/taskbar up to 256px HiDPI)
sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
frames = [frame(size) for size in sizes]
frames[-1].save(assets / 'mono.ico', format='ICO', sizes=[(s, s) for s in sizes], append_images=frames[:-1])
frames[-1].save(assets / 'icon-preview.png')
print('Successfully generated black & white icons and logos')
