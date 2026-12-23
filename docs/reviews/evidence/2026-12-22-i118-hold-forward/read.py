"""Read the Tile Space, blocked hint and nudges in each sampled frame by comparing it with one-press reference frames."""
import json, sys
from pathlib import Path
from PIL import Image, ImageChops

HERE = Path(__file__).resolve().parent
TILES = [288, 265, 242, 219, 196, 173, 150, 127]
DOCK = (1006, 48, 1366, 378)
STATUS, IMAGE = (0, 220, 360, 238), (8, 25, 352, 219)


def differs(a, b):
    return ImageChops.difference(a, b).getbbox() is not None


def read(side, case):
    ref = [Image.open(HERE / f"runs/{side}-manual/at{i}.png").convert("RGB").crop(DOCK) for i in range(9)]
    status = [r.crop(STATUS) for r in ref[:8]]
    wall = ref[8].crop(IMAGE)
    folder = HERE / "runs" / f"{side}-{case}"
    log = [json.loads(line) for line in (folder / "actions.jsonl").read_text().splitlines()]
    keys = [(e["ms"], e["event"], e["key"]) for e in log if e["event"] in ("down", "up")]
    begin = keys[0][0]
    out, tile, leaning = [], None, False
    for e in (e for e in log if e["event"] == "frame"):
        dock = Image.open(folder / "frames" / f"{e['i']:04}.png").convert("RGB")
        found = next((TILES[i] for i, s in enumerate(status) if not differs(dock.crop(STATUS), s)), None)
        if found is None:
            raise SystemExit(f"frame {e['i']}: unread status")
        if found != tile:
            out.append((e["at"] - begin, f"#{found}")); tile = found; arrived = False
        moved = differs(dock.crop(IMAGE), wall)
        if tile == 127:
            arrived = arrived or not moved
            if arrived and moved and not leaning:
                out.append((e["at"] - begin, "nudge"))
            leaning = arrived and moved
    events = sorted(out + [(ms - begin, f"{key} {what}") for ms, what, key in keys])
    ats = [e["at"] for e in log if e["event"] == "frame"]
    gaps = sorted(b - a for a, b in zip(ats, ats[1:]))
    return {"side": side, "case": case, "median_sample_gap_ms": gaps[len(gaps) // 2], "events": events}


if __name__ == "__main__":
    print(json.dumps(read(*sys.argv[1:])))
