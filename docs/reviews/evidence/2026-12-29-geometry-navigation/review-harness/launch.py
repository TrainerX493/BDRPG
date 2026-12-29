from base import *
import json
sizes={'a':('1280x720','1'),'b':('1280x720','1.5'),'c':('1366x768','1'),'d':('1366x768','1.5')}
for name in sys.argv[1:]:
    side,case=name.split('-') if name!='smoke' else ('after','a')
    size,scale=sizes[case]
    check(.18 if name!='smoke' else .05)
    app=binary if side=='before' else root/'desktop/target/release/bdrpg-editor'
    assert digest(app)==('e628e3d20d9140bca33810051a3291ad634f4f5e57b30fd267d752b5a349c7d8' if side=='before' else (D/'binary.log').read_text().split()[0])
    assert digest(D/'project/project.json')=='79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819'
    cmd=guard+['tools/native-check.py',str(app),str(D/'project'),str(D/name)]
    if name!='smoke':cmd+=['--size',size,'--scale',scale,'--steps',str(D/'native.py'),'--limit','600','--','--view','0.5,0,28']
    run(name,cmd)
    data=json.loads((D/name/'result.json').read_text())
    record(f'{name} {data}')
    assert data['status']=='passed' and data['reason'] is None
    assert data['editor_sha256']==digest(app) and data['project_sha256']==digest(D/'project/project.json')
    for row in (D/name/'actions.jsonl').read_text().splitlines():
        a=json.loads(row)
        if a['event']=='capture':assert digest(D/name/(a['name']+'.png'))==a['sha256']
    check(.01)
