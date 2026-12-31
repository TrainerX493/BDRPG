from supplement import *

stage=sys.argv[1]
assert stage in ('extra','stock')
d=E/stage
assert not d.exists()
prior=L/'after-1280x720-1.5-complete'
old=read(prior/'result.json')
project=P/'fixture' if stage=='extra' else A/'abbey'
args=cap+['python3',str(H),str(B),str(project),str(d)]
if stage=='extra':
    args+=['--steps',str(P/'steps.py'),'--size','1280x720','--scale','1.5','--limit','180','--',*old['editor_args']]
else:
    assert read(E/'extra.json')['exit']==0 and (E/'visual.json').exists()
    assert sha(project/'project.json')==abbey==read(E/'provenance.json')['fixture']

def events(): return [json.loads(line) for line in (d/'actions.jsonl').read_text().splitlines()]
def wait_for(predicate):
    for _ in range(600):
        if proc.poll() is not None: raise RuntimeError(proc.returncode)
        if predicate(): return
        time.sleep(.05)
    raise TimeoutError('no controller acknowledgement')
def packet(n,actions):
    path=d/f'input-{n:02d}.json'
    save(path,dict(step=' '.join(a[1] for a in actions if a[0]=='shot') or 'finish',actions=actions))
    wait_for(lambda:(d/f'ack-{n:02d}').exists())
    assert sha(d/'project/project.json')==fixture
    print(n,'ACK',flush=True)
def pic(name):
    im=Image.open(d/(name+'.png')).convert('RGB')
    assert im.size==(1280,720)
    return np.asarray(im)
def calibrate():
    wait_for(lambda:(d/'actions.jsonl').exists() and 'model-at-capture' in (d/'actions.jsonl').read_text())
    im=pic('calibration')
    y,x=np.where(np.all(im==[74,70,62],axis=2))
    center=[int(x.max())+1-19.5,int(y.max())+1-19.5]
    assert np.all(im[451:464,618:631]==[74,70,62])
    y,x=np.where(np.all(im==[24,26,31],axis=2))
    frame=[int(x.min()),int(y.min()),int(x.max())+1,int(y.max())+1]
    original=read(prior/'input-00.json')['actions']
    cal=original[0][1]
    assert frame==cal['frame_px'] and cal['cell_px']==39
    ox,oy=cal['origin_px']
    assert center==[ox+2.5*39,oy+.5*39]
    target=[ox+1.5*39,oy-2.5*39]
    move=['move',586,341]
    setup=[['calibrate',cal],['key','Ctrl+M'],['shot','select'],
           ['world-drag',-.3,-.3,1.2,1.2,'left'],['shot','area'],
           ['key','Ctrl+C'],['shot','copied'],['key','Ctrl+W'],['shot','wall-brush'],
           ['world',-3.25,-1.9,'right'],['shot','pencil-right'],
           ['key','Ctrl+V'],move,['shot','ghost'],['world',1.5,-2.5,'right'],['shot','rotated']]
    assert original[:len(setup)]==setup and original[len(setup)]==['key','Escape']
    assert all(abs(a-b)<=.5 for a,b in zip(move[1:],target))
    save(E/'calibration.json',dict(center=center,frame=frame,target=target,packet=move,cal=cal,sha=sha(d/'calibration.png'),source=sha(prior/'input-00.json')))
    return setup,move
def extras():
    setup,move=calibrate()
    packet(0,setup)
    def fresh(name): return [['key','Ctrl+V'],move,['shot',name]]
    packet(1,[['key','Ctrl+V'],['shot','toggle']]+fresh('brush-start')+[['key','Ctrl+W'],['shot','brush']]+fresh('mode-start')+[['click',440,51],['shot','pointer']]+fresh('hold-start'))
    packet(2,[['world-down',1.5,-2.5,'right'],['shot','pending'],['shot','deadline'],['shot','held']])
    trace=events()
    down=next(e for e in trace if e['event']=='plan-ack' and e['action']=='world-down')
    elapsed={e['name']:e['ms']-down['ms'] for e in trace if e['event']=='capture' and e['ms']>down['ms']}
    print(elapsed,flush=True)
    assert 500<=elapsed['pending']<1200<=elapsed['deadline']<elapsed['held']
    packet(3,[['mouse-up'],['shot','released']]+fresh('hold-fresh')+[['key','Ctrl+V'],['shot','end']])
    packet(4,[['click',81,16],['shot','history'],['done']])
def audit():
    result=read(d/'result.json')
    assert result['status']=='passed' and result['reason'] is None and result['editor_sha256']==binary
    trace=events()
    shots=[e for e in trace if e['event']=='capture']
    assert all(sha(d/(e['name']+'.png'))==e['sha256'] for e in shots)
    rec=dict(result=result,shots=shots,trace=trace)
    if stage=='extra':
        assert result==dict(old,status='passed',reason=None,step='history')
        assert sha(d/'project/project.json')==fixture
        assert all(e['sha256']==fixture for e in trace if e['event'] in ('model-at-capture','final-model'))
        assert [e['capture'] for e in trace if e['event']=='model-at-capture']==[e['name'] for e in shots[1:]]
        assert all(e['ms']-trace[i-1]['ms']>=500 for i,e in enumerate(trace) if e['event']=='capture' and i)
        packets=[read(d/f'input-{i:02d}.json') for i in range(5)]
        assert all(e['sha256']==sha(d/f"input-{e['packet']:02d}.json") for e in trace if e['event']=='plan-packet')
        assert [[e['action'],*e['args']] for e in trace if e['event']=='plan-ack']==[a for p in packets for a in p['actions'] if a!=['done']]
        down=next(e for e in trace if e.get('action')=='world-down')
        up=next(e for e in trace if e['event']=='mouse-up')
        between=[e for e in trace if down['ms']<e['ms']<up['ms']]
        assert all(e['event'] in ('capture','model-at-capture','plan-ack','plan-packet') and e.get('action','shot')=='shot' for e in between)
        rec.update(down=down,up=up,elapsed={e['name']:e['ms']-down['ms'] for e in between if e['event']=='capture'},release_ms=up['ms']-down['ms'],packets=packets)
    else:
        assert result['step']=='5-preview' and result['project_sha256']==sha(project/'project.json')==abbey
        before=read(project/'project.json')
        after=read(d/'project/project.json')
        floors=lambda obj:[f for m in obj['maps'] for f in m['records']['floors']]
        orig,final=floors(before),floors(after)
        added=[f for f in final if f not in orig]
        assert len(final)==len(orig)+1 and len(added)==1 and all(f in final for f in orig)
        samples=[e for e in trace if e['event']=='samples']
        assert [e['key'] for e in samples]==['Up','Right'] and all(e['taken']>0 and e['blank']==0 for e in samples)
        assert not any(e['event']=='skipped' for e in trace)
        rec.update(floors=[len(orig),len(final)],added=added,samples=samples)
        print(added,samples)
    save(E/(stage+'-audit.json'),rec)
    print(result,flush=True)

rec=guard(stage)
rec.update(command=shlex.join(args),script=sha(Path(__file__)),project=sha(project/'project.json'),started=now())
save(E/(stage+'.start'),rec)
log=E/(stage+'.log')
with log.open('xb') as f:
    proc=sp.Popen(args,stdout=f,stderr=sp.STDOUT)
    try:
        if stage=='extra': extras()
    finally:
        if sys.exc_info()[0] and proc.poll() is None: proc.terminate()
        rc=proc.wait()
        rec.update(exit=rc,finished=now(),log=sha(log),files=files(d))
        save(E/(stage+'.json'),rec)
        print(rc,log.read_text(),flush=True)
assert rc==0
audit()
guard(stage+'-end')
