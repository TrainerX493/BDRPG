"""Source-only #434 native-check --steps plan. Inputs are real private Sway pointer/key actions.

The operator calibrates points from the actual latest saved capture, not from old screen coordinates.
Only named stages/limited reveal and Tab actions are accepted. Every action receives a settled capture,
an unchanged-or-exact-expected saved file witness, and a durable acknowledgment. This does not infer
live revisions or focus from saved disk: inspect the actual pictures for those assertions.
"""
import copy
import hashlib
import json
import re
import time
from pathlib import Path

COMMON = ["brush", "outliner", "center"]
AFTER = ["ramp-east", "repeat-ramp", "undo", "redo", "save-ramp",
         "upper", "keyboard-step", "save-step"]
BLOCKED = ["map-list", "open-blocked", "blocked-outliner", "blocked-center",
           "blocked-ramp", "save-blocked"]
CLICKS = {"outliner", "center", "ramp-east", "repeat-ramp", "upper",
          "map-list", "open-blocked", "blocked-outliner", "blocked-center", "blocked-ramp"}
KEYS = {"brush": "Ctrl+Shift+D", "undo": "Ctrl+Z", "redo": "Ctrl+Y",
        "save-ramp": "Ctrl+S", "save-step": "Ctrl+S", "save-blocked": "Ctrl+S",
        "keyboard-step": "Enter", "tab": "Tab", "shift-tab": "Shift+Tab"}
SAVES = {"save-ramp": (1, "ramp"), "save-step": (1, "step"), "save-blocked": (2, "ramp")}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def json_document(data):
    def unique(pairs):
        result = {}
        for k, v in pairs:
            if k in result:
                raise AssertionError(f"duplicate JSON field {k}")
            result[k] = v
        return result
    return json.loads(data, object_pairs_hook=unique)

def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()

def atomic_json(path, value):
    pending = path.with_suffix(path.suffix + ".partial")
    pending.write_text(json.dumps(value, indent=2) + "\n")
    pending.replace(path)

def run(c):
    match = re.fullmatch(r"(before|after)-(1280x720|1366x768)-(1|1\.5)", c.out.name)
    assert match, "name output before/after-SIZE-SCALE"
    role, size, scale = match.groups()
    assert size == c.options.size and float(scale) == c.options.scale
    representative = role == "after" and size == "1280x720" and scale == "1.5"
    stages = COMMON + (AFTER if role == "after" else []) + (BLOCKED if representative else []) + ["finish"]
    fixture = c.options.project / "project.json"
    destination = c.project / "project.json"
    initial = fixture.read_bytes()
    expected = json_document(initial)
    assert destination.read_bytes() == initial, "starting copy differs from fixture"
    # No inference from rendered geometry. Expectations are the named exact pairs from the fixture.
    assert [(m["id"], m["records"]["finishes"]) for m in expected["maps"]] == [
        (1, [[10, 20, "step"]]), (2, [[10, 20, "step"]])]
    assert expected["maps"][0]["records"]["boundaries"] == []
    assert expected["maps"][1]["records"]["boundaries"] == [
        {"floor": 10, "side": "east", "boundary": {"id": 1, "kind": "wall"}}]
    initial_fixture_sha = sha(initial)
    last_bytes = initial
    latest = "0-start"
    position = 0
    sequence = 1
    reveal_count = focus_count = 0
    last_action = None
    requests = c.out / "requests"
    requests.mkdir()
    evidence = c.out / "model-evidence.jsonl"

    def record_model(action, captured):
        nonlocal last_bytes
        assert sha(fixture.read_bytes()) == initial_fixture_sha, "original fixture changed"
        data = destination.read_bytes()
        if action not in SAVES:
            assert data == last_bytes, f"{action}: unauthorized disk write"
        else:
            map_id, finish = SAVES[action]
            records = next(m["records"] for m in expected["maps"] if m["id"] == map_id)
            records["finishes"] = [[10, 20, "step"], [10, 30, finish]]
        actual = json_document(data)
        assert canonical(actual) == canonical(expected), (
            f"{action}: unexpected exact saved records: expected {sha(canonical(expected))}, "
            f"actual {sha(canonical(actual))}")
        if action in SAVES:
            with (c.out / f"saved-{action}.json").open("xb") as receipt:
                receipt.write(data)
        last_bytes = data
        row = dict(action=action, capture=captured, fixture_sha256=initial_fixture_sha,
                   file_sha256=sha(data), canonical_sha256=sha(canonical(actual)),
                   expected_sha256=sha(canonical(expected)),
                   maps=[dict(id=m["id"], finishes=m["records"]["finishes"],
                              allocations=m["records"]["allocations"],
                              boundaries=m["records"]["boundaries"]) for m in actual["maps"]])
        with evidence.open("a") as f:
            f.write(json.dumps(row, sort_keys=True) + "\n")
        c.record("saved-model-asserted", capture=captured, file_sha256=row["file_sha256"],
                 canonical_sha256=row["canonical_sha256"])

    def point(value):
        assert isinstance(value, list) and len(value)==2 and all(type(v) is int for v in value)
        x,y = value
        assert 0 <= x < c.size[0] and 0 <= y < c.size[1], "point outside actual physical picture"
        return x,y

    record_model("start", latest)
    for _ in range(100):  # tightly bounded; expected ~6 before, ~15 after + manual scroll/focus.
        expected_action = stages[position]
        aux = ["reveal"] if expected_action in CLICKS or expected_action == "finish" else []
        if expected_action == "keyboard-step":
            aux = ["reveal", "tab", "shift-tab"]
        state = dict(sequence=sequence, expected=expected_action, auxiliary=aux,
                     latest=latest, latest_sha256=sha((c.out / f"{latest}.png").read_bytes()),
                     role=role, representative=representative)
        atomic_json(c.out / "stage.json", state)
        path = requests / f"{sequence:03}.json"
        c.step(f"await {expected_action}")
        c.until(path.is_file, 180, f"operator command {sequence} ({expected_action})")
        packet = json_document(path.read_bytes())
        mandatory = {"sequence","source","source_sha256","action","seen"}
        assert mandatory <= packet.keys() <= mandatory | {"point","neutral","wheel"}
        assert packet["sequence"] == sequence and packet["source"] == latest
        assert packet["source_sha256"] == state["latest_sha256"], "stale screenshot calibration"
        action = packet["action"]
        assert action == expected_action or action in aux, (action, expected_action, aux)
        seen = packet["seen"]
        assert isinstance(seen,str) and 1 <= len(seen) <= 300, "record actual observed target/state"
        needs_point = action in CLICKS or action == "reveal"
        assert ("point" in packet) == needs_point
        assert ("wheel" in packet) == (action == "reveal")
        neutral = point(packet["neutral"]) if "neutral" in packet else None
        location = point(packet["point"]) if needs_point else None
        if action == "keyboard-step":
            assert last_action in ("tab","shift-tab"), "require recent real keyboard focus traversal"
            assert "focus: Step West to #10" in seen, "require actual observed focus ring on exact Step"
        if action == "finish":
            assert neutral is None
            record_model(action, latest)
            c.record("operator-packet", sequence=sequence, action=action, source=latest, seen=seen,
                     packet_sha256=sha(path.read_bytes()))
            atomic_json(requests / f"{sequence:03}.ack", dict(sequence=sequence, capture=latest,
                       action=action, latest_sha256=state["latest_sha256"], terminal=True))
            return
        if action == "reveal":
            reveal_count += 1
            assert reveal_count <= 16, "reveal limit"
            assert type(packet["wheel"]) is int and 1 <= abs(packet["wheel"]) <= 8
        if action in ("tab","shift-tab"):
            focus_count += 1
            assert focus_count <= 30, "focus traversal limit"
        c.record("operator-packet", sequence=sequence, action=action, source=latest, seen=seen,
                 packet_sha256=sha(path.read_bytes()))
        c.step(action)
        if action in CLICKS:
            c.click(*location)
            if action == "open-blocked":
                c.key("Enter")  # current Map List row selects on click and opens on Enter.
        elif action == "reveal":
            c.wheel(*location, packet["wheel"])
        else:
            c.key("Space" if action == "keyboard-step" and scale == "1" else KEYS[action])
        if neutral is not None:
            c.move(*neutral)
        # Earlier native review exposed transient post-input blank at 209 ms.
        # This is a settled witness, not a claim about transient frame behavior.
        time.sleep(.53)
        c.settle()
        assert c.drawn(), "blank settled picture"
        captured = f"{sequence:03}-{action}"
        c.capture(captured)
        record_model(action, captured)
        atomic_json(requests / f"{sequence:03}.ack", dict(sequence=sequence, capture=captured,
                   action=action, latest_sha256=sha((c.out / f"{captured}.png").read_bytes()),
                   terminal=False))
        latest = captured
        last_action = action
        if action == expected_action:
            position += 1
        sequence += 1
    raise AssertionError("operator packet limit reached")
