"""A virtual mouse and keyboard for one private headless Sway, over the Wayland wire protocol."""
import os, socket, struct, tempfile, time

BTN_LEFT = 0x110
KEYS = {"Escape": 1, "Enter": 28, "Tab": 15, "A": 30, "E": 18, "F": 33, "Up": 103, "Left": 105, "Down": 108, "3": 4, "5": 6, "7": 8, "0": 11, "Backspace": 14, "Ctrl": 29, "S": 31, ".": 52, "End": 107}
KEYMAP = b'''xkb_keymap {
xkb_keycodes { include "evdev+aliases(qwerty)" };
xkb_types { include "complete" };
xkb_compat { include "complete" };
xkb_symbols { include "pc+us+inet(evdev)" };
};\0'''


def string(s):
    raw = s.encode() + b"\0"
    return struct.pack("<I", len(raw)) + raw + b"\0" * (-len(raw) % 4)


class Seat:
    def __init__(self, path, size):
        self.size, self.next_id = size, 2
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.settimeout(10)
        self.sock.connect(path)
        self.buffer = b""
        registry = self.new()
        self.send(self.msg(1, 1, struct.pack("<I", registry)))
        names = {}
        for obj, op, body in self.roundtrip():
            if obj == registry and op == 0:
                name, n = struct.unpack_from("<II", body)
                names[body[8:8 + n - 1].decode()] = name
        def bind(interface):
            new = self.new()
            self.send(self.msg(registry, 0, struct.pack("<I", names[interface]) + string(interface) + struct.pack("<II", 1, new)))
            return new
        seat = bind("wl_seat")
        pointers = bind("zwlr_virtual_pointer_manager_v1")
        keyboards = bind("zwp_virtual_keyboard_manager_v1")
        self.pointer, self.keyboard = self.new(), self.new()
        self.send(self.msg(pointers, 0, struct.pack("<II", seat, self.pointer)))
        self.send(self.msg(keyboards, 0, struct.pack("<II", seat, self.keyboard)))
        with tempfile.TemporaryFile() as f:
            f.write(KEYMAP)
            f.flush()
            socket.send_fds(self.sock, [self.msg(self.keyboard, 0, struct.pack("<II", 1, len(KEYMAP)))], [f.fileno()])
        self.roundtrip()

    def new(self):
        self.next_id += 1
        return self.next_id - 1

    @staticmethod
    def msg(obj, op, body=b""):
        return struct.pack("<II", obj, (8 + len(body)) << 16 | op) + body

    def send(self, data):
        self.sock.sendall(data)

    def roundtrip(self):
        done, events = self.new(), []
        self.send(self.msg(1, 0, struct.pack("<I", done)))
        while True:
            while len(self.buffer) >= 8:
                obj, word = struct.unpack_from("<II", self.buffer)
                size = word >> 16
                if len(self.buffer) < size:
                    break
                body, self.buffer = self.buffer[8:size], self.buffer[size:]
                if obj == 1 and word & 0xffff == 0:
                    raise RuntimeError(f"Wayland error {body!r}")
                if obj == done:
                    return events
                events.append((obj, word & 0xffff, body))
            data = self.sock.recv(65536)
            if not data:
                raise RuntimeError("compositor closed the connection")
            self.buffer += data

    def scroll(self, at, notches):
        self.pointer_events(("move", at))
        out = self.msg(self.pointer, 5, struct.pack("<I", 0))
        out += self.msg(self.pointer, 7, struct.pack("<IIii", self.now(), 0, int(notches * 15 * 256), notches))
        out += self.msg(self.pointer, 4)
        self.send(out); self.roundtrip()

    def button(self, code, down):
        self.send(self.msg(self.pointer, 2, struct.pack("<3I", self.now(), code, down)) + self.msg(self.pointer, 4))
        self.roundtrip()

    def now(self):
        return time.monotonic_ns() // 1_000_000 & 0xffffffff

    def pointer_events(self, *steps):
        """Send every step in one write, so the editor can receive them together."""
        out = b""
        for step in steps:
            if step[0] == "move":
                out += self.msg(self.pointer, 1, struct.pack("<5I", self.now(), *step[1], *self.size))
            else:
                out += self.msg(self.pointer, 2, struct.pack("<3I", self.now(), BTN_LEFT, step[0] == "down"))
            out += self.msg(self.pointer, 4)
        self.send(out)
        self.roundtrip()

    def key(self, name, ctrl=False):
        if ctrl:
            self.raw_key("Ctrl", 1)
            self.send(self.msg(self.keyboard, 2, struct.pack("<4I", 4, 0, 0, 0)))
        self.raw_key(name, 1)
        time.sleep(0.03)
        self.raw_key(name, 0)
        if ctrl:
            self.raw_key("Ctrl", 0)
            self.send(self.msg(self.keyboard, 2, struct.pack("<4I", 0, 0, 0, 0)))
        self.roundtrip()
        time.sleep(0.03)

    def raw_key(self, name, state):
        self.send(self.msg(self.keyboard, 1, struct.pack("<3I", self.now(), KEYS[name], state)))
