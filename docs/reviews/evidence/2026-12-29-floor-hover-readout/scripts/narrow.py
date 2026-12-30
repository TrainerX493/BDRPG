import json,hashlib
def run(check):
    key,click,move,cap=check.key,check.click,check.move,check.capture
    key('Ctrl+F')
    check.drag(919,382,-300,0)
    move(437,390)
    cap('narrow')
    check.drag(619,382,300,0)
    move(586,382)
    cap('ordinary')
    check.step('click within previous hint position')
    click(667,398)
    key('Ctrl+S')
    path=check.project/'project.json'
    check.until(lambda:len(json.loads(path.read_text())['maps'][0]['records']['floors'])==13,10,'saved new cell')
    data=json.loads(path.read_text())
    assert data['maps'][0]['records']['floors'][-1]==[36,dict(x=2,z=0,level_tenths=-13)]
    check.record('painted',sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    cap('painted')
