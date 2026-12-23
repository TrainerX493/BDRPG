"""Compare the captures of steps.py's runs. Usage: python3 check.py OUT   (needs Pillow)

OUT holds the folders save, there, back, compare, looks@stairs, looks@ramps, landing@stairs and
landing@ramps.
"""
import json, sys
from pathlib import Path
from PIL import Image

out = Path(sys.argv[1])
ok = True


def pixels(path):
    return Image.open(path).convert("RGB").tobytes()


def check(what, good):
    global ok
    ok &= good
    print("ok  " if good else "FAIL", what)


for case in ("save", "there", "back", "compare", "looks@stairs", "looks@ramps", "landing@stairs", "landing@ramps"):
    result = json.loads((out / case / "result.json").read_text())
    check(f"{case}: {result['status']}, project {result['project_sha256'][:12]}", result["status"] == "passed")
    start = result["project_sha256"]
    if not case.endswith("@stairs"):
        saved = json.loads((out / "save/result.json").read_text())["project_sha256"]
        check(f"{case}: the project that was generated and saved", start == saved)

there = {p.stem.split("-", 2)[2]: p for p in sorted((out / "there").glob("there-*.png"))}
reverse = sorted((out / "there").glob("reverse-*.png"))
stops = [p.stem.split("-", 2)[2] for p in reverse]
check(f"there: {len(there)} different poses", len({pixels(p) for p in there.values()}) == len(there) == 20)
check(f"reverse: all {len(stops)} stops look exactly like the way there, whole window",
      len(stops) == 18 and all(pixels(p) == pixels(there[s]) for p, s in zip(reverse, stops)))
first = sorted((out / "back").glob("there-*.png"))
check(f"back: the way there looks the same in a second run ({len(first)} stops)",
      len(first) == 19 and all(pixels(p) == pixels(out / "there" / p.name) for p in first))
print("back stops:", " ".join(p.stem.split("-", 2)[2] for p in sorted((out / "back").glob("back-*.png"))))
sys.exit(not ok)
