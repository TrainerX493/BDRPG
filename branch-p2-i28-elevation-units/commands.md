# Replay the stock native captures

Use [the exact before and after commits](replay.json) and the same [fixtures and tapes](checksums.json) on both sides. From a fresh replay directory per release, copy the packet's `inputs/` and `tours/` there, then set `EDITOR` to that release's stock binary. Use an isolated, input-free native compositor with the recorded settings. Run one release at a time. These are the exact stock capture commands recorded for each release.

```bash
# Run once per exact pinned release on a fresh replay directory.
# Copy the packet's inputs/ and tours/ here first. Set EDITOR to its stock release path.
set -eu
: "${EDITOR:?Set EDITOR to the approved stock release}"
mkdir raw
"$EDITOR" inputs/culvert --map 1 --elevation 12 --view 4.5,3.5,32 --size 1366x768 --scale 1.5 --theme light --color-elevations on --grid on --generated-walls on --capture raw/culvert-height.png
"$EDITOR" inputs/culvert --map 1 --elevation 12 --view 4.5,3.5,52 --size 1366x768 --scale 1 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/bridge.json raw/culvert
"$EDITOR" inputs/abbey --map 1 --elevation 4 --view 11.5,6.5,14 --size 1366x768 --scale 1.5 --theme light --color-elevations on --grid on --generated-walls on --capture raw/abbey-height.png
"$EDITOR" inputs/abbey --map 1 --elevation 4 --view 11.5,6.5,28 --size 1366x768 --scale 1 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/abbey.json raw/abbey
"$EDITOR" inputs/low-culvert --map 1 --elevation 12 --view 4.5,3.5,52 --size 1366x768 --scale 1 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/low-culvert.json raw/low-culvert
"$EDITOR" inputs/stepped-250 --map 1 --elevation -0.1 --view 1.5,1.75,33 --size 1280x720 --scale 1 --theme dark --color-elevations on --grid on --generated-walls on --capture raw/tick-minus.png
"$EDITOR" inputs/smooth-250 --map 1 --elevation 0.5 --view 1.5,1.75,33 --size 1280x720 --scale 1 --theme dark --color-elevations on --grid on --generated-walls on --capture raw/short-middle.png
"$EDITOR" inputs/stepped-250 --map 1 --elevation 0 --view 1.5,1.75,33 --size 1760x1000 --scale 1.9541985 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/stepped-250.json raw/stepped-250
"$EDITOR" inputs/smooth-250 --map 1 --elevation 0 --view 1.5,1.75,33 --size 1760x1000 --scale 1.9541985 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/smooth-250.json raw/smooth-250
"$EDITOR" inputs/ruler-250 --map 1 --elevation 0 --view 1.5,1.75,33 --size 1760x1000 --scale 1.9541985 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/stepped-250.json raw/ruler-250
"$EDITOR" inputs/stepped-300 --map 1 --elevation 0 --view 1.5,1.75,33 --size 1760x1000 --scale 1.9541985 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/stepped-300.json raw/stepped-300
"$EDITOR" inputs/smooth-300 --map 1 --elevation 0 --view 1.5,1.75,33 --size 1760x1000 --scale 1.9541985 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/smooth-300.json raw/smooth-300
"$EDITOR" inputs/ruler-300 --map 1 --elevation 0 --view 1.5,1.75,33 --size 1760x1000 --scale 1.9541985 --theme dark --color-elevations on --grid on --generated-walls on --tour tours/stepped-300.json raw/ruler-300
```

## Reconstruct and compare the original traces

Each `traces/*.json` stores the original UTF-8 JSONL lines as JSON **strings**, with the LF still at the end of each string. Join those strings and encode UTF-8. Do not parse and reserialize the inner records: doing so could change spacing, key order, or the final newline. `raw_sha256` is the SHA-256 of the reconstructed raw trace, not the surrounding JSON. The [file manifest](checksums.json) hashes the JSON files as packaged.

Run the following **from this evidence folder**. With no positional arguments between `-` and `<<`, it verifies all nine packaged traces. To compare both new recordings, put their replay directories there; each directory must contain `raw/<case>/trace.jsonl`. Nothing is written.

```bash
python3 -IB - <<'PY'
import hashlib
import json
import sys
from pathlib import Path

replay = json.loads(Path("replay.json").read_text(encoding="utf-8"))
assert len(replay["raw_traces"]) == 9
for case, reference in replay["raw_traces"].items():
    packed = json.loads(Path(reference["path"]).read_text(encoding="utf-8"))
    assert packed["encoding"] == "UTF-8"
    assert packed["line_endings"] == "LF" and packed["trailing_lf"] is True
    assert len(packed["lines"]) == packed["line_count"] == reference["frames"]
    assert all(isinstance(line, str) and line.endswith("\n") for line in packed["lines"])
    raw = "".join(packed["lines"]).encode("utf-8")
    assert len(raw) == packed["raw_bytes"] == reference["raw_bytes"]
    assert hashlib.sha256(raw).hexdigest() == packed["raw_sha256"] == reference["sha256"]
    for directory in sys.argv[1:]:
        assert (Path(directory) / "raw" / case / "trace.jsonl").read_bytes() == raw, case
    print(case, packed["line_count"], packed["raw_sha256"])
PY
```
