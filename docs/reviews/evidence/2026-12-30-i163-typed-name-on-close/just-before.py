"""Close the window right after the last input to a map name, without stopping the editor.

Each try renames the first map, types or pastes the end of a new name, and closes the window a few
milliseconds later. It then answers Cancel, saves and reads the name back from the project file.
The run ends early if the editor quits without a question. It fails unless every try kept its name.
"""
import json
import socket
import struct
import time

ROW, RENAME, CANCEL = (55, 100), (87, 160), (535, 384)
DELAYS = (0, 1, 2, 3, 5, 8, 10, 15, 20)
TRIES = 81


def run(check):
    editor = dict(check.processes)["editor"]
    sway = socket.socket(socket.AF_UNIX)
    sway.connect(str(next(check.runtime.glob("sway-ipc*.sock"))))

    def tap(chord):
        check.press(chord)
        check.release()

    def last_letter(word):
        for key in word[:-1]:
            check.key(key)
        return lambda: tap(word[-1])

    def burst(word):
        return lambda: [tap(key) for key in word]

    def paste(word):
        for key in word:
            check.key(key)
        check.key("Ctrl+A")
        check.key("Ctrl+X")
        return lambda: tap("Ctrl+V")

    def end():
        check.record("total", tries=number, kept=kept)
        if (number, kept) != (TRIES, TRIES):
            raise AssertionError(f"{kept} names kept in {number} tries, not {TRIES} in {TRIES}")

    number = kept = 0
    for how in (last_letter, burst, paste):
        for delay in DELAYS:
            for _ in range(3):
                number += 1
                word = "MAP" + "".join("ABCDEFGHIJ"[int(digit)] for digit in f"{number:02}")
                check.click(*ROW, "right")
                check.click(*RENAME)
                finish = how(word)
                finish()
                time.sleep(delay / 1000)
                sway.sendall(b"i3-ipc" + struct.pack("<II", 4, 0) + b"kill")
                sway.recv(4096)
                time.sleep(0.5)
                result = {"how": how.__name__, "ms_before": delay, "typed": word.lower()}
                if editor.poll() is not None:
                    check.record("LOST: quit without a question", **result)
                    check.processes.remove(("editor", editor))
                    return end()
                check.settle()
                if number == 1:
                    check.capture("asked")
                check.click(*CANCEL)
                check.key("Ctrl+S")
                name = json.loads((check.project / "project.json").read_text())["maps"][0]["name"]
                kept += name == word.lower()
                check.record("kept" if name == word.lower() else "LOST", name=name, **result)
    end()
