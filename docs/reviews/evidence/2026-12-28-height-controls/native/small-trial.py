import json,hashlib,copy,signal,time
from PIL import Image
def start(c):
    global path,original
    path=c.project/'project.json'
    original=json.loads(path.read_bytes())
    assert original['project_version']==2
    assert original['maps'][0]['records']['dimensions']['wall_height_mm']==3000
    assert c.size in [(1280,720),(1366,768)]
def model(c,name,expected,save=False):
    if save: c.key('Ctrl+S')
    data=path.read_bytes()
    (c.out/(name+'.json')).write_bytes(data)
    actual=json.loads(data)
    r=actual['maps'][0]['records']
    c.record('model',name=name,sha256=hashlib.sha256(data).hexdigest(),mm=r['dimensions']['wall_height_mm'],floors=r['floors'],whole_model_match=actual==expected)
    assert actual==expected,name
def wall(mm):
    data=copy.deepcopy(original)
    data['maps'][0]['records']['dimensions']['wall_height_mm']=mm
    return data
def type_at(c,at,text):
    c.click(*at)
    c.key('Ctrl+A')
    for key in text: c.key(key)
def snap(c,name):
    c.capture(name)
def open_wall(c):
    c.click(1146,245)
    c.move(840,680)
def batch(c):
    proc=dict(c.processes)['editor']
    c.record('queued-keys',keys=['Tab','Up'],pid=proc.pid)
    proc.send_signal(signal.SIGSTOP)
    try:
        time.sleep(.05)
        for key in ['Tab','Up']:
            c.press(key)
            c.release()
        c.seat.roundtrip()
    finally:
        proc.send_signal(signal.SIGCONT)
    c.settle()
def history(c,old,new):
    c.key('Ctrl+Z')
    snap(c,'undo')
    model(c,'undo',old,True)
    c.key('Ctrl+Y')
    snap(c,'redo')
    model(c,'redo',new,True)
def run(c):
    start(c)
    large=c.size==(1366,768)
    base='base' in c.out.name
    c.step('Matched opening Brushes and Wall dialog')
    snap(c,'brushes')
    c.click(*( (1168,367) if large else (1146,245) ))
    c.move(*( (1000,715) if large else (840,680) ))
    snap(c,'wall')
    c.key('Escape')
    model(c,'closed',original)
    c.step('Opening Floor typing without Exact')
    type_at(c,(577,51) if large else (384,34),'0.25')
    snap(c,'floor-typed')
    c.key('Enter')
    snap(c,'floor-enter')
    model(c,'floor',original,True)
    c.step('Wall typing without Exact')
    c.click(*( (1168,367) if large else (1146,245) ))
    type_at(c,(564,378 if base else 388),'1.35')
    c.move(*( (1000,715) if large else (840,680) ))
    snap(c,'wall-typed')
    model(c,'draft',original)
    if base:
        c.key('Tab')
        snap(c,'wall-tab')
        c.key('Escape')
        model(c,'canceled',original,True)
    else:
        c.key('Tab')
        snap(c,'wall-tab')
        c.key('Enter')
        snap(c,'applied')
        model(c,'applied',wall(3375),True)

