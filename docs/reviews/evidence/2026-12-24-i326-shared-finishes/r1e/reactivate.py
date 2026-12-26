import json
def run(c):
    c.step("remove the wall-hidden floor and confirm saved Ramp returns")
    path = c.project / "project.json"
    c.key("Ctrl+E")
    c.click(655,404)
    c.key("Ctrl+S")
    rec=json.loads(path.read_text())["maps"][0]["records"]
    assert [p[0] for p in rec["floors"]]==[1,2],rec
    assert rec["finishes"]==[[1,2,"ramp"]] and not rec["boundaries"]
    c.click(113,63)
    c.click(581,404)
    c.move(200,210)
    c.capture("reactivated")
    c.key("Ctrl+Z")
    c.capture("restored")
    c.key("Ctrl+Shift+Z")
    c.capture("redone")
