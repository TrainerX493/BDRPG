import json
def run(c):
    c.step("saved Ramp on wall-hidden stack")
    path = c.project / "project.json"
    start = path.read_bytes()
    c.click(113,63)
    c.click(581,404)
    c.move(200,210)
    c.capture("west")
    c.click(1097,211)
    c.key("Ctrl+S")
    assert path.read_bytes()==start
    c.click(655,404)
    c.move(200,210)
    c.capture("east")
    c.click(1097,211)
    c.key("Ctrl+S")
    assert path.read_bytes()==start
