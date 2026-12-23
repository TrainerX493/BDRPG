"""motion.py OUT DEST: real-time GIFs of the sampled windows, before beside after, with the input trace above them."""
import json, sys
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

out, dest = Path(sys.argv[1]), Path(sys.argv[2])
SIZE = "1366x768@1"
FONT = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", 15)


def load(side, case):
    folder = out / side / SIZE / case
    rows = [json.loads(l) for l in (folder / "actions.jsonl").read_text().splitlines()]
    frames, last = [], None
    for r in rows:
        if r["event"] == "frame":
            last = r["at"] if r["changed"] else last
            frames.append((r["at"], folder / "frames" / f"{last}.png"))
    return rows, frames


def caption(rows, now):
    """Keys down, the window with focus and the newest click at a moment, from the trace."""
    down, focus, click = [], "editor", None
    for r in rows:
        at = r.get("at") if r["event"] == "frame" else r["ms"]
        if at > now:
            break
        if r["event"] == "key down":
            down.append(r["key"])
        elif r["event"] == "key up":
            down.remove(r["key"])
        elif r["event"] == "switch to":
            focus = "editor" if r["window"] == "editor" else "other window"
        elif r["event"] in ("click", "ctrl+click"):
            click = (r["ms"], f"{r['event']} on {r['on']}")
    text = f"held: {' '.join(down) or 'nothing'}   focus: {focus}"
    return text + (f"   {click[1]}" if click and now - click[0] < 700 else "")


def write(name, case, start, seconds, box):
    sides = {s: load(s, case) for s in ("before", "after")}
    begin = {s: next(r["ms"] for r in rows if start(r)) - 300 for s, (rows, _) in sides.items()}
    images = []
    for step in range(0, int(seconds * 1000), 60):
        parts = []
        for side, (rows, frames) in sides.items():
            now = begin[side] + step
            _, path = min(frames, key=lambda f: abs(f[0] - now))
            shot = Image.open(path).convert("RGB").crop(box)
            card = Image.new("RGB", (shot.width, shot.height + 48), (20, 20, 24))
            card.paste(shot, (0, 48))
            pen = ImageDraw.Draw(card)
            pen.text((8, 4), f"{side.title()}   {max(0, step - 300) / 1000:.1f} s", font=FONT, fill=(255, 212, 116))
            pen.text((8, 25), caption(rows, now), font=FONT, fill=(230, 230, 230))
            parts.append(card)
        wide = Image.new("RGB", (sum(p.width for p in parts) + 8, parts[0].height), (90, 90, 90))
        x = 0
        for p in parts:
            wide.paste(p, (x, 0))
            x += p.width + 8
        images.append(wide.quantize(64, dither=Image.Dither.NONE))
    images[0].save(dest / name, save_all=True, append_images=images[1:], duration=60, loop=0)
    print(name, len(images), "frames")


dest.mkdir(parents=True, exist_ok=True)
write("focus.gif", "focus", lambda r: r["event"] == "key down", 4.4, (860, 0, 1366, 330))
write("click-to-resume.gif", "resume", lambda r: r.get("on") == "the view" and r["event"] == "click", 1.5, (860, 0, 1366, 330))
