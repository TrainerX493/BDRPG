from pathlib import Path
import hashlib,json,zlib,sys
from PIL import Image
def sha(x):return hashlib.sha256(x).hexdigest()
def read(p):return json.loads(p.read_bytes())
def canonical(rows):
    def num(s):return ("number",s)
    return [json.loads(x,parse_float=num,parse_int=num) for x in rows]
def check_archived(p):
    std=(p/'standard.jsonl').read_bytes()
    ins=(p/'insertion.jsonl').read_bytes()
    a=std.splitlines()
    b=ins.splitlines()
    assert len(a)==len(b)==64 and a!=b and canonical(a)==canonical(b)
    assert canonical([b[1],b[0]]+b[2:])!=canonical(a)
    assert canonical([b[0].replace(b"1.65",b"1.650")]+b[1:])!=canonical(a)
    j=json.loads(b[0]);j["camera"]["eye_m"].reverse()
    assert canonical([json.dumps(j)]+b[1:])!=canonical(a)
    print('archived, numeric token/frame/array sensitivity:',sha(std),sha(ins))
    return std
def check_trace(f,total,xcheck=False):
    data=(f/'trace.jsonl').read_bytes()
    poses=list(map(json.loads,data.splitlines()))
    assert len(poses)==total==len(list(f.glob('*.png')))
    nodes=[]
    error=0
    for i,row in enumerate(poses):
        p=f/f'{i:04}'
        meta=read(p.with_suffix('.json'))
        assert meta["png_crc32"]==zlib.crc32(p.with_suffix('.png').read_bytes())
        assert meta["preview_3d"]["sample"]==row and i==row['frame']
        assert meta["dirty"] is False and meta["commit"]=="25d7969a9f6edc0cfc75e5de2aaf2cff41c80c6d"
        if xcheck:
            x,y,z=row["camera"]["eye_m"]
            assert abs(x-1)<1e-13
            target=1.65+min(.3,max(0.,.075*(1.25-z)))
            error=max(error,abs(y-target))
            assert error<1e-12
        if i%9==0:nodes.append(row['actor']['node'])
    print(f.name,total,sha(data),nodes,'max supported-eye error:',error if xcheck else "n/a")
    return data
def check_assets(folder):
    proof=folder/'proof-hashes.json'
    hashes=read(proof)['contents_sha256']
    assert set(hashes)=={str(p.relative_to(folder)) for p in folder.rglob('*') if p.is_file() and p!=proof}
    for name,digest in hashes.items():assert sha((folder/name).read_bytes())==digest,name
    print('asset files',len(hashes),'manifest',sha(proof.read_bytes()))
if __name__=='__main__':
    tapes,assets,run,live=map(Path,sys.argv[1:5])
    check_assets(assets)
    assert check_archived(tapes)==check_trace(run/'legacy',64)
    for n,count in [('bridge',190),('abbey',82),('lane',100),('perch',10)]:
        check_trace(run/n,count,n=='lane')
    source=(live/'lanegrade/project.json').read_bytes()
    assert source==(assets/'replay-fixture/legacy-lane/project.json').read_bytes()
    dst=live/'fresh/project.json'
    m=read(dst)['maps'][0]
    r=m['records']
    assert m['cardinal_version']==3 and r['start']==1 and not r['transitions']
    assert [(i,c['z'],c['level_tenths']) for i,c in r['floors']]==[(1,0,0),(2,-1,6),(3,-2,12),(4,1,0),(5,2,0)]
    assert r['spatial']['smooth_uphill']==[1,2]
    print('v2',sha(source),'v3',sha(dst.read_bytes()))
    archive=read(assets/'replay-fixture'/'copy-tour-trace.json')
    assert check_trace(live/'copy',55,True)==('\n'.join(archive['line_strings'])+'\n').encode()
    eq=0
    for phase,ref in {
        'play':'live/smooth-start.png','middle':'live/smooth-step-to-middle-still.png',
        'left':'live/smooth-turn-at-middle-still.png','top':'live/smooth-step-to-top-still.png',
        'return':'live/smooth-reverse-to-middle-still.png','bottom':'live/smooth-reverse-to-start-still.png',
        'stepped':'grade-profiles/before/grade-profiles-at-1-5x.png',
        'incline':'grade-profiles/after/grade-profiles-at-1-5x.png',
    }.items():
        def dock(p):return Image.open(p).convert("RGB").crop((1034,110,1354,290)).tobytes()
        same=dock(live/f'grade-{phase}.png')==dock(assets/ref)
        print('dock',phase,same)
        eq+=int(same)
    print('dock equal:',eq)
    checks=0
    shared=assets/'shared-edge'
    for scale,views in read(shared/'samples.json').items():
        name='standard' if scale=='regular' else 'diagnostic'
        for frame,item in views.items():
            angle={'0000':'centered-normal-eye','0003':'left-oblique','0021':'right-oblique'}[frame]
            for state in ['before','after']:
                screen=Image.open(shared/state/f'{name}-{angle}.png').convert('RGB')
                for sample in item['mapped_samples']:
                    x,y=sample['projected_device_pixel']
                    assert list(screen.getpixel((x,y)))==sample[state+'_rgb']
                    thumb=Image.open(shared/sample[state+'_nearest_8x_png']).convert('RGB')
                    assert screen.crop(sample['crop']).resize(thumb.size,Image.Resampling.NEAREST).tobytes()==thumb.tobytes()
                    checks+=1
    print('verified filtered readbacks and crops',checks)
