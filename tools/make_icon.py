"""Regenerates src/DesktopOrganizer/app.ico. Requires Pillow: pip install pillow"""
from pathlib import Path

from PIL import Image, ImageDraw

S = 256
img = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(img)

# Background: a rounded "screen".
d.rounded_rectangle((8, 8, S - 8, S - 8), radius=44, fill=(37, 99, 235, 255))

# Left column: folders (yellow). Right column: files (white). Middle stays empty.
tile, gap, top = 44, 14, 40
for row in range(3):
    y = top + row * (tile + gap)
    # Folder: tab + body.
    x = 36
    d.rounded_rectangle((x, y + 6, x + tile + 8, y + tile), radius=6, fill=(250, 204, 21, 255))
    d.rounded_rectangle((x, y, x + 22, y + 12), radius=4, fill=(250, 204, 21, 255))
    # File: page with a folded corner.
    x = S - 36 - tile
    d.polygon([(x, y), (x + tile - 14, y), (x + tile, y + 14), (x + tile, y + tile), (x, y + tile)],
              fill=(255, 255, 255, 255))
    d.polygon([(x + tile - 14, y), (x + tile - 14, y + 14), (x + tile, y + 14)], fill=(191, 219, 254, 255))

out = Path(__file__).resolve().parent.parent / "src" / "DesktopOrganizer" / "app.ico"
img.save(out, sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)])
print("wrote", out)
