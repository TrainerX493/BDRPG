"""Stack the top of the editor for several brushes into one image per run (#228 evidence)."""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
LABEL = 90

def strip(run, frames, box, out):
    ims = [Image.open(HERE / "runs" / run / f"{f}.png").convert("RGB").crop(box) for f in frames]
    w, h = ims[0].size
    sheet = Image.new("RGB", (w + LABEL, len(ims) * (h + 6) - 6), (200, 40, 40))
    draw = ImageDraw.Draw(sheet)
    for i, (im, f) in enumerate(zip(ims, frames)):
        y = i * (h + 6)
        sheet.paste(im, (LABEL, y))
        draw.rectangle((0, y, LABEL - 1, y + h - 1), fill=(240, 240, 240))
        draw.text((8, y + 8), f.split("-", 1)[1].capitalize(), fill=(0, 0, 0))
    sheet.save(out)

CASES = [
    ("1280x720@1", ("0-floor", "1-erase", "7-select"), (200, 0, 940, 140)),
    ("1920x1080@1.5", ("0-floor", "1-erase", "7-select"), (300, 0, 1410, 210)),
    ("1366x768@1.5", ("0-floor", "3-door", "6-fill"), (160, 0, 960, 230)),
    ("2560x1440@1", ("0-floor", "1-erase", "6-fill"), (200, 0, 1400, 110)),
]
for size, frames, box in CASES:
    for side in ("before", "after"):
        strip(f"{side}-{size}", frames, box, HERE / "pairs" / f"{side}-{size}.png")
