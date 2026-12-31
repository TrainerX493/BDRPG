"""Audit actual native receipts, and optionally one matched unselected footprint crop.

No OCR. This verifies only byte/receipt/specific geometry evidence. Human
inspection of recorded Inspector/mode screenshots is a separate acceptance.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path
from PIL import Image

def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def read_arm(path):
    r = json.loads((path/'result.json').read_text())
    assert r['status'] == 'passed', (path,r)
    events = [json.loads(row) for row in (path/'actions.jsonl').read_text().splitlines()]
    digest = r['project_sha256']
    assert sha(path/'project/project.json') == digest
    observed = {e['name']:e for e in events if e['event']=='capture'}
    model = {e['capture']:e for e in events if e['event']=='model-at-capture'}
    for name,e in observed.items():
        assert sha(path/(name+'.png')) == e['sha256']
        if name != '0-start':
            assert model[name]['sha256'] == digest
            assert model[name]['ms'] >= e['ms']
    for e in events:
        if e['event']=='plan-packet':
            n=e['packet']; packet=path/f'input-{n:02d}.json'
            assert sha(packet)==e['sha256'] and (path/f'ack-{n:02d}').is_file()
    packets=[e for e in events if e['event']=='plan-packet']
    assert packets and [e['packet'] for e in packets]==list(range(len(packets)))
    final=[e for e in events if e['event']=='final-model']
    assert len(final)==1 and final[0]['sha256']==digest
    expected=[]
    for p in packets:
        data=json.loads((path/f"input-{p['packet']:02d}.json").read_text())
        expected.extend(cmd for cmd in data['actions'] if cmd!=['done'])
    actual=[[e['action'],*e['args']] for e in events if e['event']=='plan-ack']
    assert actual==expected
    print(json.dumps({'arm':str(path),'editor':r['editor_sha256'],'project':digest,
                      'steps':r['steps_sha256'],'size':r['size'],'scale':r['scale'],
                      'gpu':r.get('gpu'),'captures':len(observed),'native_action_packets':len(packets),
                      'app_saved_project_unchanged':True}))
    return r,events

def calibration_at(events,name):
    found=None
    for e in events:
        if e['event']=='physical-calibration': found=e
        elif e['event']=='plan-ack' and e['action'] in ('invalidate','wheel'): found=None
        elif e['event']=='capture' and e['name']==name:
            assert found is not None, 'no current calibration at '+name
            return found
    raise AssertionError('missing capture '+name)

def region_compare(before,after,rb,ra,eb,ea,shot,surface_id):
    # Only the explicitly isolated rectangles (#10, #11, #12) in map1.
    surfaces={10:(-26,-17,-13,-6),11:(15,-15,25,-5),12:(18,10,26,20)}
    sub=surfaces[surface_id]; bcal=calibration_at(eb,shot); acal=calibration_at(ea,shot)
    # Do not rescale unrelated images / silently shift a pair.
    for key in ('origin_px','cell_px','frame_px'):
        assert bcal[key]==acal[key], ('unmatched physical calibration',key)
    ox,oz=acal['origin_px']; zoom=acal['cell_px']
    x0,y0,x1,y1=(ox+sub[0]*zoom/6,oz+sub[1]*zoom/6,ox+sub[2]*zoom/6,oz+sub[3]*zoom/6)
    l,t,r,b=acal['frame_px']; pad=math.ceil(2*ra['scale'])+2
    assert l+pad<x0<x1<r-pad and t+pad<y0<y1<b-pad, 'not the intended fully visible isolated scope'
    x0i,y0i,x1i,y1i=(math.floor(x0),math.floor(y0),math.ceil(x1),math.ceil(y1))
    im1=Image.open(before/(shot+'.png')).convert('RGB')
    im2=Image.open(after/(shot+'.png')).convert('RGB')
    assert im1.size==im2.size==tuple(map(int,rb['size'].split('x')))
    p1,p2=im1.load(),im2.load()
    inside=[]; outside=[]; purple=[]; changed=[]
    for y in range(y0i-2*pad,y1i+2*pad):
        for x in range(x0i-2*pad,x1i+2*pad):
            old,new=p1[x,y],p2[x,y]
            d=sum(abs(a-b) for a,b in zip(old,new))
            if d: changed.append((x,y))
            if x0i+pad<x<x1i-pad and y0i+pad<y<y1i-pad:
                inside.append(d)
                purple.append(d>0 and new[2]-old[2] > new[1]-old[1] and new[0]-old[0] > new[1]-old[1])
            elif x<x0i-pad or x>x1i+pad or y<y0i-pad or y>y1i+pad:
                outside.append(d)
    assert inside and outside
    receipt={'surface':surface_id,'projected_bounds_px':[x0,y0,x1,y1],
             'changed_pixels':len(changed),
             'changed_in_inner':sum(d>0 for d in inside),'inner_pixels':len(inside),
             'purple_delta_in_inner':sum(purple),'outside_guard_changed':sum(d>0 for d in outside),
             'outside_guard_pixels':len(outside),
             'changed_bounds_px': ([min(p[0] for p in changed),min(p[1] for p in changed),
                                    max(p[0] for p in changed),max(p[1] for p in changed)] if changed else None)}
    print(json.dumps(receipt))
    return receipt

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('before',type=Path); p.add_argument('after',type=Path)
    p.add_argument('--shot'); p.add_argument('--surface',type=int,choices=[10,11,12])
    p.add_argument('--expected',choices=['visible','hidden'])
    a=p.parse_args()
    rb,eb=read_arm(a.before); ra,ea=read_arm(a.after)
    for field in ('project_sha256','size','scale','renderer','gpu','editor_args','steps_sha256'):
        assert rb.get(field)==ra.get(field), ('unmatched arm',field)
    assert rb['editor_sha256']!=ra['editor_sha256'], 'same binary'
    if a.shot:
        assert a.surface and a.expected
        got=region_compare(a.before,a.after,rb,ra,eb,ea,a.shot,a.surface)
        assert got['outside_guard_changed']==0, 'unmatched outside pixel guard; inspect raw pair'
        if a.expected=='visible':
            assert got['purple_delta_in_inner']>=0.8*got['inner_pixels'], 'missing expected purple interior'
            assert got['changed_pixels']>0
        else:
            assert got['changed_pixels']==0, 'remote footprint not hidden or unrelated UI delta'
