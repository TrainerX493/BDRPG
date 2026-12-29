import json,hashlib,sys,collections
from pathlib import Path
from PIL import Image,ImageChops
o=Path(__file__).resolve().parent.parent
cfg=json.loads((o/"native/settings.json").read_text())
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def audit(folder):
    result=json.loads((folder/'result.json').read_text())
    role=folder.name.split('-')[1]
    assert result["editor_sha256"]==cfg['binary_sha256'][role]
    assert result["project_sha256"]=="0de3e5cc2847f2bb346bb0b7896baabb231d69961d3a653cff8d18d455fc65e4"
    assert result["status"]=="passed"
    steps=[f for f in (o/'native').glob('*.py') if sha(f)==result["steps_sha256"]]
    assert len(steps)==1
    a=[json.loads(l) for l in (folder/'actions.jsonl').read_text().splitlines()]
    by=collections.defaultdict(list)
    for e in a:
        by[e['event']].append(e)
        if e['event']=='capture':assert sha(folder/(e['name']+'.png'))==e['sha256']
        if e['event']=='whole-model':assert e['equal'] and sha(folder/('model-'+e['name']+'.json'))==e['sha256']
        if e['event']=='real-pointer-frame':assert sha(folder/e['file'])==e['sha256']
    frames=by['real-pointer-frame']
    if frames:
        receipt=[json.loads(l) for l in (folder/'pointer-frames.jsonl').read_text().splitlines()]
        assert len(receipt)==len(frames)
        for item,f in zip(receipt,frames):
            assert all(f[k]==v for k,v in item.items()) and f['end_ms']>=f['start_ms']
    print(folder.name,len(by['capture']),'captures',len(frames),'pointer frames',len(by['whole-model']),'models')
    if not steps[0].name.startswith('accept'):return
    if role=='trial':
        assert len(by['menu-pixel-witness'])==14
        assert len(by['native-inspector-observed'])==8
        for item in by['menu-pixel-witness']:
            name=item["name"]
            ix= ['floor','erase','wall','fill','select','door','clear'].index(name.split('-')[1])
            hot=Image.open(folder/(name+'-hot.png')).convert('RGB')
            chosen=Image.open(folder/(name+'-chosen.png')).convert('RGB')
            ui=by['case'][0]['ui']
            key=['Floor','Erase','Wall','Fill','Select','Door','Clear'][ix]
            assert chosen.getpixel(tuple(ui['brush_sample_px'][key]))==(0,92,128)
            assert sum(x==(182,122,56) for x in hot.get_flattened_data())>1000
        assert len(by['private-sway-ipc'])>=4
    timings=by['right-dispatch-duration']
    for e in timings:
        assert e['lower_ms']>= (e['expected_at_least_ms'] or 0)
        assert e['upper_ms']< (e['expected_below_ms'] or 10000)
    print('  paste ms',[(round(e['lower_ms'],2),round(e['upper_ms'],2)) for e in timings if e['expected_below_ms'] in (150,1200) or e['expected_at_least_ms']==1200])
    print('  pre-deadline',round(by['pre-deadline-paste-visible-interval'][0]['remaining_ms'],2),'ms left')
    assert all(e['changed']==e['expected'] for e in by['paste-pixel-witness'])
    m={e['name']:e['sha256'] for e in by['whole-model']}
    assert m['sentinel']==m['after-paste']==m['after-menu']==m['redo-sentinel']
    assert m['undo-sentinel']==m['final']
    assert m['initial']!=m['final']
    if role=='trial':assert m['redo-pending']==m['final'] and m['short-picks']==m['sentinel']
    for e in by['whole-model']:
        if e['name']!='initial':assert e['allocations']['nodes']==200
    return m
for k in sys.argv[1:]:
    f=o/k
    audit(f)
