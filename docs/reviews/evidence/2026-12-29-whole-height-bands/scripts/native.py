from release import *
sc=o/'native-scaffold'
runs=o/'native'
fixture=sc/'fixture'
cases=[(size,scale) for size in ['1280x720','1366x768'] for scale in ['1','1.5']]
def run(role,kind,size='1280x720',scale='1',suffix='',individual=None):
    key=size+'-s'+scale
    name=kind+'-'+role+'-'+key+suffix
    source=trial if role=='trial' else base
    bin=binary(source)
    output=runs/name
    settings=json.loads((sc/'settings.json').read_text())
    assert settings['binary_sha256'][role]==sha(bin)
    assert not s.check_output(['git','status','--porcelain'],cwd=source)
    assert sha(fixture/'project.json')=='7c99eb4f9f19331051567d5ae7ae3373aee9d92d22349aa31b1eb4a2c3608775'
    input_dir=fixture if kind!='reopen' else runs/('normal-'+role+'-'+key)/'project'
    args=['tools/native-check.py',str(bin),str(input_dir),str(output),'--size',size,'--scale',scale]
    if kind!='standard':
        steps={'normal':'native','color':'allcolors','compare':'compare','reopen':'reopen'}.get(kind,kind)
        script=sc/(steps+'_steps.py')
        args+=['--steps',str(script),'--limit','300','--','--map','1','--elevation', '6.3' if kind in ('color','reopen') else '0','--view','2.5,1,24','--grid','on','--generated-walls','off','--color-elevations','on' if kind=='color' else 'off']
        if kind in ['compare','layers','layercal']:
            offset,mode=individual or ('0','follow')
            args+=['--compare','2','--compare-offset','0,0,'+offset,'--compare-band',mode,'--compare-opacity','100','--compare-outline','off']
        g.log(o,name+' script '+sha(script)+' helper '+sha(sc/'native_steps.py')+' settings '+sha(sc/'settings.json'))
    g.slot(o)
    code=g.execute(o,name,args,source,g.env(),guard=True,expect=(0,1,2,3))
    data=json.loads((output/'result.json').read_text())
    g.log(o,name+' '+json.dumps(data))
    print(name,data['status'],data['reason'],data.get('gpu'),flush=True)
    assert data['editor_sha256']==sha(bin) and data['project_sha256']==sha(input_dir/'project.json') if kind!='standard' else data['editor_sha256']==sha(bin)
    assert code==0 and data['status']=='passed' and data['reason'] is None
    for line in (output/'actions.jsonl').read_text().splitlines():
        event=json.loads(line)
        if event['event']=='capture':
            assert event['sha256']==sha(output/(event['name']+'.png'))
        if event['event']=='whole-model':
            assert event['sha256']==sha(output/('model-'+event['name']+'.json'))
def suite(kind):
    for size,scale in cases:
        for role in ['base','trial']:
            if not (runs/f'{kind}-{role}-{size}-s{scale}').exists():
                run(role,kind,size,scale)
def compare():
    for off,mode,tag in [('0.1','follow','plus'),('-0.1','follow','minus'),('0.1','0','fixed')]:
        for role in ['base','trial']:
            run(role,'compare',suffix='-'+tag,individual=(off,mode))
if __name__=='__main__':
    if sys.argv[1]=='suite':suite(sys.argv[2])
    elif sys.argv[1]=='compare':compare()
    elif sys.argv[1]=='last':
        verify_hashes('pre-standard')
        run('trial','standard')
        verify_hashes('end')
    else:run(*sys.argv[1:])
