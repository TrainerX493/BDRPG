from pathlib import Path
from PIL import Image
import json,hashlib,math
import numpy as np
from itertools import groupby

def run(c):
    d=Path(__file__).resolve().parent
    base=d.parent/'review-i395-e52c3371-full'
    w,h=c.size
    scale=c.options.scale
    row=next(r for r in json.loads((d/'baseline-capture-receipt.json').read_text())['rows']
             if r['result']['size']==c.options.size and r['result']['scale']==scale)
    case=row['case']
    old=base/row['source_run']
    for key in ['gpu','renderer','size','scale','project_sha256','editor_args']:
        assert c.result[key]==row['result'][key],key
    x,y,r,b=row['captures']['front']['box']
    park=(w//2,h-3)
    target=c.project/'project.json'
    initial=target.read_bytes()
    def saved(name):
        data=target.read_bytes()
        (c.out/(name+'.json')).write_bytes(data)
        c.record('saved',name=name,sha256=hashlib.sha256(data).hexdigest())
        return data
    def snap(name):
        c.move(*park)
        c.capture(name)
        return np.array(Image.open(c.out/(name+'.png')).convert('RGB'))
    def crop(im):
        return im[y:b,x:r]
    def diff(a,b):
        return int(np.any(a!=b,axis=-1).sum())
    def buttons(im,left=x,small=False):
        result=[]
        top=round(52*scale)
        for line in range(2 if small else 1):
            yy=top+round(21*line*scale)
            for _,it in groupby(range(left,r),lambda i: tuple(im[yy+4,i])==(27,27,27)):
                g=list(it)
                if len(g)>13*scale and tuple(im[yy+4,g[0]])!=(27,27,27):
                    result.append((g[0],yy,g[-1]+1,yy+round(18*scale)))
            if len(result)==4: break
        c.record('buttons',rects=result)
        assert len(result)==4,result
        return result
    def center(rect):
        a,t,z,l=rect
        return ((a+z)//2,(t+l)//2)
    def click(im,idx,name,**kwargs):
        c.click(*center(buttons(im,**kwargs)[idx]))
        return snap(name)
    def key(im,idx,name,press):
        a,t,z,l=buttons(im)[idx]
        for i in range(48):
            c.key('Tab')
            pixels=np.array(Image.frombytes('RGB',c.size,c.pixels()))
            val=int((pixels[t-2:t+3,a:z].min(axis=2)>225).sum())
            if val>0.55*(z-a):
                c.capture(name+'-focus')
                c.record('focus',target=idx,tabs=i+1,rect=[a,t,z,l],bright=val)
                c.key(press)
                return snap(name)
        raise AssertionError('Tab target '+name)
    def cardinal(im,name):
        ref=np.array(Image.open(old/(name+'.png')).convert('RGB'))
        count=diff(crop(im),crop(ref))
        c.record('cardinal',view=name,box=[x,y,r,b],different=count,
                 crop_sha256=hashlib.sha256(crop(im).tobytes()).hexdigest())
        assert count==0,(name,count)
    def landmark(im,channel):
        canvas=crop(im)
        mask=np.all(canvas==[236,185,91],axis=2)
        pos=np.argwhere(mask)
        assert len(pos)>20
        # Isolate the eastern door and measure its near face in screen coordinates.
        pos=pos[pos[:,1]>mask.shape[1]//2]
        assert len(pos)>20
        a,t=pos.min(axis=0)
        z,l=pos.max(axis=0)
        box=[int(t+x),int(a+y),int(l+x),int(z+y)]
        c.record('door',name=channel,box=box,count=len(pos))
        return np.array(box)
    def wheel(im,anchor,name,steps=-32):
        c.move(*anchor)
        c.wheel(*anchor,steps)
        now=snap(name)
        assert diff(crop(im),crop(now))>0,name
        return now

    import time

    import time
    c.step('stop from paused Preview')
    c.key('Space')
    play=snap('playing')
    c.key('Space')
    pause=snap('paused')
    assert diff(crop(play),crop(np.array(Image.open(d/'lifecycle-a/playing.png').convert('RGB'))))==0
    c.click(1041,61)
    stop=snap('stopped')
    c.click(1202,38)
    fresh=snap('reopen')
    assert diff(crop(fresh),crop(np.array(Image.open(d/'after-a/front.png').convert('RGB'))))==0
    left=click(fresh,3,'reentered')
    assert diff(crop(left),crop(np.array(Image.open(d/'after-a/iso.png').convert('RGB'))))==0
    c.step('held gesture cancelled outside and fresh input')
    c.move(1100,216)
    c.seat.button('middle',True)
    c.record('middle-down',at=[1100,216])
    time.sleep(.15)
    c.seat.move((860,220))
    c.record('held-move',at=[860,220])
    time.sleep(.15)
    c.capture('held')
    c.seat.button('middle',False)
    c.record('middle-release',at=[860,220])
    c.settle()
    released=snap('released')
    new=wheel(released,(1146,302),'fresh-wheel')
    left=click(new,2,'fresh-fit')
    assert diff(crop(left),crop(np.array(Image.open(d/'after-a/iso.png').convert('RGB'))))==0
    c.step('narrow and short')
    c.drag(x-round(8*scale),b-42,round((r-x)-154*scale),0)
    narrow=snap('narrow')
    c.drag(w-round(78*scale),b,0,round(150*scale+22*scale-b))
    short=snap('short')
    col=next(i for i in range(w-1,x-1,-1) if tuple(short[round(28*scale),i])==(36,39,46))
    header=short[round(28*scale),:col+1]
    ip=col
    while tuple(header[ip])==(36,39,46): ip-=1
    left=ip+1
    c.record('narrow',left=left,right=col)
    reset=click(short,1,'short-front',left=left,small=True)
    final=click(reset,3,'short-iso',left=left,small=True)
    c.key('Ctrl+S')
    saved('final')
