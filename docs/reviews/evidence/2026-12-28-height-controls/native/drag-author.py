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
    c.step('Floor drag to fine elevation and paint immediately')
    type_at(c,(384,34),'0.0')
    c.key('Enter')
    c.drag(384,34,23,0,moves=3)
    c.move(840,680)
    snap(c,'floor-drag')
    model(c,'floor-draft',original)
    c.click(722,395)
    snap(c,'paint')
    new=copy.deepcopy(original)
    records=new['maps'][0]['records']
    records['allocations']['nodes']+=1
    records['floors'].append([41,dict(x=6,z=0,level_tenths=23)])
    model(c,'paint',new,True)
    old=copy.deepcopy(original)
    old['maps'][0]['records']['allocations']=records['allocations']
    history(c,old,new)
    c.step('Wall fine drag then explicit Apply and history')
    open_wall(c)
    c.drag(564,388,23,0,moves=3)
    c.move(840,680)
    snap(c,'wall-drag')
    model(c,'wall-draft',new)
    c.click(430,426)
    snap(c,'applied')
    changed=copy.deepcopy(new)
    changed['maps'][0]['records']['dimensions']['wall_height_mm']=3575
    model(c,'applied',changed,True)
    c.key('Ctrl+Z')
    snap(c,'wall-undo')
    model(c,'wall-undo',new,True)
    c.key('Ctrl+Y')
    snap(c,'wall-redo')
    model(c,'wall-redo',changed,True)
    open_wall(c)
    snap(c,'reopen')
    c.drag(564,388,-96,0,moves=12)
    c.move(840,680)
    snap(c,'minimum')
    model(c,'minimum',changed)
    c.key('Escape')
    model(c,'canceled',changed,True)
    c.step('Lower floor limit, inspect drag clamp')
    c.drag(384,34,-165,0,moves=20)
    c.move(840,680)
    snap(c,'floor-min')
    model(c,'floor-min',changed,True)

