"""#382 with a real input method: text on both sides of the click that opens Elevation, in one update.

    tools/native-check.py EDITOR numeric OUT --steps ime.py --size 1280x720 --scale 1 \\
        -- --map 1 --elevation 0 --view 0.5,-0.5,30 --grid on

A zwp_input_method_v2 client on the private Sway types the text. SIGSTOP holds the editor while Sway
queues its input, so one update reads all of it. The same input in separate updates is the control.
Both must leave 9 in Find and 0.63 in Elevation, and the first paint must use 0.63.
The one update runs twice: the second time the client sends one more empty update after each text, as an
input method may."""
import glob, json, os, signal, struct, subprocess, time

# Outliner, Find, Elevation and the empty cell (2, 0), in physical pixels, and how much of the top to compare.
POINTS = {
    ("1280x720", 1): ((101, 61), (80, 100), (551, 34), (624, 412), (900, 110)),
    ("1280x720", 1.5): ((151, 91), (130, 150), (448, 78), (618, 484), (700, 165)),
    ("1366x768", 1): ((101, 61), (80, 100), (551, 34), (667, 436), (1000, 110)),
    ("1366x768", 1.5): ((151, 91), (130, 149), (361, 82), (660, 493), (820, 165)),
}


class Ime:
    def __init__(self, check):
        self.check, self.s, self.events = check, check.seat, []
        plain = self.s.roundtrip
        def roundtrip():
            got = plain()
            self.events.extend(got)
            return got
        self.s.roundtrip = roundtrip
        reg = self.s.new()
        self.s.send(1, 1, struct.pack("<I", reg))
        names = {}
        for obj, op, body in roundtrip():
            if obj == reg and op == 0:
                name, size = struct.unpack_from("<II", body)
                names[body[8:8 + size - 1].decode()] = name
        def bind(interface):
            new, raw = self.s.new(), interface.encode() + b"\0"
            self.s.send(reg, 0, struct.pack("<I", names[interface]) + struct.pack("<I", len(raw)) + raw
                        + b"\0" * (-len(raw) % 4) + struct.pack("<II", 1, new))
            return new
        seat, manager = bind("wl_seat"), bind("zwp_input_method_manager_v2")
        self.im = self.s.new()
        self.s.send(manager, 0, struct.pack("<II", seat, self.im))
        roundtrip()

    def count(self, op):
        self.s.roundtrip()
        return sum(o == self.im and p == op for o, p, _ in self.events)

    def active(self):
        return self.count(0) > self.count(1)

    def commit(self, text, clear=False):
        assert self.active(), "the input method isn't active"
        raw = text.encode() + b"\0"
        self.check.record("ime commit", text=text, activated=self.count(0), deactivated=self.count(1), done=self.count(5))
        self.s.send(self.im, 0, struct.pack("<I", len(raw)) + raw + b"\0" * (-len(raw) % 4))
        for _ in range(2 if clear else 1):
            self.s.send(self.im, 3, struct.pack("<I", self.count(5)))
            self.s.roundtrip()


def refocus(check):
    """Sway tells the editor's text input about a new input method on the next focus."""
    sock = glob.glob(str(check.runtime / "sway-ipc.*"))[0]
    for ws in ("2", "1"):
        subprocess.run(["swaymsg", "-s", sock, "workspace", ws], check=True, capture_output=True)
        time.sleep(0.6)
    check.settle()


def run(check):
    editor = dict(check.processes)["editor"].pid
    outliner, find, elevation, cell, (right, bottom) = POINTS[check.options.size, check.options.scale]
    ime, seat = Ime(check), check.seat
    refocus(check)

    def fields():
        """Find and the toolbar."""
        picture, row = check.pixels(), check.size[0] * 3
        return [picture[y * row:y * row + right * 3] for y in range(bottom)]

    def show(name):
        """Save the picture with the pointer out of the way."""
        check.move(check.size[0] // 2, check.size[1] - 3)
        check.capture(name)

    def same():
        """Whether the fields match the control at some moment: the text caret blinks."""
        try:
            return check.until(lambda: fields() == separate, 3, "same fields")
        except TimeoutError:
            return False

    def click_raw(at):
        check.record("click", at=at, button="left")
        seat.move(at)
        seat.button("left", True)
        seat.button("left", False)

    def wait():
        time.sleep(0.6)
        check.settle()

    def clear():
        check.key("Escape")
        check.click(*find)
        for key in ("Ctrl+A", "Delete", "Escape"):
            check.key(key)

    check.step("open the Outliner and choose Floor")
    check.click(*outliner)
    check.key("Ctrl+F")
    check.capture("1-ready")

    check.step("separate updates: 9 in Find, click Elevation, 0.63")
    check.click(*find)
    check.until(ime.active, 5, "active input method in Find")
    ime.commit("9"); wait()
    click_raw(elevation); wait()
    check.until(ime.active, 5, "active input method in Elevation")
    ime.commit("0.63"); wait()
    show("2-separate-updates")
    separate = fields()
    clear()

    together = []
    for name, cleared in (("3-one-update", False), ("4-one-update-cleared", True)):
        check.step(f"{name}: 9 in Find, click Elevation, 0.63")
        check.click(*find)
        check.until(ime.active, 5, "active input method in Find"); wait()
        os.kill(editor, signal.SIGSTOP)
        check.record("editor held")
        ime.commit("9", cleared)
        click_raw(elevation)
        ime.commit("0.63", cleared)
        time.sleep(0.2)
        check.record("editor released")
        os.kill(editor, signal.SIGCONT)
        wait()
        show(name)
        together.append(same())
        if not cleared:
            clear()

    check.step("first paint after the one update")
    check.click(*cell)
    check.key("Ctrl+S"); wait()
    check.capture("5-painted")
    floors = json.loads((check.project / "project.json").read_text())["maps"][0]["records"]["floors"]
    check.record("saved floors", floors=floors)
    levels = [floor["level_tenths"] for _, floor in floors if (floor["x"], floor["z"]) == (2, 0)]
    if together != [True, True] or levels != [63]:
        raise AssertionError(f"same Find and Elevation as separate updates: {together} without and with the extra "
                             f"empty update; the paint's level is {levels}, expected [63]")
