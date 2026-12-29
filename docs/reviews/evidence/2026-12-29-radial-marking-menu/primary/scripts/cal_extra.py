from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from radial_steps import *
def run(c):
    role,ui=setup(c)
    assert role=="trial"
    v=ui["probe"]
    c.step("observe native controls")
    c.key("Ctrl+F")
    c.capture("floor")
    c.click(*v["map2"])
    c.click(*v["map2"])
    c.capture("other-map")
    c.key("Escape")
    c.capture("tabs")
    c.capture("second-room")
    if "tab1" in v:
        c.click(*v["tab1"])
        park(c)
        c.capture("main-map")
        c.key("Ctrl+F")
        c.click(*v["outliner"])
        c.capture("outliner")
        quick_pick(c,ui,calibrate_brushes(c,ui),"ordinary",cell(c,ui,4,5),"Tile Space #92")
