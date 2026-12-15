"""Validate the bounded R1g record (not corrected behavior). Optionally supply PNG root."""
from pathlib import Path
from hashlib import sha256
import json, sys, struct

p = Path(__file__).resolve().parent
digest = lambda x: sha256(x.read_bytes()).hexdigest()
def hashes(name):
    return {path: sha for sha, path in (line.split("  ") for line in (p / name).read_text().splitlines())}

for path, value in hashes("SHA256SUMS").items():
    assert digest(p / path) == value, path
shots = hashes("native.sha256")
trace = (p / "events.txt").read_text().splitlines()
assert shots == {name + ".png": sha for kind, name, sha in (s.split() for s in trace if s.startswith("SHOT "))} and len(shots) == 8
for kind in ["initial", "hover", "after", "undo"]:
    assert (shots["pending-" + kind + ".png"] == shots["settled-" + kind + ".png"]) == (kind != "hover")
runs = [i for i,s in enumerate(trace) if s.startswith('LAUNCH ')]
assert len(runs) == 2
a,b = [[s for s in source if s.startswith(("m ", "b ", "k "))] for source in (trace[:runs[1]],trace[runs[1]:])]
position = a.index("m 630 371 0.75")
assert a[:position] + ["k 28 1 0.04","k 28 0 0.07"] + a[position:] == b
rec = json.loads((p / 'square/project.json').read_text())['maps'][0]['records']
assert rec['floors'] == [[i+1, dict(x=i//3-1,z=i%3-1,level_tenths=-117)] for i in range(9)]
for name in shots:
    if len(sys.argv)>1:
        path = Path(sys.argv[1]) / name
        assert digest(path) == shots[name] and struct.unpack(">II",path.read_bytes()[16:24]) == (1280,720)
rows = (p / 'observations.txt').read_text().splitlines()
assert len(rows) == 14
for scale in ['1','1.5']:
    for tool in ['Fill','Floor']:
        row, = [l for l in rows if l.startswith('DRAFT ' + scale + ' ' + tool + ' ')]
        assert 'Tile Space #1 at 1.4 · Empty at 0.5' in row and row.endswith('actual=1.4 count=1->' + ('0' if tool=='Fill' else '1'))
    for mode in ['settled','pending','invalid','pending-empty','pending-active']:
        row, = [l for l in rows if l.startswith('PENDING ' + scale + ' ' + mode + ' ')]
        assert 'world=[0.5 0.5]' in row
        painted = mode in ('settled','pending-active')
        assert ('[74, 70, 62, 255]' in row.split(' hover=')[1]) == painted
        assert ('Band -12' if painted else 'Band 0') in row
        assert ('actual=0 count=9->9 center=Some(NodeId(5))' if mode=='invalid' else 'actual=-11.7 count=8->9 center=Some(NodeId(9))' if mode=='pending-empty' else 'actual=-11.7 count=9->0 center=None') in row
print("Verified 14 UI observations, native trace and 8 capture hashes" + (" including PNG bytes" if len(sys.argv)>1 else " (no PNG root supplied)"))
