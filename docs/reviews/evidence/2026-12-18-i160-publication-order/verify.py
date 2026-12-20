"""Compare the native evidence to a fixed two-map expectation. No production imports."""
import hashlib
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent
MANIFEST = ROOT / "screenshots.sha256"
ARCHIVED = set(MANIFEST.read_text().splitlines()) if MANIFEST.is_file() else None
SEED = (ROOT / "seed.json").read_bytes()
assert hashlib.sha256(SEED).hexdigest() == "055d1b3ef8166d54e4dfc2cbc0c08f53a6922a7638472ebbdee79d4f19291948"
EXPECTED = json.loads(SEED)
assert [m["id"] for m in EXPECTED["maps"]] == [7, 16]
assert [m["records"]["spatial"]["dimensions"]["wall_height_mm"] for m in EXPECTED["maps"]] == [3000, 3000]
EXPECTED["maps"][0]["records"]["spatial"]["dimensions"]["wall_height_mm"] = 3750


def require(condition, where):
    if not condition:
        raise ValueError(where)


def drawn(row):
    return tuple(sorted(s for s in row["labels"] if s.startswith(("Wall height:", "Revision ")) or s in ("Saved", "• Unsaved")))


OLD = tuple(sorted(["Wall height: 3.000 m", "Revision 0", "Saved"]))
NEW = tuple(sorted(["Wall height: 3.750 m", "Revision 1", "• Unsaved"]))
SAVED = tuple(sorted(["Wall height: 3.750 m", "Revision 1", "Saved"]))


def state(row):
    return row["mm"], row["revision"], row["unsaved"]


def trace(events):
    phases = [r["phase"] for r in events]
    actions = [r for r in events if r["phase"] not in ("frame", "pass")]
    require([r["phase"] for r in actions] == ["apply", "call", "commit", "return", "save"], actions)
    apply, call, commit, returned, save = actions
    require(all((r["map"], r["mm"]) == (7, 3750) for r in actions[:-1]), actions)
    require(apply["text"] == "3.750" and apply["prompt"] == 1, apply)
    require((call["revision"], call["unsaved"]) == (0, False), call)
    require(state(commit) == state(returned) == (3750, 1, True), actions)
    require(returned["result"] == "Ok(true)" and returned["egui"] == call["egui"], returned)
    before = events[:phases.index("save")]
    frames = []
    passes = []
    previous_pass = -1
    for row in before:
        if row["phase"] == "pass":
            require(row["pass"] == previous_pass + 1, row)
            previous_pass = row["pass"]
            passes.append(row["egui"])
        elif row["phase"] == "frame":
            require(passes and passes == [len(frames)] * row["passes"], (passes, row))
            require(not frames or row["frame"] == frames[-1]["frame"] + 1, row)
            frames.append(row)
            passes = []
        elif "egui" in row:
            require(passes and row["egui"] == passes[-1], row)
    require(not passes, ("partial frame before save", passes))
    n = apply["egui"]
    require(0 < n < len(frames), "missing Apply frame")
    ready = frames[n-1]
    require(ready["modal_drawn"] and ready["modal_next"] and "Apply" in ready["labels"], ready)
    require(drawn(ready) == OLD and state(ready) == (3000, 0, False), ready)
    require(any(not f["modal_drawn"] and drawn(f) == OLD for f in frames[:n-1]), "no initial clean frame")
    for f in frames[n-1:]:
        require(f["active"] == f["selected"] == 7 and f["peer"] == 3000, f)
        require(f["focused"] and f["prompt"] == 1 and f["message"] is None, f)
        require(f["modal_drawn"] == ("Apply" in f["labels"]) == ("Cancel" in f["labels"]), f)
    first = next(i for i in range(n, len(frames)) if not frames[i]["modal_drawn"])
    closed = frames[first:]
    require(len(closed) >= 2 and all(not r["modal_drawn"] and not r["modal_next"] for r in closed), closed[:2])
    require(all(not r["modal_next"] for r in frames[n:]), frames[n])
    stale = [r for r in closed if drawn(r) != NEW or state(r) != (3750, 1, True)]
    require(drawn(closed[-1]) == NEW and state(closed[-1]) == (3750, 1, True), closed[-1])
    after = next(r for r in events[phases.index("save")+1:] if r["phase"] == "frame")
    require(drawn(after) == SAVED and state(after) == (3750, 1, False), after)
    require(after["message"].startswith("Saved ") and after["frame"] == frames[-1]["frame"]+1, after)
    return dict(order="FAIL" if stale else "PASS", apply=frames[n]["frame"], call=frames[call["egui"]]["frame"],
                first_closed=closed[0]["frame"], first_labels=drawn(closed[0]), save=after["frame"],
                checked=len(closed), stale=[r["frame"] for r in stale])


def check(run):
    side = run.name.split("-")[0]
    require((run/"pre-save.json").read_bytes() == SEED, "early disk change")
    require(json.loads((run/"project/project.json").read_bytes()) == EXPECTED, "wrong saved project")
    actions = [json.loads(s) for s in (run/"actions.jsonl").read_text().splitlines()]
    require([r["at"] for r in actions if r["event"] == "click"] == [[1124,266],[477,398],[430,419]], "pointer input")
    require([x["pid"] for x in actions if x["event"] == "reaped"] == [x["pid"] for x in actions if x["event"] == "start"][::-1], "children")
    require(actions[-1]["event"] == "runtime removed", "runtime cleanup")
    captures = [r for r in actions if r["event"] == "capture"]
    require([r["name"] for r in captures] == ["0-before","1-ready","2-applied","3-saved"], "missing screen")
    for shot in captures:
        path = run / (shot["name"] + ".png")
        if ARCHIVED is not None:
            require(f'{shot["sha256"]}  {path.relative_to(ROOT)}' in ARCHIVED, shot)
            if shot["name"] in ("0-before", "3-saved"):
                continue
            path = ROOT / "runs" / path.name
        require(hashlib.sha256(path.read_bytes()).hexdigest() == shot["sha256"], shot)
    log = (run/f"editor-{side}.log").read_text()
    events = [json.loads(s[5:]) for s in log.splitlines() if s.startswith("I160 ")]
    if side == "stock":
        require(not events, "unexpected log")
        result = dict(order="unobserved")
    else:
        result = trace(events)
        if side == "observed":
            require(result["order"] == "PASS" and result["apply"] == result["call"], result)
        elif side == "deferred":
            require(result["order"] == "FAIL" and result["call"] == result["apply"]+1, result)
            require(result["stale"] == [result["first_closed"]] and result["first_labels"] == OLD, result)
        else:
            raise ValueError(side)
    return dict(run=run.name, saved="PASS", **result)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("enable assertions")
    names = sys.argv[1:] or [f"{s}-{i}" for s in ("stock", "observed", "deferred") for i in range(1,6)]
    for name in names:
        print(json.dumps(check(ROOT/"runs"/name), ensure_ascii=False), flush=True)
