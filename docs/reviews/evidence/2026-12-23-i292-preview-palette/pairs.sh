#!/usr/bin/env bash
# pairs.sh OUT DIR EVIDENCE_PY BEFORE AFTER: the PR's before and after pairs, from the captures of run.sh.
set -euo pipefail
out=$1 dir=$2
pair() { args+=(--pair "$1" "$out/before/$2.png" "$out/after/$2.png" "$3"); }
args=()
pair abbey-door tour-abbey/0018 "Lantern Abbey, Tile Space #242, facing the door: cool walls and checker floor, gold door frame. Tour frame 18, 1366x768 at scale 1."
pair door look-1366x768@1/00-play "A test room facing north: painted wall, door, automatic wall. 1366x768 at scale 1."
pair step look-1366x768@1/01-R "The same room facing east: an ordinary Step, now with a teal front."
pair stair look-1366x768@1/03-R "The same room facing west: a stair flight, now teal."
pair painting input/3-wall "Floors and a wall painted with the walk running: only the 3D picture differs between the builds."
pair light-theme tour-abbey-light/0018 "Lantern Abbey again, light theme at scale 1.5."
python3 "$3" --out "$dir" --title "Cooler Preview colors" --base "$4" --after "$5" "${args[@]}"
# evidence.py counts a pixel only when its brightness changes by a lot, and this change is mostly hue,
# so count every pixel that differs instead and leave its diff images out.
python3 - "$dir" <<'PY'
import json, shutil, sys
from pathlib import Path
import numpy as np
from PIL import Image
dir = Path(sys.argv[1])
manifest = json.loads((dir / "manifest.json").read_text())
manifest["diffThreshold"] = 1
for pair in manifest["pairs"]:
    a, b = (np.asarray(Image.open(dir / pair[side]).convert("RGB")) for side in ("before", "after"))
    pair["changedPercent"] = round(100 * float((a != b).any(axis=2).mean()), 2)
    pair.pop("diff", None)
    print(pair["name"], pair["changedPercent"])
(dir / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
shutil.rmtree(dir / "diff")
(dir / "report.html").unlink()
PY
