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
    c.step('held stroke, Compare and release in rapid succession')
    baseline=read(c)
    hold(c,(700,460),'left',True)
    c.move(735,460)
    row(c)
    for n in range(12):
        c.key("Tab")
    record(c,'compare-focus')
    c.record('rapid',events=['Enter down','left release','Enter up'])
    c.press('Enter')
    c.seat.button('left',False)
    c.release()
    c.settle()
    record(c,'compare-release')
    assert save(c,'saved')==baseline
    c.step('deliberate paint')
    c.click(715,550)
    fresh=save(c,'fresh')
    assert len(fresh[0]['records']['floors'])==len(baseline[0]['records']['floors'])+1
