from pathlib import Path
from PIL import Image,ImageChops
import sys,json,hashlib
d=Path(__file__).parent
for i in sys.argv[1:]:
    p=d/('p'+i)
    w,h=Image.open(p/'0-start.png').size
    scale=1 if i in ('1','2') else 1.5
    for obj in ['wall','door','tile']:
        im1,im2=[Image.open(p/(obj+'-'+k+'.png')) for k in ('pause','show')]
        mid={1:1100,2:1186,3:1010,4:1095}[int(i)]
        y0=int(96*scale)
        y1={1:285,2:285,3:291,4:326}[int(i)]
        box=(mid-100,y0,mid+100,y1)
        a,b=im1.crop(box),im2.crop(box)
        print(i,obj,box,ImageChops.difference(a,b).getbbox(),hashlib.sha256(a.tobytes()).hexdigest())
        assert a.tobytes()==b.tobytes()
    for side in ['p','b']:
        f=d/(side+i)
        log=[json.loads(k) for k in (f/'actions.jsonl').read_text().splitlines()]
        print(side+i,len(log),len([k for k in log if k['event']=='ack']))
