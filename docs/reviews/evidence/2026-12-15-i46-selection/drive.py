#!/usr/bin/env python3
"""Drive the native editor over BRP: select, copy, paste, turn, mirror, place, undo, redo, save."""
import json, sys, time, urllib.request
URL = "http://127.0.0.1:15702"
OUT = sys.argv[1]
log = []
def call(method, params=None):
    body = {"jsonrpc": "2.0", "id": 1, "method": method}
    if params is not None:
        body["params"] = params
    req = urllib.request.Request(URL, json.dumps(body).encode(), {"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=30) as r:
        res = json.load(r)
    log.append({"method": method, "params": params, "response": res})
    if "error" in res:
        raise SystemExit(f"{method}: {res['error']}")
    return res.get("result")
def wait(s=0.6): time.sleep(s)
def shot(name):
    call("brp_extras/screenshot", {"path": f"{OUT}/{name}.png"}); wait(1.5)
def at(wx, wz):  # world position -> window point at --view 13,9,24, 1366x768, scale 1
    return [385 + (wx - 1) * 24, 203 + (wz - 1) * 24]
def keys(*k): call("brp_extras/send_keys", {"keys": list(k), "duration_ms": 120}); wait()
for _ in range(60):
    try: call("rpc.discover"); break
    except Exception: time.sleep(1)
win = call("world.query", {"data": {"components": []}, "filter": {"with": ["bevy_window::window::Window"]}})
entity = win[0]["entity"]
call("world.mutate_components", {"entity": entity, "component": "bevy_window::window::Window", "path": ".focused", "value": True})
wait(1)
shot("01-start")
keys("KeyM")
call("brp_extras/drag_mouse", {"button": "Left", "start": at(1.2, 1.2), "end": at(4.8, 5.8), "frames": 20}); wait(1.5)
shot("02-selected")
keys("ControlLeft", "KeyC")
keys("ControlLeft", "KeyV")
call("brp_extras/move_mouse", {"position": at(24.5, 15.5)}); wait()
shot("03-preview")
call("brp_extras/click_mouse", {"button": "Right"}); wait()
shot("04-turned")
keys("KeyH")
shot("05-mirrored")
call("brp_extras/click_mouse", {"button": "Left"}); wait()
shot("06-placed")
keys("Escape")
keys("ControlLeft", "KeyZ")
shot("07-undone")
keys("ControlLeft", "ShiftLeft", "KeyZ")
shot("08-redone")
keys("ControlLeft", "KeyS"); wait(1.5)
shot("09-saved")
json.dump(log, open(f"{OUT}/brp-log.json", "w"), indent=1)
try: call("brp_extras/shutdown")
except Exception: pass
