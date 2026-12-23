"""How tools/native-check.py reports a run that doesn't finish. Fakes stand in for Sway, grim and the editor."""
import json, os, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent / "tools/native-check.py"
SWAY = '''#!{python}
import os, socket, time
print(os.environ["XDG_RUNTIME_DIR"], flush=True)
s = socket.socket(socket.AF_UNIX)
s.bind(os.environ["XDG_RUNTIME_DIR"] + "/wayland-1")
time.sleep(60)
'''
BLANK = '''#!{python}
import sys
sys.stdout.buffer.write(b"P6\\n64 64\\n255\\n" + bytes(64 * 64 * 3))
'''


def script(path, text):
    path.write_text(text.format(python=sys.executable))
    path.chmod(0o755)


with tempfile.TemporaryDirectory() as tmp:
    tmp = Path(tmp)
    (tmp / "project").mkdir()
    (tmp / "project/project.json").write_text('{"maps": []}')
    (tmp / "none").mkdir()
    (tmp / "bin").mkdir()
    script(tmp / "bin/sway", SWAY)
    script(tmp / "bin/grim", BLANK)
    script(tmp / "crash", "#!/bin/sh\necho 'ERROR no display' >&2\nexit 7\n")
    script(tmp / "blank", "#!/bin/sh\nexec sleep 60\n")

    def start(name, editor, path="bin", *options):
        argv = [sys.executable, "-B", str(TOOL), str(tmp / editor), str(tmp / "project"), str(tmp / name), *options]
        env = {**os.environ, "PATH": f"{tmp / path}:/usr/bin:/bin" if path == "bin" else str(tmp / path)}
        return subprocess.Popen(argv, env=env, stdout=subprocess.DEVNULL)

    def expect(name, process, code, status, step, reason):
        assert process.wait(20) == code, (name, process.returncode)
        result = json.loads((tmp / name / "result.json").read_text())
        found = (result["status"], result["step"])
        assert found == (status, step) and reason in result["reason"], (name, result)

    def at_editor(name, process):
        end = time.monotonic() + 15
        while not (tmp / name / "editor.log").exists():
            assert process.poll() is None and time.monotonic() < end, name
            time.sleep(0.02)

    missing, crash = start("missing", "blank", "none"), start("crashed", "crash")
    late = start("late", "blank", "bin", "--limit", "2")
    stopped, killed = start("stopped", "blank"), start("killed", "blank")
    for name, process, number in (("stopped", stopped, signal.SIGTERM), ("killed", killed, signal.SIGKILL)):
        at_editor(name, process)
        process.send_signal(number)
    opening = "open the editor"
    expect("missing", missing, 2, "not run", "start", "sway and grim not installed")
    expect("crashed", crash, 1, "failed", opening, "editor exited with 7: ERROR no display")
    expect("late", late, 1, "failed", opening, "took over 2 s")
    expect("stopped", stopped, 3, "interrupted", opening, "SIGTERM")
    expect("killed", killed, -signal.SIGKILL, "interrupted", opening, "no reason recorded")
    shutil.rmtree((tmp / "killed/sway.log").read_text().strip())

print("native-check reports: ok")
