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


def archive(root):
    # #63 gives adapter outcomes, not the command trace or a target.
    rows = read(root, "2026-12-12-i44-input/results.log",
                "09d67aa2718a9c6bcef07cedb3b9c02fdba33a9d609993476b9d3a42d15e346d")
    def exits(stage):
        values = {}
        for line in rows:
            key, sep, status = line.partition(" exit=")
            if sep and key.startswith(stage + " "):
                assert key not in values
                values[key.removeprefix(stage + " ")] = int(status.split()[0])
        return values
    before, after = exits("before"), exits("after")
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
    assert rows[42].startswith("git d8960d6")
    assert rows[56] == "painted [(16, 13), (17, 13), (18, 13)]"
    assert rows[68].endswith("no navigation edit, one undo")
    print("#65 positive: three reported cells; one undo reported, marks not recorded")
    rows = read(root, "2026-12-13-palette/checks.log",
                "e997ca2db1074f910e749c97dc9e71822ab976e56171563325b5211ec9dc26cd")
    palette(rows)
    digest = "16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe"
    for i, (phase, scale) in enumerate((("before", "1.0"), ("before", "1.5"),
                                       ("after", "1.0"), ("after", "1.5"))):
        want = "matching Wall previews: strip, shortcut" + (", palette" if phase == "after" else "")
        assert rows[218 + 2*i] == want
        assert rows[219 + 2*i] == f"PASS {phase} {scale} saved unchanged {digest}"
    print("#66 positive: preview equality and same saved digest at two scales, not authorization")

    # Two #82 projections. The original target can still be in the Inspector
    # even when the diagnostic points the wrong way. Compare direction too.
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
    archive(Path(sys.argv[1]))
