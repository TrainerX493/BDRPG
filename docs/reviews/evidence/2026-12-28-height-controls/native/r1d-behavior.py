import json, hashlib, copy, time, signal

def run(c):
    path=c.project/'project.json'
    original=json.loads(path.read_bytes())
    records=original['maps'][0]['records']
    assert records['dimensions']['elevation_mm']==250
    assert records['dimensions']['wall_height_mm']==3000
    assert len(records['floors'])==4
    assert c.size==(1280,720)
    field=(384,34)
    wall=(1146,245)
    dialog=(564,388)
    park=(840,680)
    def snap(name):
        c.move(*park)
        c.capture(name)
    def type_height(at,text):
        c.click(*at)
        c.key('Ctrl+A')
        for key in text:
            c.key(key)
    def save(name):
        c.key('Ctrl+S')
        data=path.read_bytes()
        (c.out/(name+'.json')).write_bytes(data)
        actual=json.loads(data)
        r=actual['maps'][0]['records']
        c.record('model',name=name,sha256=hashlib.sha256(data).hexdigest(),floors=r['floors'],mm=r['dimensions']['wall_height_mm'])
        return actual
    def batch(at,keys):
        c.move(*at)
        editor=dict(c.processes)['editor']
        c.record('queued-field-click-and-keys',at=at,keys=keys)
        editor.send_signal(signal.SIGSTOP)
        try:
            time.sleep(.04)
            c.seat.button('left',True)
            c.seat.button('left',False)
            for key in keys:
                c.press(key)
                c.release()
        finally:
            editor.send_signal(signal.SIGCONT)
        c.settle()
    c.step('First paint at 0.25 without Enter')
    type_height(field,'0.25')
    snap('01-fine-draft')
    c.click(722,395)
    snap('02-first-paint')
    floor=copy.deepcopy(original)
    r=floor['maps'][0]['records']
    r['allocations']['nodes']+=1
    r['floors'].append([41,dict(x=6,z=0,level_tenths=25)])
    assert save('02-first-paint')==floor
    c.key('Ctrl+Z')
    undone=copy.deepcopy(original)
    undone['maps'][0]['records']['allocations']=r['allocations']
    assert save('03-undo')==undone
    c.key('Ctrl+Y')
    assert save('04-redo')==floor
    c.step('Directional floor nudges and drag')
    for i,(text,direction,expected) in enumerate([('0.25','Up','0.3'),('0.25','Down','0.2'),('0.3','Up','0.4'),('0.3','Down','0.2'),('-0.25','Up','-0.2'),('-0.25','Down','-0.3'),('-0.3','Up','-0.2'),('-0.3','Down','-0.4')]):
        type_height(field,text)
        c.key(direction)
        snap(f'key-{i}-{expected}')
        c.key('Enter')
    for i,(text,y,expected) in enumerate([('0.25',30,'0.3'),('0.25',39,'0.2'),('-0.25',30,'-0.2'),('-0.25',39,'-0.3')]):
        type_height(field,text)
        c.key('Enter')
        c.click(420,y)
        snap(f'arrow-{i}-{expected}')
    type_height(field,'0.0')
    c.key('Enter')
    c.drag(*field,23,0,moves=5)
    snap('05-floor-drag')
    assert save('05-floor-drag')==floor
    c.step('Wall draft, mixed pointer guard, Tab then deliberate Space')
    c.click(*wall)
    snap('06-wall-opening')
    batch(dialog,['1','.','3','5','Tab','Space'])
    snap('07-guarded-apply')
    assert json.loads(path.read_bytes())==floor
    c.key('Space')
    snap('08-applied')
    changed=copy.deepcopy(floor)
    changed['maps'][0]['records']['dimensions']['wall_height_mm']=3375
    assert save('08-applied')==changed
    c.key('Ctrl+Z')
    assert save('09-wall-undo')==floor
    c.key('Ctrl+Y')
    assert save('10-wall-redo')==changed
    c.step('Open existing 1.35, reject invalid and unchanged, check fine minimum')
    c.click(*wall)
    snap('11-reopened')
    type_height(dialog,'1.355')
    c.key('Tab')
    snap('12-invalid-cancel')
    c.key('Space')
    assert save('12-canceled')==changed
    c.click(*wall)
    type_height(dialog,'0.9')
    c.key('Down')
    snap('13-minimum-stopped')
    type_height(dialog,'0.89')
    c.key('Tab')
    c.key('Up')
    snap('14-minimum-valid')
    c.key('Enter')
    minimum=copy.deepcopy(changed)
    minimum['maps'][0]['records']['dimensions']['wall_height_mm']=2225
    assert save('15-minimum-applied')==minimum
    c.key('Ctrl+Z')
    assert save('16-minimum-undo')==changed
    c.step('Drag to the wall minimum then cancel')
    c.click(*wall)
    c.drag(*dialog,-68,0,moves=10)
    snap('17-minimum-drag')
    c.key('Escape')
    assert save('18-drag-canceled')==changed
