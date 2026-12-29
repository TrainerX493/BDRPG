from gate import *
import json
from PIL import Image,ImageChops
from collections import Counter
def rgb(path):
    return Image.open(path).convert('RGB')
def actions(out):
    return [json.loads(line) for line in (out/'actions.jsonl').read_text().splitlines()]
def result(name):
    out=D/name
    meta=json.loads((out/'result.json').read_text())
    assert meta['status']=='passed' and meta['reason'] is None
    trace=actions(out)
    for item in trace:
        if item['event']=='capture':
            p=out/(item['name']+'.png')
            assert item['sha256']==digest(p)
            assert rgb(p).size==tuple(int(s) for s in meta['size'].split('x'))
        if item['event']=='saved-project':
            assert item['sha256']==digest(out/(item['name']+'.json'))
    return {'result':meta,'trace':trace}
def compare(a,b,box=None):
    left,right=rgb(a),rgb(b)
    assert left.size==right.size
    if box:
        left,right=left.crop(box),right.crop(box)
    diff=ImageChops.difference(left,right)
    n=sum(1 for pixel in diff.getdata() if any(pixel))
    return dict(box=box,dimensions=left.size,n=n,bounds=diff.getbbox(),sha256=[digest(a),digest(b)],rgb_sha256=[hashlib.sha256(im.tobytes()).hexdigest() for im in (left,right)])
def colors(im,box):
    return Counter(im.crop(box).getdata()).most_common(12)
def collect():
    manifests={}
    for name in ['before-'+k for k in 'abcd']+['after-'+k for k in 'abcd']+['after-c-view','smoke']:
        manifests[name]=result(name)
    tmp=D/'manifest.tmp'
    tmp.write_text(json.dumps(manifests,indent=2))
    tmp.replace(D/'manifest.json')
if __name__=='__main__': collect()
