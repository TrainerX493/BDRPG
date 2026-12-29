from resume import *
sizes={'a':('1280x720','1'),'b':('1280x720','1.5'),'c':('1366x768','1'),'d':('1366x768','1.5')}
def capture(name):
    case=name.split('-')[-1]
    before=name.startswith('before-')
    smoke=name=='smoke'
    size,scale=sizes.get(case,sizes['a'])
    check(.3)
    editor=binary if before else app
    project=D/('list-project' if name=='wheel' else 'project')
    assert digest(editor)==('e628e3d20d9140bca33810051a3291ad634f4f5e57b30fd267d752b5a349c7d8' if before else 'f79c07accb65761fa99ed13e15319fc9714c113a6c7115e344e12d915083dce6')
    assert digest(project/'project.json') in (D/'resume-progress.txt').read_text()
    out=D/name
    assert not out.exists()
    cmd=guard+['tools/native-check.py',str(editor),str(project),str(out)]
    if not smoke:
        script=D/('wheel.py' if name=='wheel' else 'native.py' if before else 'focus.py' if name.startswith('after-') else name.split('-')[0]+'.py')
        cmd+=['--size',size,'--scale',scale,'--steps',str(script),'--limit','600','--','--view','0.5,0,28']
    try:
        run(name,cmd)
    finally:
        data=json.loads((out/'result.json').read_text())
        record(f'{name} {data}')
        assert data['editor_sha256']==digest(editor) and data['project_sha256']==digest(project/'project.json')
        assert data['size']==size and data['scale']==float(scale)
        if not smoke:assert data['steps_sha256']==digest(script)
        for row in (out/'actions.jsonl').read_text().splitlines():
            a=json.loads(row)
            if a['event']=='capture':assert digest(out/(a['name']+'.png'))==a['sha256']
            if a['event']=='saved-project':assert digest(out/(a['name']+'.json'))==a['sha256']
        for p in sorted(out.rglob('*')):
            if p.is_file() and p.suffix in ['.png','.json','.jsonl']:
                record(f'{p.relative_to(D)} {digest(p)}')
        assert data['status']=='passed' and data['reason'] is None
    check(.01)
if __name__=='__main__':
    for name in sys.argv[1:]:capture(name)
