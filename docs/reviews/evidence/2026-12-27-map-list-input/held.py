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
    c.step('hold paint, right-click row and release over Delete')
    c.key("Ctrl+F")
    hold(c,(700,460),'left',True)
    c.move(735,460)
    record(c,'stroke')
    row(c)
    record(c,'right-click')
    c.move(119,205)
    record(c,'crossing')
    hold(c,(119,205),'left',False)
    record(c,'released')
    c.key('Escape')
    save(c,'after')
    c.step('redo and undo history')
    c.key('Ctrl+Z')
    save(c,'undo')
    c.key('Ctrl+Y')
    save(c,'redo')
    c.step('menu first then drag from map across menu')
    c.key('Ctrl+Z')
    save(c,'before-menu')
    row(c)
    record(c,'menu')
    hold(c,(691,430),'left',True)
    record(c,'held')
    c.move(119,205)
    record(c,'dragging')
    hold(c,(119,205),'left',False)
    record(c,'release')
    c.key('Escape')
    save(c,'after-menu')
