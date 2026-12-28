import copy
import json
import signal
import time

def run(c):
    path = c.project / 'project.json'
    original = json.loads(path.read_bytes())

    def save(name):
        c.key('Ctrl+S')
        c.settle()
        data = path.read_bytes()
        (c.out / (name+'.json')).write_bytes(data)
        return json.loads(data)

    def batch(x, y, keys):
        c.move(x,y)
        editor = dict(c.processes)['editor']
        c.record('queue-click-and-keys', at=[x,y], keys=keys)
        editor.send_signal(signal.SIGSTOP)
        try:
            time.sleep(.04)
            c.seat.button('left', True)
            c.seat.button('left', False)
            for key in keys:
                c.press(key)
                c.release()
        finally:
            editor.send_signal(signal.SIGCONT)
        c.settle()
        c.move(820,690)

    c.step('Type 0.5, nudge up, then paint once')
    c.click(384,34)
    for key in ['0','.','5','Up']:
        c.key(key)
    c.click(722,395)
    c.move(820,690)
    c.capture('paint')
    c.step('Queue a wall click, 1.5, Up, Tab and Space before resuming the editor')
    c.click(1146,245)
    batch(564,377,['1','.','5','Up','Tab','Space'])
    c.capture('draft')
    assert json.loads(path.read_bytes()) == original
    c.step('Apply and check saved map, then Undo and Redo')
    c.click(430,436)
    c.move(820,690)
    c.capture('applied')
    applied = save('applied')
    expected = copy.deepcopy(original)
    rec = expected['maps'][0]['records']
    rec['allocations']['nodes'] += 1
    rec['floors'].append([41,dict(x=6,z=0,level_tenths=60)])
    floor_only = copy.deepcopy(expected)
    rec['dimensions']['wall_height_mm'] = 4000
    assert applied == expected, applied['maps'][0]['records']
    c.key('Ctrl+Z')
    assert save('undo') == floor_only
    c.key('Ctrl+Y')
    assert save('redo') == applied
