from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from accept3 import *
def run(c):
    role,ui=setup(c)
    assert role=="trial"
    c.key("Ctrl+F")
    c.capture("floor")
    c.move(63,121)
    for i in range(2):
        button_raw(c,"left",True);time.sleep(.055)
        button_raw(c,"left",False);time.sleep(.065)
    c.settle()
    c.capture("second-room")
    c.key("Escape");c.capture("tabs")
    c.step("keyboard P and focus")
    c.move(*center_of_rect(ui["map_rect_px"]))
    c.key("P");c.capture("p-open")
    for i in range(12):
        c.key("Tab");c.capture(f"p-tab-{i:02}")
    c.key("Space");c.capture("p-space")
    c.key("Escape")
