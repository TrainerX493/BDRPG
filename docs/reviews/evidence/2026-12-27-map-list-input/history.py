import json
import time

def read(c):
    return json.loads((c.project/'project.json').read_text())['maps']

def record(c, name):
    c.capture(name)
    data = read(c)
    c.record("project", name=name, maps=[m['name'] for m in data],
             floors=[len(m['records']['floors']) for m in data])
    return data

def save(c, name):
    c.key('Ctrl+S')
    return record(c,name)

def row(c, y=126):
    c.click(85,y,'right')

def hold(c, pos, button, down):
    c.record("button", button=button, down=down, at=pos)
    c.seat.move(pos)
    time.sleep(.08)
    c.seat.button(button,down)
    c.settle()

def run(c):
    c.step("prepare redo history")
    c.click(790,570)
    added=save(c,'first')
    c.key('Ctrl+Z')
    baseline=save(c,'baseline')
    assert len(added[0]['records']['floors'])==len(baseline[0]['records']['floors'])+1
    c.step("open menu while dragging, focus Delete and press Enter")
    hold(c,(700,460),'left',True)
    c.move(735,460)
    row(c)
    record(c,'menu')
    for n in range(1,15):
        c.key('Tab')
        if n>=13:
            record(c,f'tab{n}')
    c.key('Enter')
    record(c,'prompt')
    hold(c,(430,391),'left',False)
    record(c,'released')
    c.key('Escape')
    assert save(c,'after')==baseline
    c.step("redo and fresh deliberate paint")
    c.key('Ctrl+Y')
    assert save(c,'redo')==added
    c.click(654,390)
    fresh=save(c,'fresh')
    assert len(fresh[0]['records']['floors'])==len(added[0]['records']['floors'])+1
    c.key('Ctrl+Z')
    restored=save(c,'undo')
    assert restored[0]['records']['allocations']['nodes']==added[0]['records']['allocations']['nodes']+1
    assert restored[0]['records']['allocations']==fresh[0]['records']['allocations']
    added[0]['records']['allocations']=fresh[0]['records']['allocations']
    assert restored==added
