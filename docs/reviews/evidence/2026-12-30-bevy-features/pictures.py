#!/usr/bin/env python3
"""Compare every picture two desktop builds draw: pictures.py BEFORE AFTER PROJECTS TOURS OUT

Runs each build's --capture and --tour over the same projects and settings, each build on its own
private headless Sway, and compares the results byte for byte. Sidecars are compared without the
build's commit. PROJECTS holds the examples' projects (see README.md); TOURS is fixtures/.
"""
import json, os, shutil, subprocess, sys, tempfile, time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

before, after, projects, tours, out = (Path(p).resolve() for p in sys.argv[1:6])
out.mkdir(parents=True)

SETTINGS = {
    "dark": ["--theme", "dark"],
    "light": ["--theme", "light", "--color-elevations", "on"],
    "scaled": ["--size", "1366x768", "--scale", "1.5"],
    "plain": ["--grid", "off", "--generated-walls", "off", "--elevation", "0"],
}
MAPS = {"two": (1, 2), "abbey": (1,), "bridge": (1,), "dense": (1,), "strata": (1, 2, 3)}
cases = {f"{p}-{m}-{s}": (p, ["--map", str(m), *args]) for p, maps in MAPS.items() for m in maps for s, args in SETTINGS.items()}
cases["strata-compare"] = "strata", ["--map", "1", "--compare", "2", "--compare-opacity", "40"]
cases["two-paste"] = "two", ["--map", "1", "--select", "0,0,3,3", "--paste", "6,0,1,1"]
TOUR = ["--size", "1366x768", "--scale", "1", "--color-elevations", "on", "--tour"]


def run(build, folder):
    folder.mkdir()
    runtime = Path(tempfile.mkdtemp(prefix="cap.", dir="/tmp"))
    config = folder / "sway.conf"
    config.write_text("xwayland disable\noutput HEADLESS-1 mode 1920x1200 scale 1\ndefault_border none\n"
                      'for_window [app_id=".*"] floating enable\n')
    env = {"PATH": os.environ["PATH"], "HOME": str(runtime), "XDG_RUNTIME_DIR": str(runtime), "LANG": "C.UTF-8",
           "WLR_BACKENDS": "headless", "WLR_HEADLESS_OUTPUTS": "1", "WLR_LIBINPUT_NO_DEVICES": "1", "WLR_RENDERER": "pixman"}
    sway = subprocess.Popen(["sway", "-c", config], env=env, stdout=(folder / "sway.log").open("w"), stderr=subprocess.STDOUT)
    try:
        while not (sockets := [p for p in runtime.glob("wayland-*") if p.is_socket()]):
            time.sleep(0.1)
        env["WAYLAND_DISPLAY"] = sockets[0].name
        jobs = {name: [project, *args, "--capture", folder / f"{name}.png"] for name, (project, args) in cases.items()}
        jobs |= {f"{p}-tour": [p, *TOUR, tours / f"{p}-tour.json", folder / f"{p}-tour"] for p in ("abbey", "bridge")}
        for name, args in jobs.items():
            done = subprocess.run([build, *args], cwd=projects, env=env, capture_output=True, text=True, timeout=300)
            if done.returncode:
                print(f"{folder.name} {name}: exit {done.returncode}: {(done.stdout + done.stderr)[-300:]}")
    finally:
        sway.terminate()
        sway.wait()
        shutil.rmtree(runtime, ignore_errors=True)


def content(path):
    if path.suffix != ".json":
        return path.read_bytes()
    return {k: v for k, v in json.loads(path.read_text()).items() if k not in ("commit", "dirty")}


with ThreadPoolExecutor() as pool:
    list(pool.map(run, (before, after), (out / "before", out / "after")))
one, two = ({str(p.relative_to(d)) for p in d.rglob("*") if p.suffix in (".png", ".json", ".jsonl")} for d in (out / "before", out / "after"))
differ = [n for n in sorted(one & two) if content(out / "before" / n) != content(out / "after" / n)]
print(f"{sum(n.endswith('.png') for n in one)} pictures among {len(one)} files on each side; "
      f"{len(one ^ two)} on one side only; {len(differ)} differ {differ[:20]}")
sys.exit(bool(differ or one ^ two or not one))
