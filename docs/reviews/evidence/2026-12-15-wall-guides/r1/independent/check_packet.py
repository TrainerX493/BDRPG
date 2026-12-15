"""Run from the candidate checkout; packet is the pinned evidence subtree."""
from pathlib import Path
import hashlib as h, json, math, subprocess, sys
from PIL import Image, ImageChops

packet = Path(sys.argv[1]).resolve()
sha = lambda p: h.sha256(p.read_bytes()).hexdigest()
read = lambda p: json.loads(p.read_bytes())
git = lambda *a: subprocess.check_output(["git", *a]).decode().strip()
ref = "697f6ca4adaab75fa0d635219c848ed40f3136d4:branch-p4-wall-elevation-guides"
index = packet / "proof-hashes.json"
assert sha(index) == "5e3d7b30372fa6bd174bda73699ec533950823c883a990cac6de0517cde379ec"
files = read(index)["files_sha256"]
paths = git("ls-tree", "-r", "--name-only", ref).splitlines()
assert len(paths) == 88 and set(paths) == {*files, index.name}
for name in paths:
    p = packet / name
    assert p.is_file() and not p.is_symlink()
    if name in files: assert sha(p) == files[name]
    blob = h.sha1(b"blob %d\0" % p.stat().st_size + p.read_bytes()).hexdigest()
    assert blob == git("rev-parse", ref + "/" + name)
print("All 88 blobs match pinned git objects; 87 payload SHA-256 checks plus index OK.")
replay = read(packet / "replay.json")
focal = 384 / math.tan(math.radians(40))
for key, case in replay["observed"].items():
    f = packet / case["fixture"]
    assert sha(f) == case["fixture_sha256"]
    assert sha(packet / case["tape"]) == case["tape_sha256"]
    tr = read(packet / case["trace"])
    raw = ("\n".join(tr["raw_json_lines"]) + "\n").encode()
    assert h.sha256(raw).hexdigest() == tr["raw_utf8_lf_sha256"]
    cmd = case["reproducible_command"]
    views = []
    for side in ("before", "after"):
        rec = case[side]
        png = packet / rec["png"]
        assert sha(png) == rec["sha256"]
        meta = read(packet / rec["sidecar"])
        assert meta["dirty"] is False and meta["commit"] == replay[side]["head"]
        assert meta["preview_3d"]["sample"] == json.loads(tr["raw_json_lines"][case["frame"]])
        assert meta["project"] == cmd[1] and cmd[cmd.index("--theme")+1] == meta["theme"]
        assert abs(float(cmd[cmd.index("--scale")+1])-meta["scale"]) < 1e-5
        views.append(Image.open(png).convert("RGB"))
        if side == "before": base = meta
        else:
            for k in base.keys() - {"commit", "png_blake3", "png_crc32"}: assert base[k] == meta[k], k
    diff = ImageChops.difference(*views).getbbox()
    x, y, w, height = [round(i * meta["scale"]) for i in meta["preview_3d"]["viewport_points"]]
    if diff:
        l, t, r, b = diff
        assert x-1 <= l and y-1 <= t and r <= x+w+1 and b <= y+height+1
    print(key, meta["theme"], "trace", tr["rows"], "changed rectangle", diff)
    if key in ("stepped-250","smooth-250","stepped-300","smooth-300"):
        # Independent of the replay's dip measurements: detect local minima in a clean
        # column; identify floor onset where the same row first diverges from the wall.
        records = read(f)["maps"][0]["records"]
        dim = records["spatial"]["dimensions"]
        eye = meta["preview_3d"]["sample"]["camera"]["eye_m"]
        depth = eye[2] - dim["wall_thickness_mm"] / 2000
        pitch = focal * dim["elevation_mm"] / (depth * 10000)
        row0 = y + height/2 + focal * eye[1] / depth
        col = x + 43
        for side, pic in zip(("before","after"), views):
            reds = [pic.getpixel((col,i))[0] for i in range(pic.height)]
            rows = [i for i in range(round(row0-10*pitch)-1,round(row0)+2)
                    if reds[i-1] > reds[i] <= reds[i+1]]
            assert len(rows) == (2 if side == "before" else 11), rows
            if side == "before": continue
            max_err = max(abs((i+.5) - (row0 - t*pitch)) for t,i in enumerate(reversed(rows)))
            assert max_err <= 1
            contact = []
            for n in (0,1,2):
                cx = int(x+w/2+focal*((n+.5)*dim["cell_mm"]/1000-eye[0])/depth)
                row = next(r for r in range(y,y+height)
                           if pic.getpixel((cx,r)) != pic.getpixel((col,r)))
                assert abs(row - row0 + 5*n*pitch) <= 1
                contact.append(row)
            print("  screen pitch %.3f, troughs" % pitch, rows, "first floor rows", contact,
                  "max trough center error %.3f px" % max_err)
