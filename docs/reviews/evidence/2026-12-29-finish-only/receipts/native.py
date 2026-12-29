from review import *
import runpy, tempfile, signal
S=O/'native-scaffold'
F=S/'fixture'
sizes=[('1280x720','1'),('1280x720','1.5'),('1366x768','1'),('1366x768','1.5')]
def editor(w):return w/'desktop/target/release/bdrpg-editor'
def run_native(label,w,index,steps=None,folder=F,number='1',level='0.3'):
    size,scale=sizes[index]
    dest=O/label
    args=['python3','-B',w/'tools/native-check.py',editor(w),folder,dest,'--size',size,'--scale',scale]
    if steps:args+=['--steps',steps,'--','--map',number,'--elevation',level,'--view','0.5,0.5,56']
    try:run(label,args,w)
    finally:
        if (dest/'result.json').exists():
            res=json.loads((dest/'result.json').read_text())
            record(f'{label} result {res}')
            if res['status']=='passed':
                assert res['editor_sha256']==sha(editor(w)) and res['project_sha256']==sha(folder/'project.json')
                assert res['size']==size and res['scale']==float(scale)
    assert res['status']=='passed'
def cal():
    refs('refs-cal')
    for i in range(4):
        for who,w in [('base',B),('trial',T)]:
            run_native(f'cal-{who}-{i}',w,i,S/'calibrate.py')
    run_native('cal-unsupported',T,3,S/'calibrate.py',number='2')
def scenario(name,who,i,mode='main',folder=F,level='0.3'):
    w=T if who=='trial' else B
    config=json.loads((O/'coordinates.json').read_text())[who+str(i)]
    directory=O/'steps'/name
    directory.mkdir(parents=True)
    for f in ['model_assert.py','native_steps.py']:
        shutil.copyfile(O/'steps'/f,directory/f)
    config.update(scenario=mode,candidate=w==T,initial_project_sha256=sha(folder/'project.json'))
    path=directory/'native_steps.json'
    path.write_text(json.dumps(config,indent=2))
    record(f'{name} {sha(path)} {config}')
    run_native(name,w,i,directory/'native_steps.py',folder,'2' if mode=='unsupported' else '1',level)
def matrix():
    refs('refs-matrix')
    for i in range(4):
        scenario(f'base-{i}','base',i)
        scenario(f'trial-{i}','trial',i)
    scenario('wrong','base',3,'base_wrong_height')
    scenario('unsupported','trial',3,'unsupported')
    folder=O/'saved-ramp'
    folder.mkdir()
    shutil.copyfile(O/'trial-3/ramp-project.json',folder/'project.json')
    scenario('reopen','trial',3,'reopen_ramp',folder,'4.4')
def standard():
    refs('refs-standard')
    check('head-last',H,head)
    check('trial-last',T,trial)
    check('base-last',B,base)
    run_native('standard',T,0)
def tour(label,w,source,mode,compare=None):
    d=O/('tour-'+label)
    d.mkdir()
    project=d/'project'
    project.mkdir()
    shutil.copyfile(source,project/'project.json')
    record(f'tour {label} from {source} sha={sha(source)}')
    cmd=['python3','-B',O/'private.py',w/'tools/native-check.py',editor(w),project,S/'route.json',d]
    run('tour-'+label,cmd,w)
    take=d/'take'
    args=['python3','-B',S/'route_assert.py',take,'--record-tour-tool',w/'tools/record-tour.py','--mode',mode]
    if compare:args+=['--compare-step',O/('tour-'+compare)/'take']
    data=run('route-'+label,args,w)
    (d/'route-assertion.json').write_text(data[data.index('{'):data.rindex('}')+1])
    meta=json.loads((take/'0000.json').read_text())
    assert meta['commit']==(trial if w==T else base) and meta['dirty']==False
    assert meta['size']==[1366,768] and meta['scale']==1 and meta['seed']==334
    print(label,meta['renderer'],meta['camera'],meta['overlays'])
    oracle=next((O/'independent/target/debug/build/editor-model').glob('*/out/oracle-*'))
    if oracle.suffix=='.d':oracle=oracle.with_suffix('')
    os.environ['REVIEW_SAVED']=str(project)
    run('links-'+label,G+[oracle,'inspect_saved','--nocapture'])
    del os.environ['REVIEW_SAVED']
def tours():
    refs('refs-tours')
    for label,who,source,mode,compare in [('base-step',B,'base-3/initial','step',None),('base-ramp',B,'base-3/ramp','ramp','base-step'),
        ('trial-step',T,'trial-3/initial','step',None),('trial-ramp',T,'trial-3/ramp','ramp','trial-step'),
        ('restored',T,'reopen/reopen-redo-step','step',None),('reopened',T,'reopen/initial','ramp','trial-step')]:
        tour(label,who,O/(source+'-project.json'),mode,compare)
if __name__=='__main__':
    for t in sys.argv[1:]:globals()[t]()
