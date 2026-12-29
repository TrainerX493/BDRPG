"""Author planning only: reviewer uses actual private Sway screenshots to fill settings.json."""
from pathlib import Path
import json,sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from radial_steps import hold,wait_after,release,frame,center_of_rect,BRUSH_KEYS,LONG

def run(c):
    c.key("Ctrl+F")
    c.move(c.size[0]//2,c.size[1]-4)
    c.capture("calibration-floor")
    c.key("Ctrl+M");c.capture("calibration-select")
    c.key("Ctrl+F")
    # First pass may omit settings. Fill observed map rect/body/brush samples from captures,
    # then rerun to NEW output. This stage makes no model save or authoring action.
    f=Path(__file__).resolve().parent/"settings.json"
    if not f.is_file():
        c.record("calibration-only",reason="Observe physical panel bounds, anchor and row sample points before actual acceptance")
        return
    cfg=json.loads(f.read_text())
    role=next(r for r,h in cfg["binary_sha256"].items() if h==c.result["editor_sha256"])
    key=f"{c.options.size}-s{c.options.scale:g}"
    ui=cfg["ui"][key][role]
    if "map_rect_px" not in ui:
        c.record("calibration-only",reason="Missing observed map rect")
        return
    r=ui["map_rect_px"]; at=center_of_rect(r)
    edge=(round(r[2]-8*c.options.scale),round(r[3]-8*c.options.scale))
    for label,point in [("center",at),("edge",edge)]:
        press=hold(c,point)
        wait_after(press,LONG)
        c.capture(f"calibration-{label}-held")
        frame(c,f"calibration-{label}-held")
        c.key("Escape")
        release(c,press,above=250);c.capture(f"calibration-{label}-released")
    c.move(*at);c.key("P");c.capture("calibration-p-center");c.key("Escape")
    for name,hint in BRUSH_KEYS.items():
        c.key(hint);c.move(c.size[0]//2,c.size[1]-4)
        c.capture(f"calibration-row-{name.lower()}")
    c.key("Ctrl+F")
