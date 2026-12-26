import subprocess,time
def run(check):
    check.click(51,12)
    check.click(82,252)
    check.click(334,105)
    check.key("Ctrl+Alt+9")
    check.capture("draft")
    sock=next(check.runtime.glob("sway-ipc*.sock"))
    subprocess.run(["swaymsg","-s",str(sock),"kill"],check=True)
    time.sleep(.6)
    check.capture("closed")
    check.move(305,675)
    check.seat.button("left", True)
    time.sleep(.12)
    check.seat.button("left", False)
    editor=dict(check.processes)["editor"]
    assert editor.wait(timeout=5)==0
    path=check.out/"home/.config/bdrpg/shortcuts.conf"
    assert "9" in path.read_text()
    assert "New project=Ctrl+Alt+9" in path.read_text()
    check.processes.remove(("editor",editor))
    check.start("reopened",str(check.options.editor),str(check.project))
    check.until(check.drawn,60,"reopened editor")
    check.settle()
    check.click(51,12)
    check.click(82,252)
    check.capture("reopened")
