"""How tools/native-check.py reports a run that doesn't finish. Fakes stand in for Sway, grim and the editor."""
import json, os, signal, subprocess, sys, tempfile, time
from pathlib import Path

TOOL = Path(__file__).resolve().parent.parent / "tools/native-check.py"
SWAY = '''#!{python}
import contextlib, os, socket, time
print(os.getpid(), os.environ["XDG_RUNTIME_DIR"], flush=True)
s = socket.socket(socket.AF_UNIX)
with contextlib.suppress(OSError):
    s.bind(os.environ["XDG_RUNTIME_DIR"] + "/wayland-1")
time.sleep(60)
'''
# Runs the check, but kills it the moment it has launched Sway.
KILLED_AT_LAUNCH = '''
import os, runpy, signal, subprocess, sys
class Popen(subprocess.Popen):
    def __init__(self, argv, **options):
        super().__init__(argv, **options)
        if any(arg.endswith("/sway") for arg in argv):
            print(self.pid, os.environ["XDG_RUNTIME_DIR"], flush=True)
            os.kill(os.getpid(), signal.SIGKILL)
subprocess.Popen = Popen
sys.argv = sys.argv[1:]
runpy.run_path(sys.argv[0], run_name="__main__")
'''
# Runs the check, but kills it as it starts to clean up.
KILLED_AT_CLEANUP = '''
import os, runpy, signal, sys
sys.argv = sys.argv[1:]
check = runpy.run_path(sys.argv[0])
check["Check"].close = lambda self: os.kill(os.getpid(), signal.SIGKILL)
check["main"]()
'''
BLANK = '''#!{python}
import sys
sys.stdout.buffer.write(b"P6\\n1280 720\\n255\\n" + bytes(1280 * 720 * 3))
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
    script(tmp / "blank", "#!/bin/sh\necho $$\nexec sleep 60\n")

    def start(name, editor, path="bin", *options, python=(), stdout=subprocess.DEVNULL):
        argv = [sys.executable, "-B", *python, TOOL, tmp / editor, tmp / "project", tmp / name, *options]
        env = {**os.environ, "PATH": str(tmp / path) + (":/usr/bin:/bin" if path != "none" else ""),
               "pids": str(bystander.pid)}
        return subprocess.Popen(argv, env=env, stdout=stdout)

    def expect(name, process, code, status, step, reason):
        assert process.wait(20) == code, (name, process.returncode)
        result = json.loads((tmp / name / "result.json").read_text())
        found = (result["status"], result["step"])
        assert found == (status, step) and reason in result["reason"], (name, result)

    def at_editor(name, process):
        end = time.monotonic() + 15
        while not ((tmp / name / "editor.log").exists() and (tmp / name / "editor.log").read_text()):
            assert process.poll() is None and time.monotonic() < end, name
            time.sleep(0.02)

    bystander = subprocess.Popen(["sleep", "60"])
    launch = start("launch", "blank", python=("-c", KILLED_AT_LAUNCH), stdout=subprocess.PIPE)
    cleanup = start("cleanup", "crash", python=("-c", KILLED_AT_CLEANUP))
    missing, crash = start("missing", "blank", "none"), start("crashed", "crash")
    sized = start("sized", "blank", "bin", "--size", "abc")
    limited = start("limited", "blank", "bin", "--limit", "9000000000000")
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
    expect("launch", launch, -signal.SIGKILL, "interrupted", "start Sway", "no reason recorded")
    expect("cleanup", cleanup, -signal.SIGKILL, "interrupted", opening, "no reason recorded")
    expect("sized", sized, 2, "not run", "start", "--size abc")
    expect("limited", limited, 2, "not run", "start", "--limit 9000000000000")
    for name in ("launch", "late", "stopped", "killed"):
        log = launch.stdout.read() if name == "launch" else (tmp / name / "sway.log").read_bytes()
        sway, runtime = log.splitlines()[-1].split()
        left = [Path("/proc", sway.decode()), Path(runtime.decode())]
        if name != "launch":
            left.append(Path("/proc", (tmp / name / "editor.log").read_text().strip()))
        end = time.monotonic() + 5
        while any(path.exists() for path in left):
            assert time.monotonic() < end, (name, "left behind", [p for p in left if p.exists()])
            time.sleep(0.02)
    assert bystander.poll() is None, "killed a process it didn't start"
    bystander.kill()

print("native-check reports: ok")
