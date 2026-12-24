"""#133: real pointer and key input for tools/native-check.py --steps. The case is the output
folder's name: same, look, menu, limits, wall, taps or key (README.md says what each one does)."""
import time
from pathlib import Path

# Logical points, read off the captured frames.
PLAY = {("1366x768", 1): (1030, 61), ("1366x768", 1.5): (573, 61), ("1280x720", 1): (943, 61), ("1280x720", 1.5): (517, 61)}
PICTURE = {("1366x768", 1): (1014, 73, 344, 194), ("1366x768", 1.5): (607.4, 73.4, 245, 138),
           ("1280x720", 1): (928, 73, 344, 194), ("1280x720", 1.5): (564.7, 73.4, 216.6, 122)}
# After only: there the longer menu opens upward.
SHORT = {("1280x720", 1.5): -183}
ROWS = {"off": 282, "limited": 303, "full": 324, "up": 354, "down": 375, "release": 423, "walk": 444, "key": 465}


class Look:
    def __init__(self, check):
        self.check, self.scale = check, check.options.scale
        # A slow machine can show three equal frames before the editor answers. Give it time first.
        settle = check.settle
        check.settle = lambda *args: (time.sleep(0.35), settle(*args))
        self.window = (check.options.size, check.options.scale)
        self.count = 0
        x, y, w, h = PICTURE[self.window]
        self.center, self.picture = (x + w / 2, y + h / 2), (w, h)

    def at(self, x, y):
        return round(x * self.scale), round(y * self.scale)

    def shot(self, name):
        self.check.capture(f"{self.count:02}-{name}")
        self.count += 1

    def away(self):
        """Off the picture and the map, so no hint or hover is in a frame."""
        self.check.move(*self.at(self.center[0], self.check.size[1] / self.scale - 4))

    def play(self):
        self.check.click(*self.at(*PLAY[self.window]))
        self.away()

    def drag(self, x, y, hold=None):
        """Drag by fractions of the picture, holding for a frame if named, then let go."""
        c, (px, py), (w, h) = self.check, self.center, self.picture
        c.record("look", by=[x, y])
        c.seat.move(self.at(px, py))
        time.sleep(0.1)
        c.seat.button("left", True)
        time.sleep(0.1)
        for i in range(1, 9):
            c.seat.move(self.at(px + w * x * i / 8, py + h * y * i / 8))
            time.sleep(0.05)
        if hold:
            c.settle()
            self.shot(hold)
        c.seat.button("left", False)
        c.settle()
        self.away()

    def menu(self):
        self.check.click(*self.at(91, 12))
        self.check.move(*self.at(150, 282))

    def row(self, name):
        shift = SHORT.get(self.window, 0) if self.check.out.parent.name == "after" else 0
        return self.at(408 if name in ("up", "down") else 325, ROWS[name] + shift)

    def choose(self, *names):
        for name in names:
            self.menu()
            self.check.click(*self.row(name))
        self.away()

    def limit(self, name, digits):
        self.check.click(*self.row(name))
        for digit in digits:
            self.check.key(digit)
        self.check.key("Enter")

    def saved(self):
        file = Path(self.check.out / "home/.config/bdrpg/preview-look.conf")
        self.check.record("saved", text=file.read_text() if file.exists() else None)


def same(look):
    """The defaults, on both builds: every frame must match master."""
    look.play()
    for i, (x, y) in enumerate([(0.3, 0), (-0.7, 0), (0, -0.25), (0, -0.8), (0, 0.25), (0.2, 0.7)]):
        look.drag(x, y, f"held-{i}")
    look.shot("released")
    look.choose("full")
    for i, (x, y) in enumerate([(0.3, -0.2), (-0.45, 0.3)]):
        look.drag(x, y, f"full-held-{i}")
    look.check.key("Up")
    look.shot("stepped")
    look.check.key("Down")
    look.check.key("Right")
    look.shot("turned")
    for i in range(4):
        look.check.key("Up")
    look.shot("on-the-rise")
    look.drag(-0.2, 0.3, "rise-held")
    look.shot("rise-released")


def sideways(look):
    """Look right, let go, press Up. After first chooses "When you walk or turn"."""
    look.play()
    if look.check.out.parent.name == "after":
        look.choose("walk")
    look.shot("ahead")
    look.drag(0.5, 0.1, "looking-right")
    look.shot("let-go")
    look.check.key("Up")
    look.shot("after-Up")


def menu(look):
    look.play()
    look.menu()
    look.shot("menu")


def limits(look):
    """After only: 90 and 90, straight up and down, then a smaller limit with a tilted view."""
    look.play()
    look.choose("key")
    look.menu()
    look.limit("up", "90")
    look.limit("down", "90")
    look.shot("menu-90")
    look.check.key("Escape")
    look.check.key("Escape")
    look.away()
    look.drag(0, -0.7)
    look.shot("straight-up")
    look.check.key("V")
    look.drag(0, 0.7)
    look.shot("straight-down")
    look.menu()
    look.limit("down", "20")
    look.shot("menu-20")
    look.check.key("Escape")
    look.check.key("Escape")
    look.away()
    look.shot("smaller-limit")
    look.saved()


def wall(look):
    """After only: turn to a wall in view and nudge it."""
    look.play()
    look.choose("walk")
    look.check.key("Up")
    look.shot("north-side")
    look.drag(0.5, 0)
    look.check.key("Up")
    look.shot("stepped-east")
    look.drag(-0.5, 0.15)
    look.shot("looking-north-at-the-wall")
    look.check.record("press", key="Up")
    look.check.press("Up")
    for i in range(10):
        look.shot(f"up-held-{i}")
    look.check.release()
    look.check.settle()
    look.shot("facing-the-wall")
    look.saved()


def taps(look):
    """After only: look East along the passage and tap Up twice, the second time within the first step."""
    look.play()
    look.choose("full", "walk")
    look.drag(0.25, 0)
    look.shot("looking-east")
    for tap in range(2):
        look.check.record("tap", key="Up")
        look.check.press("Up")
        look.check.release()
        look.shot(f"tap-{tap}")
    for i in range(10):
        look.shot(f"after-taps-{i}")
    look.check.settle()
    look.shot("two-steps-east")


def key(look):
    """After only: the view stays turned through a step, a turn, Pause and a second drag, until V."""
    look.play()
    look.choose("full", "key")
    look.drag(0.25, 0.1)
    look.shot("turned-right")
    look.check.key("Up")
    look.shot("stepped-north")
    look.check.key("Left")
    look.shot("turned-west")
    look.check.key("Space")
    look.shot("paused")
    look.check.key("Space")
    look.drag(0.25, 0)
    look.shot("dragged-on")
    look.check.key("V")
    look.shot("V")
    look.saved()


def run(check):
    case = check.out.name
    {"same": same, "look": sideways, "menu": menu, "limits": limits, "wall": wall, "taps": taps, "key": key}[case](Look(check))
