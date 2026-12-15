"""Read native --tour outputs, never synthesize a frame."""
import math, json, hashlib
from pathlib import Path
from PIL import Image, ImageChops

def read(folder, frame):
    name = folder / f"{frame:04d}"
    meta = json.loads(name.with_suffix(".json").read_bytes())
    png = name.with_suffix(".png")
    assert not meta["dirty"]
    assert meta["preview_3d"]["sample"] == json.loads((folder / "trace.jsonl").read_text().splitlines()[frame])
    return Image.open(png).convert("RGB"), meta

def troughs(pic, x, a, b):
    red = [pic.getpixel((x,r))[0] for r in range(pic.height)]
    dips = [r for r in range(round(a)-1,round(b)+1) if red[r-1]>red[r]<=red[r+1]]
    return dips, red[dips[0]:dips[-1]+1] if dips else []

for folder in ("normal","large"):
    first = Path(folder)
    second = Path("contrast") / folder
    raw = (first/"trace.jsonl").read_bytes()
    assert raw == (second/"trace.jsonl").read_bytes()
    print(folder, "trace SHA-256",hashlib.sha256(raw).hexdigest())
    for i in range(10):
        pic, meta = read(first,i)
        other, switched = read(second,i)
        assert switched["theme"] != meta["theme"]
        view = meta["preview_3d"]
        x,y,w,h = [round(a*meta["scale"]) for a in view["viewport_points"]]
        box = (x,y,x+w,y+h)
        assert not ImageChops.difference(pic.crop(box),other.crop(box)).getbbox()
        if i < 4:
            # These initial turn samples still see the backing wall over the full interval.
            col = 900 if folder=="normal" else 1000
            cam = view["sample"]["camera"]
            yaw = cam["yaw_rad"]
            f = w / (2*math.tan(math.radians(40)))
            d = (cam["eye_m"][2]-.1)/(math.cos(yaw)-math.sin(yaw)*(col+.5-x-w/2)/f)
            a,b = (y+h/2+f*(cam["eye_m"][1]-level*.25)/d for level in (1,0))
            dips, red = troughs(pic,col,a,b)
            print("  frame %d x=%d d=%.3f m pitch=%.3f px; minima" % (i,col,d,(b-a)/10),dips)
            if i==0: print("  red between extremes:",red)
    print("  Preview pixels matched in both themes at every frame")
    for var in ("whole","whole-range"):
        pic,meta = read(Path(var)/folder,0)
        # 0.25 to 0.5 m and 1.25 to 1.5 m respectively, ten whole levels each.
        upper = .5 if var=="whole" else 1.5
        eye = meta["preview_3d"]["sample"]["camera"]["eye_m"]
        a = y+h/2+f*(eye[1]-upper)/(eye[2]-.1)
        b = y+h/2+f*(eye[1]-upper+.25)/(eye[2]-.1)
        dips, red = troughs(pic,col,a,b)
        print(" ", var, "whole-only %.3f..%.3f" % (a,b),dips,red)
pic,meta = read(Path("flank/large"),0)
print("flank: right wall at 0.275 m; row 526; x, height in tenths, red")
for u in range(42,55):
    tick = 66 - 208.5*11/(u+.5)
    print(1360+u,round(tick,3),pic.getpixel((1360+u,526))[0])
