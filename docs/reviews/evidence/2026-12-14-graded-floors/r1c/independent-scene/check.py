"""Pass the clean tour directory, then a local pr-111 pinned evidence directory."""
import hashlib
import json
from pathlib import Path
import sys
import zlib
from PIL import Image,ImageChops

run, refs = map(Path, sys.argv[1:3])
raw = json.loads((refs/'replay-fixture/copy-tour-trace.json').read_bytes())
lines = raw['line_strings']
assert len(lines)==55 and hashlib.sha256(('\n'.join(lines)+'\n').encode()).hexdigest()==raw['original_jsonl_sha256']

def support(row, rotated):
    for which in ['actor', 'camera']:
        x,y,z = row[which]['center_m' if which=='actor' else 'eye_m']
        pos = x+1 if rotated else 1-z
        height = min(4.,max(0.,pos+0.25))*0.075
        if which=='camera':
            height+=1.65
        assert abs(y-height)<1e-10,(which,x,y,z,height)
        if which=='actor':
            assert abs(pos-{5:-4.,4:-2.,1:0.,2:2.,3:4.}[row[which]['node']])<1e-10

for line in lines:
    support(json.loads(line), False)
print('Verified copy-tour frame count, trace digest, logical centers and supported eye: 55')
for script, count in [('lane-tour',100),('perch-tour',10),('cross',100)]:
    folder=run/script
    trace=(folder/'trace.jsonl').read_bytes()
    rows=trace.splitlines()
    assert len(rows)==count
    for i, line in enumerate(rows):
        d=json.loads((folder/f'{i:04d}.json').read_bytes())
        assert d['scale']==1.5 and d['size']==[1366,768] and not d['dirty']
        assert d['commit']=='5679293a65d02e9c6f0bb827dcc42a39bdfb783e'
        assert d['png_crc32']==zlib.crc32((folder/f'{i:04d}.png').read_bytes())
        obj=json.loads(line)
        assert d['preview_3d']['sample']==obj and obj['frame']==i
        if script!='perch-tour':
            support(obj,script=='cross')
    print(script, count, 'valid PNG CRCs and sidecars; trace SHA256',hashlib.sha256(trace).hexdigest())
    print('settled node IDs:', [json.loads(row)['actor']['node'] for row in rows[::9]])
for i, name in [(0,'centered-normal-eye'),(3,'oblique-left-normal-eye'),(21,'oblique-right-normal-eye'),(42,'closer-normal-height-approach'),(87,'downhill-oblique-from-the-top'),(90,'downhill-from-the-top-tile-space'),(9,'outer-crest-from-a-separate-viewing-perch')]:
    ref=Image.open(refs/'wall-contact/after'/(name+'.png')).convert('RGB')
    candidate=Image.open(run/('perch-tour' if i==9 else 'lane-tour')/f'{i:04d}.png').convert('RGB')
    assert candidate.size==ref.size and ImageChops.difference(candidate,ref).getbbox() is None
    print(name,i,'RGB identical')
