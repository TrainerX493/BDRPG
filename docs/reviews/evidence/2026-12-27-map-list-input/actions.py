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
    plus=(193,61)
    initial=read(c)
    c.step("palette owns the header click")
    c.key('P')
    record(c,'palette')
    c.click(*plus)
    record(c,'refusal')
    c.key('Escape')
    assert save(c,'refusal-saved')==initial
    c.step('compare, stop, delete prompt and cancel')
    row(c)
    c.click(143,163)
    record(c,'compare')
    row(c)
    record(c,'stop-menu')
    c.click(136,163)
    record(c,'stopped')
    row(c)
    c.click(120,205)
    record(c,'prompt')
    c.click(*plus)
    record(c,'prompt-click')
    c.key('Escape')
    assert save(c,'cancelled')==initial
    c.step('open Archive, rename and add from the row')
    row(c)
    c.click(110,141)
    record(c,'opened')
    row(c)
    c.click(119,184)
    record(c,'rename')
    for k in 'CRYPT':
        c.key(k)
    c.key('Enter')
    assert save(c,'renamed')[1]['name'].lower()=='crypt'
    row(c)
    c.click(117,234)
    record(c,'added')
    for k in 'COURT':
        c.key(k)
    record(c,'draft')
    c.click(*plus)
    record(c,'header')
    c.key('Enter')
    saved=save(c,'names')
    assert [m['name'].lower() for m in saved]==['cardinal','crypt','court','new map']
    assert [m['records'] for m in saved[:2]]==[m['records'] for m in initial]
    assert all(not m['records']['floors'] for m in saved[2:])
