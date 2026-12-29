from gate import *
import json
def native(name,case,steps='steps.py'):
    check(.07)
    exe=root/'desktop/target/release/bdrpg-editor'
    assert digest(exe)=='6e95b00d86dd8a6fd23a7dee591e1e9b618313ed27d7ef5796949c86af4f28db'
    assert digest(D/'project/project.json')=='79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819'
    opts=next(r['result'] for r in json.loads((D/'baseline-capture-receipt.json').read_text())['rows'] if r['case']==case)
    cmd=['python3','tools/native-check.py',str(exe),str(D/'project'),str(D/name)]
    if steps:
        cmd+=['--steps',str(D/steps),'--size',opts['size'],'--scale',str(opts['scale']),'--','--view','0.5,0,28']
        record(name+' driver '+digest(D/steps))
    try:
        run(name,cmd)
    finally:
        p=D/name
        if p.exists():
            files=[f for f in sorted(p.rglob('*')) if f.is_file()]
            m=D/(name+'.sha256')
            m.write_text(''.join(digest(f)+'  '+str(f.relative_to(p))+'\n' for f in files))
            record(name+' manifest '+digest(m)+' '+str(len(files))+' files '+(p/'result.json').read_text())
    assert json.loads((p/'result.json').read_text())['status']=='passed'
