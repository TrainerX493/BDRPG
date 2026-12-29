from pathlib import Path
import runpy
n=runpy.run_path(str(Path(__file__).with_name("native_steps.py")))
def type_height(c,ui,ticks,enter=True):
    c.click(*ui['field_px'])
    c.key('Ctrl+A')
    text={50:'.5',51:'.51',60:'.6',-49:'-.49',-50:'-.5',-51:'-.51',63:'.63'}[ticks]
    for ch in text:c.key(ch)
    if enter:c.key('Enter')
def run(c):
    n['run'].__globals__['type_height']=type_height
    n['run'](c)
