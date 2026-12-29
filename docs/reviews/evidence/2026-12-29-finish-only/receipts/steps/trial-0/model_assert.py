"""Strict comparison of the saved v2 document, not a model implementation.

Only array ordering is normalized (ID order/record order incidental to save).
Neither changed IDs, missing keys, unexpected new records, metadata nor any
other field is ignored. Expected changes are explicit existing finish pairs.
"""
import copy
import difflib
import hashlib
import json
from pathlib import Path


def read(path):
    return json.loads(Path(path).read_text())


def records(project, map_id):
    return next(row["records"] for row in project["maps"] if row["id"] == map_id)


def normalized(project):
    p = copy.deepcopy(project)
    p["maps"].sort(key=lambda row: row["id"])
    for m in p["maps"]:
        r = m["records"]
        r["floors"].sort(key=lambda row: row[0])
        r["boundaries"].sort(key=lambda row: row["boundary"]["id"])
        r["transitions"].sort(key=lambda row: row["id"])
        r["smooth_uphill"].sort()
        assert "finishes" in r, "fixture contains explicit finish rows; dropping them is a failure"
        r["finishes"].sort(key=lambda row: (row[0],row[1]))
        r["layout"]["surfaces"].sort(key=lambda row: row[0])
        r["layout"]["anchors"].sort(key=lambda row: row[0])
    return p


def rendered(project):
    return json.dumps(normalized(project), sort_keys=True, indent=2) + "\n"


def expect(actual, expected, label="model"):
    a, e = rendered(actual), rendered(expected)
    if a != e:
        diff = "\n".join(difflib.unified_diff(e.splitlines(),a.splitlines(),
                    fromfile="expected", tofile="actual",lineterm=""))
        raise AssertionError(f"{label} differs from exact expected project\n{diff}")
    return hashlib.sha256(a.encode()).hexdigest()


def finish(project, map_id, pair, value):
    p = copy.deepcopy(project)
    a,b = sorted(pair)
    choices=records(p,map_id)["finishes"]
    matched=[row for row in choices if row[:2]==[a,b]]
    assert len(matched)==1, f"missing/duplicate fixture pair {pair}"
    matched[0][2]=value
    return p


def moved(project, map_id, node_id, level):
    p = copy.deepcopy(project)
    row=next(row for row in records(p,map_id)["floors"] if row[0]==node_id)
    row[1]["level_tenths"]=level
    return p
