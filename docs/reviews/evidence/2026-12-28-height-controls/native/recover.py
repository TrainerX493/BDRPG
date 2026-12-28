import json,hashlib,copy,signal,time
from PIL import Image
def start(c):
    global path,original
    path=c.project/'project.json'
    original=json.loads(path.read_bytes())
    assert original['project_version']==2
    assert original['maps'][0]['records']['dimensions']['wall_height_mm']==3000
    assert c.size==(1280,720)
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
    c.step('Prepare 3375 mm and verify precise reopen')
    open_wall(c)
    type_at(c,(564,388),'1.35')
    c.click(430,426)
    snap(c,'seed')
    model(c,'seed',wall(3375),True)
    open_wall(c)
    snap(c,'reopened')
    type_at(c,(564,388),'0.9')
    c.key('Down')
    snap(c,'down')
    type_at(c,(564,388),'0.89')
    c.move(840,680)
    snap(c,'typed')
    c.step('Settled Tab then a separate Up before Enter')
    c.key('Tab')
    snap(c,'after-tab')
    model(c,'tab',wall(3375))
    c.key('Up')
    snap(c,'after-up')
    model(c,'up',wall(3375))
    c.key('Enter')
    snap(c,'after-enter')
    model(c,'enter',wall(3375),True)
    c.step('Probe next Tab and deliberately click Apply')
    c.key('Tab')
    snap(c,'next-tab')
    model(c,'next-tab',wall(3375))
    c.click(430,426)
    snap(c,'clicked')
    model(c,'clicked',wall(2225),True)
    history(c,wall(3375),wall(2225))

