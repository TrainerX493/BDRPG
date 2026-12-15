"""Read the text receipt. Optional arguments: captured PNG root, full tour root."""
import hashlib, json, re, sys, zlib
from pathlib import Path

root = Path(__file__).resolve().parent

def sha(data):
    return hashlib.sha256(data).hexdigest()

def read(name):
    return (root/name).read_text().splitlines()

def digest(name, folder):
    files = {}
    for line in read(name):
        expected, path = line.split("  ")
        assert not Path(path).is_absolute() and ".." not in Path(path).parts
        assert path not in files
        files[path] = expected
        if folder is not None:
            assert sha((folder/path).read_bytes()) == expected, path
    return files

digest("SHA256SUMS", root)
captured = Path(sys.argv[1]) if len(sys.argv)>1 else None
full = Path(sys.argv[2]) if len(sys.argv)>2 else None
photos = digest("native.sha256", captured)
assert len(photos) == 74
for group,count in (("panes",26),("saves",29)):
    lines = read(group+"/events.txt")
    shots = [s.split() for s in lines if s.startswith("shot ")]
    assert len(shots) == count
    for _,name,h in shots:
        assert photos[group+"/"+name+".png"] == h

events = read("saves/events.txt")
source = (root/"saves/source.json").read_bytes()
assert events[0].endswith(sha(source)+"')") and events[-1] == "source-unchanged "+events[0][7:]
assert json.loads(source)["maps"][0]["cardinal_version"] == 2
expected = [(1,0,0,6),(2,0,-1,12),(3,0,-2,18),(4,0,1,-5),(5,0,2,-10),(6,1,1,-4)]
for n,label in enumerate(("created","same-1","same-2","reopened-1","reopened-2","menu-3"),1):
    data = (root/f"saves/{label}.json").read_bytes()
    assert any(s.startswith(f"{label} (id3, id{3+n}, '{sha(data)}')") for s in events)
    project = json.loads(data)
    m, = project["maps"]
    assert m["cardinal_version"]==3 and project["created_copy"]==1 and m["id"]==1
    doc = m["records"]
    actual = [(i,c["x"],c["z"],c["level_tenths"]) for i,c in doc["floors"]]
    assert actual == expected[:n]
    assert doc["spatial"]["smooth_uphill"] == [1,2,3][:n]
external = sha(data+b"  \n")
assert f"outside-bytes-protected (id3, id9, '{external}')" in events
print("Source, first copy, two Ctrl+S, restart, two Ctrl+S, menu Save, outside-byte refusal: confirmed.")

keys = [s for s in read("controls.txt") if s.startswith("UXKEY ")]
assert len(keys)==192
for row in keys:
    requested,got = re.search(r"want=(-?\d+) got=(-?\d+)",row).groups()
    assert requested == got and "smooth=true" in row
    if requested!="0":
        assert row.endswith(f"cell=Some((1, 0, 0, {got}, true))")
    if "changed=true" in row:
        assert "exterior_focus=true" in row and ("T Sp]" in row or "T Enter]" in row)
assert all("changed=true" in s for s in keys if "[T Sp]" in s)
assert sum("cell=Some" in row for row in keys)==158
print("192 keyboard states, including 158 first Floor checks.")
rows = [s for s in read("geometry.txt") if s.startswith("GEO ")]
assert len(rows)==112
bad = [s for s in rows if s.endswith("agree=false")]
assert len(bad)==48
for s in rows:
    _,scale,tool,test,split,*_ = s.split()
    expect_bad = test in ("repeat","center","north","limit","reverse","pane1280","pane1366")
    assert (s in bad)==expect_bad
    if expect_bad:
        z,unit,tick = (1,3,0) if test=="reverse" else (-1,1,-120 if test=="limit" else -117)
        if tool=="Fill":
            assert f"rev=4->5 added=[] gone=[({unit}, 0, {z}, {tick})]" in s
        else:
            assert f"rev=0->1 added=[(1, 0, {z}, {tick})] gone=[]" in s
assert not [s for s in read("geometry.txt") if s.startswith("VIS ") and "false" in s]
print("UI-F2 reproduced at this pin: 48 mismatches across 112 intentional trials; repeated cases included.")
all_frames = digest("tour-full.sha256",full)
assert len(all_frames)==897
for line in read("tours.txt")[:5]:
    _,name,count,*rest = line.split()
    trace = name+"/trace.jsonl"
    assert all_frames[trace] == rest[-2]
    if full is None:
        continue
    rows = list(map(json.loads,(full/trace).read_text().splitlines()))
    assert len(rows)==int(count)
    for i,row in enumerate(rows):
        frame = full/name/f"{i:04d}"
        meta = json.loads(frame.with_suffix(".json").read_bytes())
        assert meta["png_crc32"] == zlib.crc32(frame.with_suffix(".png").read_bytes())
        assert meta["preview_3d"]["sample"]==row and row["frame"]==i
        assert not meta["dirty"] and meta["commit"]=="eaf915fa10726845b3618fd4fa2c44d41ef95265"
        if name=="lane":
            x,y,z = row["camera"]["eye_m"]
            assert abs(y-1.65-min(.3,max(0.,.075*(1.25-z)))) < 1.e-12
print("Native originals:", "verified" if captured else "hash list only")
print("446 tour frames:", "verified" if full else "hash list only")
