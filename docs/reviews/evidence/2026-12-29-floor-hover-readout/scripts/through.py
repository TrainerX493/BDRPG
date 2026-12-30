import json,hashlib
def run(check):
    check.key('Ctrl+F')
    check.move(586,382)
    check.capture('ordinary')
    check.click(667,398)
    check.key('Ctrl+S')
    path=check.project/'project.json'
    check.until(lambda:len(json.loads(path.read_text())['maps'][0]['records']['floors'])==13,10,'saved new cell')
    data=json.loads(path.read_text())
    assert data['maps'][0]['records']['floors'][-1]==[36,dict(x=2,z=0,level_tenths=-13)]
    check.record('painted',sha256=hashlib.sha256(path.read_bytes()).hexdigest())
    check.capture('painted')
