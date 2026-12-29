from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from accept2 import *
def run(c):
    role,ui=setup(c)
    assert role=="trial"
    c.key("Ctrl+F")
    c.capture("floor")
    c.click(63,121);c.click(63,121)
    c.capture("second-room")
    c.key("Escape");c.capture("tabs")
    c.step("keyboard P and focus")
    c.move(*center_of_rect(ui["map_rect_px"]))
    c.key("P");c.capture("p-open")
    c.key("Tab");c.capture("p-tab")
    c.key("Space");c.capture("p-space")
    c.key("Escape")
