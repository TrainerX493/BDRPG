"""Type a whole name and close the window while the editor is stopped, so that both reach it in one frame."""
import os
import signal
import subprocess
import time


def run(check):
    editor = dict(check.processes)["editor"]
    check.click(55, 100, "right")
    check.click(87, 160)
    os.kill(editor.pid, signal.SIGSTOP)
    try:
        for key in "GARDEN":
            check.record("key", key=key)
            check.press(key)
            time.sleep(0.03)
            check.release()
        sock = next(check.runtime.glob("sway-ipc*.sock"))
        check.record("close window")
        subprocess.run(["swaymsg", "-s", str(sock), "kill"], check=True, capture_output=True)
        time.sleep(0.3)
    finally:
        os.kill(editor.pid, signal.SIGCONT)
    time.sleep(1.5)
    if editor.poll() is None:
        check.settle()
        check.capture("asked")
        return
    check.record("editor quit", code=editor.returncode)
    check.processes.remove(("editor", editor))
