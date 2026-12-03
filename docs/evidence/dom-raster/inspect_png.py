"""Inspect the two acceptance artifacts; Pillow is an optional local prerequisite."""
import json
from pathlib import Path
from PIL import Image

before_path = Path('/private/tmp/tt-raster-component-before.png')
after_path = Path('/private/tmp/tt-raster-component-after.png')
before = Image.open(before_path).convert('RGBA')
after = Image.open(after_path).convert('RGBA')
assert before.size == after.size == (360, 200)
width, height = before.size
changed = [index for index, (left, right) in enumerate(zip(before.getdata(), after.getdata())) if left != right]
assert changed, 'click action did not change painted pixels'
xs = [index % width for index in changed]
ys = [index // width for index in changed]
assert before.getpixel((20, 20)) == (229, 248, 235, 255)
assert after.getpixel((20, 20)) == (255, 228, 230, 255)
report = {
    'dimensions': [width, height],
    'changed_pixels': len(changed),
    'compared_pixels': width * height,
    'changed_bounds_exclusive': [min(xs), min(ys), max(xs) + 1, max(ys) + 1],
    'before_background_rgba_at_20_20': list(before.getpixel((20, 20))),
    'after_background_rgba_at_20_20': list(after.getpixel((20, 20))),
    'outside_rgba_at_0_0': list(before.getpixel((0, 0))),
}
Path('/private/tmp/tt-raster-component-pixels.json').write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps(report, indent=2))
