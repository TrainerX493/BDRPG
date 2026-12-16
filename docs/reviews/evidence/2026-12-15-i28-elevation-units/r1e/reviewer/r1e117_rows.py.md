# r1e117_rows.py

R1e input. SHA-256: `5881a6d12a5f18b4363b7f62fd601e0d5e8df4f50867ae463aa2ef2072259162`. Read the [replay instructions](README.md).

```python
#!/usr/bin/env python3
"""#117 R1e: reproduce the guide and floor samples. Python 3 + Pillow.

python3 -IB r1e117_rows.py /path/to/branch-p2-i28-elevation-units
python3 -IB r1e117_rows.py /path/to/branch-p2-i28-elevation-units /path/to/after/raw

The 52 publicly packaged marks require only the first argument. Adding the
directory with the two extra original grade captures verifies all 56 marks:
smooth-300/0000.png and stepped-300/0000.png. Replay.json binds their SHA-256.
Use the matching originals for exact byte checks, not a fresh run.

This samples actual pixels at the recorded coordinates, not an independent
derivation of the camera projection. Adjacent guide intervals are measured
from those samples. The expected rows come from the packet's projection.
"""
import hashlib
import json
from pathlib import Path
import sys

from PIL import Image

assert 2 <= len(sys.argv) <= 3
packet = Path(sys.argv[1])
raw = Path(sys.argv[2]) if len(sys.argv) == 3 else None
replay = json.loads((packet / "replay.json").read_text())
assert replay["after"] == "f8d30eb66b1ddd857a077a91a732fde8766625ea"
errors = []
for case, receipt in replay["guide_row_receipts"].items():
    group = receipt["after"]
    if case in replay["written_pair_images"]:
        image = packet / replay["written_pair_images"][case]["after"]["full_capture"]
    else:
        assert case in ("smooth-300", "stepped-300")
        if raw is None:
            continue
        image = raw / case / "0000.png"
    frames = replay["settings_and_full_capture_hashes"][case]["after_frames"]
    assert hashlib.sha256(image.read_bytes()).hexdigest() == frames["0000"]["png"]
    with Image.open(image) as im:
        columns = [round(strip["column_px"]) for strip in group["strips"]]
        assert columns == ([1105, 1616] if case.startswith("ruler") else [1089])
        for x, strip in zip(columns, group["strips"]):
            marks = strip["marks"]
            for index, mark in marks.items():
                y = mark["observed"]["minimum_row"]
                red = [im.getpixel((x, y + dy))[0] for dy in range(-3, 4)]
                error = abs(y - mark["expected_row"])
                assert min(red) == red[3] and max(red) - min(red) >= 15 and error < .8, (
                    case, x, y, red, error
                )
                errors.append(error)
                print(case, x, index, y, red, round(error, 3))
            if case.startswith("ruler"):
                pitch = (marks["0"]["expected_row"] - marks["10"]["expected_row"]) / 10
                for n in range(10):
                    start = marks[str(n)]["observed"]["minimum_row"]
                    end = marks[str(n+1)]["observed"]["minimum_row"]
                    assert abs(start - end - pitch) < 1.2, (case, x, n, pitch)
        if group["contacts"]:
            heights = [point["contact_px"][1] for point in group["contacts"]]
            assert abs(heights[0] + heights[2] - 2 * heights[1]) <= 1
            interval = marks["0"]["expected_row"] - marks["1"]["expected_row"]
            assert abs(heights[0] - heights[2] - interval) < 1
            for point in group["contacts"]:
                pixel = im.getpixel(tuple(point["contact_px"]))
                for i, value in enumerate(point["floor_sample"]):
                    assert abs(pixel[i] - value) <= 2
assert len(errors) == (56 if raw else 52)
print(len(errors), "marks; maximum projection error in pixels", round(max(errors), 3))
```
