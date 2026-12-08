#!/usr/bin/env python3
"""Regenerate the app icon using the in-app cube geometry (requires Pillow and macOS iconutil)."""
from pathlib import Path
import subprocess
import tempfile
from PIL import Image, ImageDraw

root = Path(__file__).resolve().parent.parent
# Matches draw_logo in native/openvm-desktop/src/main.rs.
points = [(2, 8), (12, 2), (22, 8), (22, 20), (12, 26), (2, 20), (12, 14)]
edges = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0), (0, 6), (2, 6), (4, 6)]
scale = 4
canvas = Image.new('RGBA', (1024 * scale, 1024 * scale))
draw = ImageDraw.Draw(canvas)
draw.rounded_rectangle((48 * scale, 48 * scale, 976 * scale, 976 * scale), radius=208 * scale, fill=(16, 18, 22, 255))
coords = [((512 + (x - 12) * 27) * scale, (512 + (y - 14) * 27) * scale) for x, y in points]
width = round(1.4 * 27 * scale)
for a, b in edges:
    draw.line([coords[a], coords[b]], fill=(153, 192, 255, 255), width=width)
for x, y in coords:
    r = width / 2
    draw.ellipse((x-r, y-r, x+r, y+r), fill=(153, 192, 255, 255))
icon = canvas.resize((1024, 1024), Image.Resampling.LANCZOS)
icon.save(root / 'assets/openvm-icon.png')
with tempfile.TemporaryDirectory() as temporary:
    iconset = Path(temporary) / 'OpenVM.iconset'
    iconset.mkdir()
    for size in (16, 32, 128, 256, 512):
        for density in (1, 2):
            suffix = '@2x' if density == 2 else ''
            icon.resize((size * density, size * density), Image.Resampling.LANCZOS).save(iconset / f'icon_{size}x{size}{suffix}.png')
    subprocess.run(['iconutil', '-c', 'icns', str(iconset), '-o', str(root / 'assets/openvm.icns')], check=True)
