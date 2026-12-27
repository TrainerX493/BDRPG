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
    c.step("open the second row menu")
    row(c)
    record(c, "menu")
    c.key("Escape")
    c.click(195,76)
    record(c, "plus")
    c.key("Escape")
    c.key("P")
    record(c, "palette")
    c.click(195,76)
    record(c, "palette-click")
