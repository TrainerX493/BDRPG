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
    c.step("map tab ownership")
    c.click(273,36)
    c.capture("back-home")
    sigs=calibrate_brushes(c,ui)
    c.key("Ctrl+F")
    at=(565,397)
    press=hold(c,at);wait_after(press,.42)
    c.capture("held");frame(c,"held")
    c.click(437,36);c.capture("attempt-map")
    move_raw(c,(629,411));time.sleep(.06)
    release(c,press,above=250)
    c.capture("attempt-map-release")
    brush(c,ui,sigs,"Floor")
    c.click(437,36);c.capture("second-again")
    c.click(273,36);c.capture("returned")
    model(c,"after-tabs",FIXTURE)
    radial_choice(c,ui,sigs,at,at,"Wall","fresh-choice")
    model(c,"fresh",FIXTURE)
