"""From reviewed checkout. Args: pinned subtree."""
from PIL import Image, ImageChops
from pathlib import Path
from hashlib import sha1, sha256
import json,sys,re,base64,subprocess,math
P=Path(sys.argv[1]).resolve()
read=lambda f:json.loads(f.read_bytes())
sha=lambda f:sha256(f.read_bytes()).hexdigest()
ref='5372b9afedc7f11c190abb1acf8d904ebbd4c36f:pr-112'
index=read(P/'proof-hashes.json')['files_sha256']
ls=subprocess.check_output(['git','ls-tree','-r',ref]).decode().splitlines()
assert len(ls)==len(index)+1==227
for line in ls:
    meta,name=line.split('\t')
    data=(P/name).read_bytes()
    assert meta.split()[2]==sha1(b'blob %d\0'%len(data)+data).hexdigest(),name
    if name!='proof-hashes.json': assert sha256(data).hexdigest()==index[name],name
embedded=re.findall('data:image/png;base64,([a-zA-Z0-9+/=]+)',(P/'report.html').read_text())
embedded=[sha256(base64.b64decode(s)).hexdigest() for s in embedded]
for pair in read(P/'manifest.json')['pairs']:
    for side in ['before','after','diff']:
        h=sha(P/pair[side])
        if side!='diff': assert h==pair[side+'SHA256']
        assert h in embedded
print(len(ls),'objects;',len(embedded),'embedded images; all 6 original pairs + diff views match')
replay=read(P/'replay.json')
n=0
def rect(meta):
    x,y,w,h=[v*meta['scale'] for v in meta['preview_3d']['viewport_points']]
    return math.floor(x),math.floor(y),math.ceil(x+w),math.ceil(y+h)
def compare(meta,a,b):
    box=ImageChops.difference(a,b).getbbox()
    if box is not None:
        x,y,r,t=rect(meta)
        assert x<=box[0] and y<=box[1] and r>=box[2] and t>=box[3], (x,y,r,t,box)
    return box
for name,case in replay['observed'].items():
    args=case['reproducible_command']
    tr=read(P/case['trace'])
    trace=('\n'.join(tr['raw_json_lines'])+'\n').encode()
    assert sha256(trace).hexdigest()==tr['raw_utf8_lf_sha256']
    rows=list(map(json.loads,tr['raw_json_lines']))
    assert len(rows)==tr['rows']
    for k in ['fixture','tape']:assert sha(P/case[k])==case[k+'_sha256']
    assert case['fixture']==args[1]+'/project.json' and args[-2]==case['tape']
    for side in ['before','after']:
        r=case[side];pic=P/r['png'];mt=read(P/r['sidecar'])
        assert sha(pic)==r['sha256']
        assert mt['commit']==replay[side]['head'] and mt['dirty'] is False
        assert mt['theme']==args[args.index('--theme')+1] and mt['project']==args[1]
        assert abs(mt['scale']-float(args[args.index('--scale')+1]))<1e-5
        assert mt['preview_3d']['sample']==rows[case['frame']]
        img=Image.open(pic).convert('RGB')
        if side=='before': mt0,img0=mt,img
        else:
            for k in mt0.keys()-{'commit','png_blake3','png_crc32'}: assert mt[k]==mt0[k]
            box=compare(mt,img0,img)
    n+=len(rows)
    print(name,len(rows),'frames; selected diff px',box,'view',rect(mt))
    if name.startswith(('walk-','door-')): print([(r['actor']['node'],r['verdict'],r['collision']) for r in rows[::9]])
print('paired trace rows',n,'packet only')
