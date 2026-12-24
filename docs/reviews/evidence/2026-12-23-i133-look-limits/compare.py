"""compare.py OUT: check the captured frames of every window. Exits 1 if any check fails."""
import json, sys
from pathlib import Path
from PIL import Image, ImageChops

# The 3D picture in physical pixels, a little inside its edges.
PICTURE = {"1366x768@1": (1016, 75, 1356, 265), "1366x768@1.5": (913, 112, 1277, 315),
           "1280x720@1": (930, 75, 1270, 265), "1280x720@1.5": (849, 112, 1170, 291)}
failed = 0


def check(name, ok):
    global failed
    failed += not ok
    print("  " + ("ok     " if ok else "FAILED ") + name)


def load(path, box=None):
    image = Image.open(path).convert("RGB")
    return image.crop(box) if box else image


def differ(a, b, levels=0):
    """The box around the pixels that differ by more than this many of 255 levels, or None."""
    return ImageChops.difference(a, b).point(lambda level: level if level > levels else 0).getbbox()


def lopsided(image):
    """The share of pixels unlike their mirror image, near 0 when looking straight along a passage."""
    levels = ImageChops.difference(image, image.transpose(Image.Transpose.FLIP_LEFT_RIGHT)).convert("L").histogram()
    return sum(levels[24:]) / sum(levels)


def main(out):
    windows = sorted(p for p in out.iterdir() if p.is_dir())
    check("all four windows are here", [w.name for w in windows] == sorted(PICTURE))
    for window in windows:
        print(window.name)

        def picture(side, case, name):
            [path] = (window / side / case).glob(f"*-{name}.png")
            return load(path, PICTURE[window.name])

        def saved(case):
            lines = map(json.loads, (window / "after" / case / "actions.jsonl").read_text().splitlines())
            [text] = [line["text"] for line in lines if line["event"] == "saved"]
            return text

        frames = {side: sorted(p.name for p in (window / side / "same").glob("*.png")) for side in ("before", "after")}
        check("defaults: both builds took the same 15 frames", frames["before"] == frames["after"] and len(frames["after"]) == 15)
        pairs = {f: (load(window / "before/same" / f), load(window / "after/same" / f)) for f in frames["before"]}
        rounded = [f for f, pair in pairs.items() if differ(*pair)]
        unlike = [f for f, pair in pairs.items() if differ(*pair, levels=1)]
        check(f"defaults: whole frames match, {len(pairs) - len(rounded)} byte for byte and {rounded} within 1 of 255 levels {unlike or ''}", not unlike)

        look = {(side, n): picture(side, "look", n) for side in ("before", "after") for n in ("ahead", "looking-right", "let-go", "after-Up")}
        check("both builds start from the same picture", not differ(look["before", "ahead"], look["after", "ahead"]))
        check("the same drag turns both to the same picture", not differ(look["before", "looking-right"], look["after", "looking-right"]))
        check("which is not the one ahead", bool(differ(look["after", "ahead"], look["after", "looking-right"])))
        check("before: letting go faces forward", not differ(look["before", "ahead"], look["before", "let-go"]))
        # The pointer is at the picture's right edge while the drag is held.
        held, free = (image.crop((0, 0, image.width * 9 // 10, image.height)) for image in (look["after", "looking-right"], look["after", "let-go"]))
        check("after, when you walk or turn: letting go changes nothing (left 90% of the picture)", not differ(held, free))
        check("after Up the two builds stand in different places", bool(differ(look["before", "after-Up"], look["after", "after-Up"])))

        up, down = (picture("after", "limits", n) for n in ("straight-up", "straight-down"))
        lower = picture("after", "limits", "smaller-limit")
        check("straight up, straight down and 20° down differ", all(map(differ, (up, down, lower), (down, lower, up))))
        check("limits are saved", saved("limits") == "limited\nup 90\ndown 20\nreturn key\n")

        if (window / "after/key").exists():
            key = {n: picture("after", "key", n) for n in ("turned-right", "stepped-north", "paused", "turned-west", "dragged-on", "V")}
            check("a pause leaves the view turned", not differ(key["turned-west"], key["paused"]))
            check("a second drag goes on from there", bool(differ(key["paused"], key["dragged-on"])))
            check("V faces forward", bool(differ(key["dragged-on"], key["V"])))
            taps = [load(path, PICTURE[window.name]) for path in sorted((window / "after/taps").glob("[0-9][0-9]-*.png"))]
            most = max(map(lopsided, taps))
            check(f"two quick taps: all 14 frames look straight along the passage, {most:.1%} lopsided at most", len(taps) == 14 and most < 0.02)
            check("mode and return choice are saved", saved("key") == "full\nreturn key\n")
            check("the default mode is saved with its return choice", saved("wall") == "limited\nreturn move\n")
    return failed


if __name__ == "__main__":
    sys.exit(main(Path(sys.argv[1])) > 0)
