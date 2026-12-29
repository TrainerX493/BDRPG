from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent))
from accept3 import *
def run(c):
    role,ui=setup(c)
    assert role=="trial"
    c.step("right-first and left-first paste ownership")
    c.key("Ctrl+M")
    a=cell(c,ui,1,1);b=cell(c,ui,3,2)
    c.drag(*a,b[0]-a[0],b[1]-a[1],moves=6)
    c.key("Ctrl+C");c.key("Ctrl+V")
    p=world(c,ui,14.25,10.25)
    c.move(*p);c.capture("initial")
    zero={"0,0","1,0","2,0","0,1"}
    paste_shape(c,ui,"zero",zero)
    press=hold(c,p)
    wait_after(press,.25);button_raw(c,"left",True)
    wait_after(press,1.32);frame(c,"right-first-held");c.capture("right-first-held")
    paste_shape(c,ui,"right-first-cancel",set())
    release(c,press,above=1200);button_raw(c,"left",False);c.settle()
    c.capture("right-first-released")
    model(c,"right-first",FIXTURE)
    c.key("Ctrl+V");c.move(*p);paste_shape(c,ui,"restarted",zero)
    button_raw(c,"left",True);time.sleep(.15)
    press=button_raw(c,"right",True)
    wait_after(press,1.32);frame(c,"left-first-held");c.capture("left-first-held")
    release(c,press,above=1200);button_raw(c,"left",False);c.settle()
    c.capture("left-first-released");c.key("Ctrl+S")
    raw=(c.project/"project.json").read_bytes()
    (c.out/"model-placed.json").write_bytes(raw)
    got=json.loads(raw)
    m=got["maps"][0]["records"]
    new=[(n,v) for n,v in m["floors"] if n>199]
    assert {n for n,v in new}==set(range(200,204))
    assert {(v["x"],v["z"],v["level_tenths"]) for n,v in new}=={(13,9,0),(14,9,0),(15,9,0),(13,10,0)}
    target=next(n for n,v in new if v["x"]==13 and v["z"]==10)
    expected=copy.deepcopy(FIXTURE)
    rec=expected["maps"][0]["records"]
    rec["floors"].extend([n,v] for n,v in new)
    rec["boundaries"].append(dict(floor=target,side="east",boundary=dict(id=21,kind="wall")))
    rec["allocations"].update(nodes=203,boundaries=21)
    model(c,"left-first",expected,save=False)
    c.key("Escape");c.key("Ctrl+Z")
    undone=copy.deepcopy(FIXTURE);undone["maps"][0]["records"]["allocations"].update(nodes=203,boundaries=21)
    model(c,"undo",undone)
    c.key("Ctrl+Y");model(c,"redo",expected)
