"""Read retained outcome rows. Never execute or reconstruct a native interaction."""

from decimal import Decimal
from hashlib import sha256
from pathlib import Path
import re
import sys


def read(root, path, digest):
    raw = (root / path).read_bytes()
    if sha256(raw).hexdigest() != digest:
        raise ValueError(f"unexpected archive: {path}")
    return raw.decode().splitlines()


def key_and_brush(rows):
    # An unrelated changed key must leave the same post-state as its control.
    # Compare the entire printed tuple without inventing missing allocator data.
    for start, count in [(284, 0), (294, 2)]:
        state = {}
        for line in rows[start:start+4]:
            changed, split, active, result = re.search(
                r"changed=(\w+) split=(\w+) stroke_still_active=(\w+) after_release=(.+)$",
                line).groups()
            state[changed, split] = active, result
        assert len(state) == 4
        matches = 0
        for split in ("true", "false"):
            control = state["false", split]
            assert control == ("false", "(1, false, false, true, true, [1])")
            matches += state["true", split] == control
        assert matches == count
        print(f"#65 changed-key outcome matches grouped control {matches}/2")

    # Each nine-row group contains ordinary map use, valid tool changes
    # without an edit, and three unowned map outcomes. Read the labels, not ok.
    for start, count in [(347, 2), (375, 0), (396, 6), (417, 0)]:
        bad = 0
        classes = set()
        for line in rows[start:start+18]:
            old, other, case, tool, rev, dirty, floors, armed = re.search(
                r"(Erase|Floor)->(Floor|Erase) ([^:]+): tool=(\w+) rev=(\d+) "
                r"dirty=(\w+) floors=(\d+) armed=(\w+) ", line).groups()
            assert old != other
            classes.add((old, case))
            actual = tool, int(rev), dirty, int(floors), armed
            if case in ("map", "hover/map", "hover-map"):
                # Edited once with the displayed brush, from one existing tile.
                assert actual == (old, 2, "true", 2 if old == "Floor" else 0, "false")
            elif case in ("panel/map", "map-panel", "split-release-held"):
                assert actual == (other, 1, "false", 1, "false")
            else:
                assert case in ("panel-map", "panel-map-held", "split-release")
                if actual != (old, 1, "false", 1, "false"):
                    assert actual[:4] == (old, 2, "true", 2 if old == "Floor" else 0)
                    bad += 1
        assert len(classes) == 18 and bad == count
        print(f"#65 stale-brush projection mismatches {bad}/6; 12 controls match")


def palette_controls(rows):
    # First subset: preserve tool, revision, Redo and exterior-wall setting.
    for begin, expected in [(17, (12, 4, 0)), (18, (0, 0, 16))]:
        wrong = walls = clean = 0
        for line in rows[begin:49:2]:
            tool, rev, redo, changed = re.search(
                r"\(tool,rev,redo,walls_changed\)=\((\w+), (\d+), (\w+), (\w+)\)",
                line).groups()
            wrong += tool != "Floor"
            walls += changed == "true" and redo == "false"
            clean += (tool, rev, redo, changed) == ("Floor", "1", "true", "false")
        assert (wrong, walls, clean) == expected
        print(f"#66 dismissals: tool changed {wrong}; walls changed and Redo lost {walls}; "
              f"preserved {clean}/16")

    # Second subset: a menu must not select Erase or advance history on another
    # action's authority. Both Floor and Wall can be legitimate in this subset.
    for begin, expected in [(51, (20, 8, 8, 0)), (52, (0, 0, 0, 36))]:
        erase = history = opened = valid = 0
        for line in rows[begin:123:2]:
            tool, rev, show, redo = re.search(
                r" got=(\w+):(\d+) open=(\w+) redo=(\w+) ", line).groups()
            assert tool in ("Floor", "Wall", "Erase")
            changed = (rev, redo) != ("2", "true")
            erase += tool == "Erase"
            history += changed
            opened += show == "true"
            valid += tool != "Erase" and not changed and show == "false"
        assert (erase, history, opened, valid) == expected
        print(f"#66 second subset: Erase {erase}; revision/Redo drift {history}; "
              f"open {opened}; valid projection {valid}/36")


def map_outcomes(mid, new):
    # For these records the other-row case inspects 3 without activating it.
    # The same-row control opens 3. Grouping cannot change these outcomes.
    for data, start, count in [(mid, 60, 2), (new, 95, 0)]:
        results = {}
        for line in data[start:start+8]:
            scale, distance, grouped, active, inspected = re.search(
                r"split scale=(\S+) distance=(0|4) batch=(true|false) "
                r"active=(\d+) inspected=(\d+)$", line).groups()
            results[scale, distance, grouped] = int(active), int(inspected)
        bad = 0
        for scale in ("1", "1.5"):
            for distance, target in (("0", 3), ("4", 1)):
                assert results[scale, distance, "false"] == (target, 3)
                combined = results[scale, distance, "true"]
                if combined != (target, 3):
                    assert distance == "4" and combined == (3, 3)
                    bad += 1
        assert bad == count
        print(f"#82 combined map/inspection differences {bad}/4; split controls match")

    # Independently select the destination from the actual elapsed pair.
    # Do not use the printed expected field or a previous unrelated interval.
    for data, start, count in [(mid, 68, 2), (new, 104, 0)]:
        cases = {}
        for line in data[start:start+12]:
            fields = dict(re.findall(r"(\w+)=(\S+)", line))
            delay, limit = Decimal(fields["pair_ms"]), Decimal(fields["threshold_ms"])
            assert limit == 300 and delay != limit
            target = 2 if delay < limit else 1
            observed = int(fields["active"]), fields["next_edit"]
            matched = observed == (target, f"[{target}]")
            if not matched:
                assert delay == 400 and target == 1 and observed == (2, "[2]")
            cases[fields["scale"], fields["unrelated"], delay] = matched
        bad = 0
        for scale in ("1", "1.5"):
            for delay in map(Decimal, ("166.7", "400", "700")):
                assert cases[scale, "false", delay]
                if not cases[scale, "true", delay]:
                    assert delay == 400
                    bad += 1
        assert bad == count
        print(f"#82 active map and next edit: {bad}/12 mismatches")

def shortcuts(rows):
    # Compare projections of retained receipts only. The reference is identity
    # at cancellation and the previous reachable revision on later travel,
    # not the archived test pass/fail field.
    def state(s):
        revision, dirty, redo, listing = re.fullmatch(
            r"\((\d+), (true|false), (true|false), \[(.*)\]\)", s).groups()
        tiles = [(int(i), int(x), int(z)) for i, x, z in
                 re.findall(r"\((\d+), (-?\d+), (-?\d+)\)", listing)]
        assert ", ".join(map(str, tiles)) == listing
        return int(revision), dirty == "true", redo == "true", sorted(tiles)

    for begin, expected in [(207, (3, 2)), (231, (6, 3))]:
        same = travelled = 0
        for j in range(begin, begin + 9, 3):
            for text in rows[j:j+2]:
                left, right = text.rsplit(": ", 1)[1].split(" → ")
                origin = state(left)
                assert origin == (1, False, False, [(1, 0, -1)])
                same += origin == state(right)
            prior = state(rows[j+2][rows[j+2].index("("):])
            # Removing the sole edit restores no tiles, but not the old mark.
            # Observe dirty and Redo, not an unrecorded allocator.
            travelled += prior == (0, True, True, [])
        assert (same, travelled) == expected
        print(f"#65 exact cancellation state {same}/6; subsequent Undo projection {travelled}/3")


def palette(rows):
    # Use only terminal observations. Floor is the expected current tool,
    # unrelated state is preserved, and a dismissed menu is no longer open.
    tiles = [(1, 0, 0), (2, 1, 0)]
    for start, counts in [(125, (4, 2, 12, 8, 0)), (126, (16, 0, 0, 0, 16))]:
        same = hidden = changed = lost = complete = 0
        for text in rows[start:157:2]:
            tool, rev, opened, redo = re.search(
                r" got=(\w+):(\d+) open=(\w+) redo=(\w+) ", text).groups()
            revs, listing, dirty = re.search(
                r" revisions=\[(.*?)\] floors=\[(.*?)\] dirty=(\w+) ", text).groups()
            assert revs.split(", ")[0] == "2" and revs.split(", ")[-1] == rev
            cells = [(int(i), int(x), int(z)) for i, x, z in
                     re.findall(r"\((\d+), (-?\d+), (-?\d+)\)", listing)]
            assert ", ".join(map(str, cells)) == listing
            same += sorted(cells) == tiles
            hidden += len(cells) == len(tiles) and sorted(cells) != tiles
            changed += rev != "2"
            lost += redo != "true"
            complete += (tool, rev, opened, redo, dirty, sorted(cells)) == (
                "Floor", "2", "false", "true", "false", tiles)
        assert (same, hidden, changed, lost, complete) == counts
        print(f"#66 retained tile tuples {same}/16; same count but different tuples {hidden}; "
              f"revision changed {changed}; Redo lost {lost}; full projection {complete}/16")


def projections():
    # Compare only fields observable in both archives and the bounded model.
    # Identity catalogue indices and labels are synthetic; the observable
    # directed pair, displayed kind and inspected target come from the rows.
    here = Path(__file__).resolve().parent / "identity_checks"
    sys.path.insert(0, str(here))
    import observe
    snapshots = read(here, "observe.txt",
                     "1feb67d0f83a20a567d3e947aee09134b54054d76f5877187533d0e6ee89daa0")
    generated = observe.samples()
    a, b = observe.observe(next(generated)), observe.observe(next(generated))
    for i, trace in enumerate((a, b), 1):
        assert snapshots[i] == f"projection {i}: {observe.encode(trace)}"
    links = []
    for i in (1, 3):
        _, (_, _, target, key) = a[i]
        assert target == ("t", 22) and key[0] == "b" and key[2][0] == "n"
        links.append(tuple(str(x) for x in key[2][1:]))
    labels = []
    kinds = {"f": "No room to stand", "s": "Start blocked"}
    for i in (1, 2, 3, 5):
        _, (_, _, _, key) = b[i]
        labels.append((kinds[key[0]], str(key[1][1])))
    return links, labels


def exits(rows, stage):
    values = {}
    prefix = stage + " "
    for line in rows:
        key, sep, status = line.partition(" exit=")
        if sep and key.startswith(prefix):
            label = key.removeprefix(prefix)
            if label in values:
                raise ValueError(f"duplicate {stage} outcome: {label}")
            values[label] = int(status.split()[0])
    return values


def check_labels():
    sample = ["before same exit=0", "after same exit=101"]
    assert exits(sample, "before") == {"same": 0}
    assert exits(sample, "after") == {"same": 101}
    for stage in ("before", "after"):
        for code in (0, 101):
            try:
                exits(sample + [f"{stage} same exit={code}"], stage)
            except ValueError as exc:
                assert str(exc) == f"duplicate {stage} outcome: same"
            else:
                raise AssertionError("duplicate outcome accepted")


def archive(root):
    # #63 gives adapter outcomes, not the command trace or a target.
    rows = read(root, "2026-12-12-i44-input/results.log",
                "09d67aa2718a9c6bcef07cedb3b9c02fdba33a9d609993476b9d3a42d15e346d")
    before, after = exits(rows, "before"), exits(rows, "after")
    assert len(before) == 22 and before.keys() == after.keys()
    assert all(code in (0, 101) for code in before.values()) and not any(after.values())
    assert len([c for c in before.values() if c]) == 8
    print("#63 adapter: nonzero exits 8/22 -> 0/22; no inferred edit identity")

    # #64: the two specific sparse maps each start with two level-zero cells.
    # A read-only display must preserve BOTH the cells and the revision.
    rows = read(root, "2026-12-12-door-view/zoom/results.log",
                "c3f9111dc038001e595facb68c5f014ef94eb86e84034f3f8b1cfbe08c9c05ce")
    assert rows[0] == "f54eedc before" and rows[3].startswith("8d8f107")
    for which, line, right in [("false", 1, 600), ("true", 2, 414)]:
        actual = []
        for text in (rows[line], rows[line + 4]):
            match = re.fullmatch(r"wheel=(\w+), zoom ([\d.]+) -> ([\d.]+), revision (\d+), floors \[(.*)]", text)
            wheel, displayed, later, revision, listing = match.groups()
            assert wheel == which and Decimal(displayed) < 2 <= Decimal(later)
            cells = re.findall(r"Cell \{ x: (-?\d+), z: (-?\d+), level: Elevation\((-?\d+)\) }", listing)
            assert len(cells) == listing.count("Cell ") > 0
            actual.append((int(revision), sorted(tuple(map(int, cell)) for cell in cells)))
        want = 0, [(0, 0, 0), (right, 0, 0)]
        assert actual[0] != want and actual[1] == want
        print(f"#64 span {right}: read-only projection failed -> passed")

    # Positive controls and retained state projections; neither gives a full history.
    rows = read(root, "2026-12-12-shortcuts/checks.log",
                "a29d05c823adea6ef23e223d795fb52c38a0b48fc22e014284847036ecf55666")
    shortcuts(rows)
    key_and_brush(rows)
    assert rows[42].startswith("git d8960d6")
    assert rows[56] == "painted [(16, 13), (17, 13), (18, 13)]"
    assert rows[68].endswith("no navigation edit, one undo")
    print("#65 positive: three reported cells; one undo reported, marks not recorded")
    rows = read(root, "2026-12-13-palette/checks.log",
                "e997ca2db1074f910e749c97dc9e71822ab976e56171563325b5211ec9dc26cd")
    palette_controls(rows)
    palette(rows)
    digest = "16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe"
    for i, (phase, scale) in enumerate((("before", "1.0"), ("before", "1.5"),
                                       ("after", "1.0"), ("after", "1.5"))):
        want = "matching Wall previews: strip, shortcut" + (", palette" if phase == "after" else "")
        assert rows[218 + 2*i] == want
        assert rows[219 + 2*i] == f"PASS {phase} {scale} saved unchanged {digest}"
    print("#66 positive: preview equality and same saved digest at two scales, not authorization")

    # Two #82 projections. The related rows log one terminal target, not a
    # continuous Inspector history. The filter rows log labels only.
    expected_links, expected_labels = projections()
    where = root / "2026-12-14-i49-tabs/reinspection"
    old = read(where, "r1/whole49-results.txt",
               "4b6b0ee4fe45f9ab2fb0e184d82cdd23894dab07361add549b477ec0a217fa8c")
    mid = read(where, "r1b/whole49-r1b-results.txt",
               "d01afb4de5c5fc5712988f1daa84a9a10559ed812bb88a40f726152ec749e25a")
    new = read(where, "r1c/whole49-r1c-results.txt",
               "2302678b478c8db29afba2ff043d88264259c1ceca2aefa071d41ddcd2491963")
    assert old[36].startswith("7da9a15") and mid[2].startswith("head=6555baa")
    assert new[3].startswith("Candidate: 92b0098")
    map_outcomes(mid, new)
    for index, scale in enumerate(("1", "1.5")):
        for rows, start, corrected in [(old, 48, False), (new, 54, True)]:
            row = rows[start + index].split("related scale=")[1]
            assert row.startswith(f'{scale} before=')
            labels = re.findall(r"Blocked #(\d+) to #(\d+)", row)
            assert len(labels) == 2 and labels[0] == ("21", "22")
            assert row.endswith("target=Some(Tile(NodeId(22)))")
            assert (labels == expected_links) == corrected
            if not corrected:
                assert labels[1] == ("22", "21")
        for rows, start, corrected in [(mid, 50, False), (new, 82, True)]:
            row = rows[start + index].split("filter scale=")[1]
            assert row.startswith(f'{scale} initial=')
            labels = re.findall(r"(Start blocked|No room to stand) · #(\d+)", row)
            assert len(labels) == 4 and labels[0] == ("Start blocked", "11")
            assert labels[1] == ("No room to stand", "11")
            assert (labels == expected_labels) == corrected
            if not corrected:
                assert labels[2] == labels[1] and labels[3] == labels[0]
        print(f"#82 scale {scale}: direction failed -> passed; restored visible choice failed -> passed")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    check_labels()
    archive(Path(sys.argv[1]))
