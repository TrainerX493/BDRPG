"""Run where native.py wrote its frames. Args: evidence packet."""
from pathlib import Path
from hashlib import sha256
from PIL import Image,ImageChops
import math,sys,json
P=Path(sys.argv[1])
read=lambda f:json.loads(f.read_bytes())
def load(d,i):
    f=Path(d)/f'{i:04d}'
    m=read(f.with_suffix('.json'))
    assert m['preview_3d']['sample']==json.loads((f.parent/'trace.jsonl').read_text().splitlines()[i])
    return Image.open(f.with_suffix('.png')).convert('RGB'),m
def geom(m):
    x,y,w,h=[round(a*m['scale']) for a in m['preview_3d']['viewport_points']]
    cam=m['preview_3d']['sample']['camera']
    return x,y,w,h,w/2/math.tan(math.radians(40)),cam['eye_m'],cam['yaw_rad']
def dips(img,x,a,b):
    red=[img.getpixel((x,y))[0] for y in range(img.height)]
    return [y for y in range(int(a)-1,int(b)+2) if red[y-1]>red[y]<=red[y+1]]
def measure(img,m,col,start,unit):
    x,y,w,h,f,eye,yaw=geom(m)
    d=(eye[2]-.1)/(math.cos(yaw)-math.sin(yaw)*(col+.5-x-w/2)/f)
    low=y+h/2+f*(eye[1]-start)/d
    pitch=unit*f/d
    ds=dips(img,col,low-10*pitch,low)
    return round(pitch,4),ds
r=read(P/'replay.json')
for k,v in r['observed'].items():
    m=read(P/v['after']['sidecar'])
    if k not in ['mid-393-1x-dark','mid-768-close-dark','whole-normal-light','whole-large-dark',
                 'whole-range-normal-light','whole-range-large-dark','flank-normal-light','flank-large-dark',
                 'stepped-250','stepped-300','smooth-250','smooth-300']:continue
    d=Path(m['project'].replace('/','-')+'-'+('s' if m['scale']==1 else 'l')+'-'+m['theme'])
    assert read(d/'0000.json')==m
    assert (d/'0000.png').read_bytes()==(P/v['after']['png']).read_bytes()
    print('matched',k)
for mode in ['stepped','smooth']:
    for mm in [250,300]:
        img,m=load(f'fixtures-{mode}-{mm}-l-dark',0)
        x,y,w,h,f,eye,_=geom(m)
        depth=eye[2]-.1
        unit=mm/10000
        pitch,ds=measure(img,m,x+41,0,unit)
        assert len(ds)==11 and depth==2.525
        row0=y+h/2+f*eye[1]/depth
        err=max(abs(d+.5-(row0-k*unit*f/depth)) for k,d in enumerate(reversed(ds)))
        assert err<=.51
        contact=[]
        for idx in range(3):
            col=int(x+w/2+f*((idx+.5)*.75-eye[0])/depth)
            row=next(t for t in range(y,y+h) if img.getpixel((col,t))!=img.getpixel((x+41,t)))
            contact.append(row)
            assert abs(row-row0+idx*5*unit*f/depth)<1
        print(mode,mm,'pitch',pitch,'rows',ds,'first floor',contact,'max error',round(err,3))
for tag,anchor,old in [('s',900,'ordinary-393-dark'),('l',1000,'large-768-dark')]:
    img=Image.open(P/'historical-d064a18'/(old+'.png')).convert('RGB')
    m=read(P/'historical-d064a18'/(old+'-sidecar.json'))
    print('historic',tag,measure(img,m,anchor,0,.025))
    for i in range(10):
        a,m=load('mid-'+tag+'-dark',i);b,u=load('mid-'+tag+'-light',i)
        x,y,w,h,f,eye,yaw=geom(m)
        box=(x,y,x+w,y+h)
        assert not ImageChops.difference(a.crop(box),b.crop(box)).getbbox()
        if i<4: print('candidate',tag,'frame',i,measure(a,m,anchor,0,.025))
    print('10 matched light/dark previews',tag)
    for fldr,start in [('whole',.25),('whole-range',1.25)]:
        a,m=load(fldr+'-mid-'+tag+('-light' if tag=='s' else '-dark'),0)
        pitch,ds=measure(a,m,anchor,start,.025)
        print(fldr,tag,pitch,ds)
        assert len(ds)==(0 if tag=='s' else 11)
for folder,unit,start in [('odd',.0253,.506),('thin',.026,1.30)]:
    for tag in ['m','l']:
        for i in range(4):
            a,m=load(folder+'-'+tag+'-light',i)
            x,y,w,h,f,eye,yaw=geom(m)
            print('left',folder,tag,i,measure(a,m,x+w-27,start,unit))
# R1 flank anchor and reflected point. Identify expected whole and minor lines by world height,
# not by fitting the frame's colors. Distinguish integer marks from broad interference.
a,m=load('flank-mid-l-dark',0)
b=Image.open(P/'historical-d064a18/flank-large-dark.png').convert('RGB')
for hand in [-1,1]:
    col=1360+(48 if hand>0 else -49)
    print('flank',col,'row 526 vertical',48.5/11,'normal',48.5**2/11/math.hypot(48.5,208.5))
    for src,img in [('historic',b),('current',a)]:
        print(src,'red', [img.getpixel((col+hand*u,526))[0] for u in range(-6,7)])
