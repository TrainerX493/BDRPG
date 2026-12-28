import json, time, copy, hashlib
from pathlib import Path

def run(c):
    path=c.project/'project.json'
    def snapshot(name,save=False):
        if save:
            c.key("Ctrl+S")
            c.settle()
        c.capture(name)
        data=path.read_bytes()
        (c.out/(name+'.json')).write_bytes(data)
        project=json.loads(data)
        records=project['maps'][0]['records']
        c.record('saved-model',name=name,sha256=hashlib.sha256(data).hexdigest(),
                 auto_wall=records['exterior_walls'],floors=records['floors'],
                 allocations=records['allocations'])
        return project

    def button(down):
        c.record('button',button='left',down=down)
        c.seat.button('left',down)
        time.sleep(.1)
        c.settle()

    c.step('focus Auto Wall from Elevation')
    original=snapshot('01-original')
    base=original['maps'][0]['records']
    assert base['exterior_walls'] is False and len(base['floors'])==4
    c.click(384,34)
    c.key('Ctrl+A')
    c.key('0')
    c.capture('02-elevation')
    c.key('Tab')
    c.capture('03-focused')
    c.step('hold a two-cell Floor drag and toggle Auto Wall with Space')
    c.move(670,395)
    button(True)
    c.move(696,395)
    c.capture('04-held')
    c.key('Space')
    c.capture('05-space')
    button(False)
    c.move(880,690)
    c.capture('06-released')
    c.key('Escape')
    c.capture('06-unfocused')
    released=snapshot('07-saved',True)
    toggled=copy.deepcopy(original)
    toggled['maps'][0]['records']['exterior_walls']=True
    if released!=toggled:
        c.step('inspect extra paint on release')
        c.key('Ctrl+Z')
        one=snapshot('08-undo',True)
        c.key('Ctrl+Z')
        two=snapshot('09-second-undo',True)
        c.record('extra-paint',one_undo_is_setting_only=one==toggled,
                 two_undo_floors=two['maps'][0]['records']['floors'])
        raise AssertionError('release changed more than the Auto Wall setting')
    c.step('verify setting-only history')
    c.key('Ctrl+Z')
    assert snapshot('08-undo',True)==original, 'one Undo did not restore the original project'
    c.key('Ctrl+Z')
    assert snapshot('09-undo-limit',True)==original, 'second Undo changed the project'
    c.key('Ctrl+Y')
    assert snapshot('10-redo',True)==toggled, 'Redo did not restore only the setting'
    c.key('Ctrl+Y')
    assert snapshot('11-redo-limit',True)==toggled, 'second Redo changed the project'
    c.step('fresh Floor click and one Undo')
    c.click(722,395)
    c.move(880,690)
    fresh=snapshot('12-fresh',True)
    record=fresh['maps'][0]['records']
    expected=copy.deepcopy(toggled)
    expected_records=expected['maps'][0]['records']
    expected_records['allocations']['nodes']+=1
    expected_records['floors'].append([41,{'x':6,'z':0,'level_tenths':0}])
    assert fresh==expected, 'fresh click did not add just the intended floor'
    c.key('Ctrl+Z')
    restored=snapshot('13-fresh-undo',True)
    toggled['maps'][0]['records']['allocations']=record['allocations']
    assert restored==toggled, 'Undo did not preserve setting and retired floor ID'
    c.key('Ctrl+Y')
    assert snapshot('14-fresh-redo',True)==fresh, 'Redo did not restore the single painted floor'
