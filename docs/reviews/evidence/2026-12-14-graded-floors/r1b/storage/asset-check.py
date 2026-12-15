"""Check the pinned evidence contents and scripted supported eye against an independent lane formula."""
import json, hashlib, pathlib, sys
root = pathlib.Path(sys.argv[1])
read = lambda path: json.loads((root / path).read_bytes())
digest = lambda b: hashlib.sha256(b).hexdigest()
proof = read("proof-hashes.json")
assert proof["trial"]["commit"] == "b8a474cdf9f19573587e54a246f96527f400d4f3"
assert proof["trial"]["tree"] == "19919823a18860db8ceb5cfa33133cda61848115"
files = {str(p.relative_to(root)): digest(p.read_bytes()) for p in root.rglob("*") if p.is_file() and p.name != "proof-hashes.json"}
assert files == proof["contents_sha256"]
assert len(files) == 110
print("PASS all 110 recorded digests, index sha256", digest((root / "proof-hashes.json").read_bytes()))
lane = read("replay-fixture/copy-tour-trace.json")
raw = ("\n".join(lane["line_strings"]) + "\n").encode()
assert digest(raw) == lane["original_jsonl_sha256"] == proof["copy"]["raw_trace_sha256"]
assert len(lane["line_strings"]) == 55
stops = [1,2,2,2,3,2,1]
expected_z = lambda i: 3 - 2 * i
support = lambda z: min(.30, .075*(1.25 - z))
near = lambda a, b: abs(a - b) < 1e-12
for i, line in enumerate(lane["line_strings"]):
    item = json.loads(line)
    assert item["frame"] == i
    step = (i + 8) // 9
    node = stops[step]
    assert item["actor"]["node"] == node
    x, y, z = item["actor"]["center_m"]
    assert x == 1 and z == expected_z(node) and near(y, support(z))
    x, y, z = item["camera"]["eye_m"]
    z0, z1 = expected_z(stops[max(step-1,0)]), expected_z(node)
    assert x == 1 and min(z0,z1) <= z <= max(z0,z1) and near(y, support(z) + 1.65)
    if i % 9 == 0:
        assert z == z1
print("PASS all 55 original trace lines; actor stops, supported poses and eye offset; JSONL sha256",digest(raw))
