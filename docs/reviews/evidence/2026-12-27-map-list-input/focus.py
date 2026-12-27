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
    c.step('keyboard activation while painting')
    hold(c,(700,460),'left',True)
    c.move(735,460)
    row(c)
    record(c,'menu')
    for n in range(1,7):
        c.key('Tab')
        record(c,f'tab{n}')
    c.key('Enter')
    record(c,'enter')
    hold(c,(119,205),'left',False)
    record(c,'released')
