"""Real-time GIFs of the sampled Preview dock, each frame the nearest sample at 20 fps."""
import json
from pathlib import Path
from PIL import Image, ImageDraw
HERE = Path(__file__).resolve().parent
OUT = HERE / "evidence/motion"

def take(name):
    folder = HERE / "runs" / name
    log = [json.loads(l) for l in (folder / "actions.jsonl").read_text().splitlines()]
    keys = [e for e in log if e["event"] in ("down", "up")]
    begin = keys[0]["ms"]
    frames = [(e["at"] - begin, folder / "frames" / f"{e['i']:04}.png") for e in log if e["event"] == "frame"]
    return frames, [(e["ms"] - begin, e["key"], e["event"] == "down") for e in keys]

def panel(take, ms, title):
    frames, keys = take
    dock = Image.open(min(frames, key=lambda f: abs(f[0] - ms))[1]).convert("RGB").crop((0, 0, 360, 212 + 48))
    held = []
    for at, key, down in keys:
        if at <= ms:
            held.append(key) if down else held.remove(key)
    canvas = Image.new("RGB", (360, 284), (20, 20, 24))
    canvas.paste(dock, (0, 24))
    ImageDraw.Draw(canvas).text((8, 6), f"{title}{ms / 1000:4.1f} s   keys down: {' + '.join(held) or 'none'}", fill=(230, 230, 230))
    return canvas

def write(name, sides, end):
    images = []
    for ms in range(0, end, 50):
        parts = [panel(t, ms, title) for title, t in sides]
        wide = Image.new("RGB", (366 * len(parts) - 6, 284))
        for i, p in enumerate(parts):
            wide.paste(p, (366 * i, 0))
        images.append(wide.quantize(64, dither=Image.Dither.NONE))
    images[0].save(OUT / name, save_all=True, append_images=images[1:], duration=50, loop=0)

write("hold.gif", [("Before  ", take("before-hold")), ("After  ", take("after-hold"))], 4500)
write("pace.gif", [("After  ", take("after-pace"))], 5900)
