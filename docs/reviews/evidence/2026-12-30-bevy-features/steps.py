"""Real pointer, keyboard and clipboard input for tools/native-check.py --steps, on the abbey project.

Each picture is compared between the two builds. A focused text field blinks its cursor, so those
steps leave the field before the picture is taken.
"""
import time


def run(check):
    w, h = check.size

    def shot(name):
        check.move(w * 2 // 5, h - 3)
        check.capture(name)

    def type_text(text):
        for letter in text:
            check.press(letter)
            time.sleep(0.05)
            check.release()
            time.sleep(0.05)

    def elevation(text):
        check.click(384, 34)
        check.key("Ctrl+A")
        type_text(text) if text else check.key("Ctrl+V")

    check.step("text and clipboard")
    check.key("Ctrl+F")
    elevation("0.5"); check.key("Ctrl+A"); check.key("Ctrl+C"); check.key("Enter"); shot("elevation-typed")
    elevation("0.25"); check.key("Enter"); shot("elevation-second")
    elevation(""); check.key("Enter"); shot("elevation-pasted")
    elevation("0"); check.key("Enter"); shot("elevation-zero")
    check.click(101, 61); check.click(80, 100); type_text("288"); check.key("Enter"); shot("searched")
    check.step("menus and dialogs")
    check.click(91, 12); check.capture("view-menu"); check.key("Escape")
    check.click(52, 12); check.capture("edit-menu"); check.key("Escape"); shot("menus-closed")
    check.step("Geometry and Preview")
    check.click(1204, 38); shot("geometry"); check.wheel(1090, 160, -3); shot("geometry-zoomed")
    check.click(958, 61); shot("preview")
    check.key("Space"); shot("playing")
    for n, key in enumerate(("W", "W", "D", "A", "S", "E")):
        check.key(key); check.capture(f"walk-{n}")
    check.key("Escape"); shot("stopped")
    check.step("selection")
    check.key("Ctrl+M"); check.drag(400, 300, 120, 90); shot("selected")
    check.key("Ctrl+C"); check.key("Ctrl+V"); check.move(285, 630); check.capture("paste-held")
    check.click(285, 630); shot("pasted")
    check.key("Escape"); check.key("Ctrl+Z"); shot("undone")
