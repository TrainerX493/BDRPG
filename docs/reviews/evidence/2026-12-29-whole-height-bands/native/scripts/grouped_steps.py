from pathlib import Path
import runpy,time
n=runpy.run_path(str(Path(__file__).with_name("native_steps.py")))
def type_height(c,ui,ticks,enter=True):
    c.click(*ui['field_px'])
    c.key('Ctrl+A')
    text=f"{ticks/100:.2f}"
    for ch in text:
        c.record('key',key=ch)
        c.press(ch)
        time.sleep(.06)
        c.release()
        time.sleep(.06)
    c.settle()
    if enter:c.key('Enter')
def run(c):
    n['run'].__globals__['type_height']=type_height
    n['run'](c)
