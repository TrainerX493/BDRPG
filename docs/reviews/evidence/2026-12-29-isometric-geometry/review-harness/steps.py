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
    c.step('calibrate and enter')
    start=snap('start')
    c.click(w-round(77*scale),round(38*scale))
    front=snap('front')
    if case!='b': cardinal(front,'front')
    iso=click(front,3,'iso')
    assert diff(crop(front),crop(iso))>0
    c.record('fit',bounds=[x,y,r,b],pixels=int((crop(iso)!=[28,33,43]).any(axis=2).sum()))
    yy,xx=np.where((crop(iso)!=[28,33,43]).any(axis=2))
    extent=[int(xx.min()),int(yy.min()),int(xx.max()),int(yy.max())]
    expected={'a':[21,34,322,251],'b':[107,15,408,231],'c':[21,46,322,263],'d':[93,16,422,254]}[case]
    c.record('actual-extent',extent=extent,expected=expected)
    assert max(abs(i-j) for i,j in zip(extent,expected))<=2, (extent, expected)
    box=landmark(iso,'iso')
    anchor=tuple(int(v) for v in ((box[:2]+box[2:])//2))
    c.step('off-center wheel, pan and repeat')
    zoom=wheel(iso,anchor,'zoom')
    expanded=landmark(zoom,'zoom')
    c.record('anchor',at=anchor,delta=(expanded-box).tolist())
    assert np.max(abs((expanded[:2]+expanded[2:])-(box[:2]+box[2:]))) <= 5, (expanded,box)
    assert np.all(expanded[2:]-expanded[:2] > box[2:]-box[:2])
    c.drag((x+r)//2,(y+b)//2,-25,-16,'middle')
    pan=snap('pan')
    panned=landmark(pan,'pan')
    c.record('pan',delta=(panned-expanded).tolist())
    assert np.max(abs(panned-expanded-[-25,-16,-25,-16]))<=2, (expanded,panned)
    second=tuple(int(v) for v in (panned[:2]+[3,3]))
    z2=wheel(pan,second,'zoom2')
    zoomed=landmark(z2,'zoom2')
    c.record('second',at=second,delta=(zoomed-panned).tolist())
    assert np.max(abs(zoomed[:2]-panned[:2])) <= 3, (zoomed,panned)
    assert np.all(zoomed[2:]-zoomed[:2] > panned[2:]-panned[:2]), (zoomed,panned)
    repeated=click(z2,3,'repeat')
    assert diff(crop(repeated),crop(z2))==0
    c.step('keyboard Fit and cycle from manual Iso')
    fit=key(repeated,2,'fit','Space' if scale==1 else 'Enter')
    assert diff(crop(fit),crop(iso))==0
    manual=wheel(fit,anchor,'manual')
    again=click(manual,1,'cycled')
    cardinal(again,'front')
    side=click(again,1,'side')
    cardinal(side,'side')
    top=click(side,1,'top')
    cardinal(top,'top')
    back=click(top,1,'back')
    cardinal(back,'front')
    c.step('keyboard Iso from manual Front')
    moved=wheel(back,(x+60,y+80),'front-manual')
    entered=key(moved,3,'keyboard','Enter' if scale==1 else 'Space')
    assert diff(crop(entered),crop(iso))==0
    c.drag((x+r)//2,(y+b)//2,26,18,'left')
    left=snap('primary')
    assert diff(crop(left),crop(iso))==0
    c.key('Ctrl+S')
    assert saved('navigation')==initial
    if case=='a':
        c.step('same map dirty edit and map changes')
        c.key('Ctrl+M')
        c.drag(648,312,28,0)
        c.key('Ctrl+C')
        selection=snap('selected')
        c.move(712,452)
        c.key('Ctrl+V')
        c.move(1100,216)
        c.capture('pasting')
        c.wheel(1100,216,-60)
        denied=snap('denied')
        assert diff(crop(denied),crop(iso))==0
        c.key('Escape')
        c.move(712,452)
        c.key('Ctrl+V')
        c.capture('clipboard')
        c.key('Escape')
        c.key('Ctrl+F')
        edit0=wheel(left,anchor,'pre-edit')
        c.click(663,438)
        edit=snap('edit')
        assert diff(crop(edit),crop(edit0))>0
        c.key('Ctrl+Z')
        undo=snap('undo')
        assert diff(crop(undo),crop(edit0))==0
        c.key('Ctrl+Y')
        redo=snap('redo')
        assert diff(crop(redo),crop(edit))==0
        c.key('Ctrl+Z')
        assert diff(crop(snap('undo2')),crop(edit0))==0
        for idx,name in enumerate(['loft','empty','deck','hall'],1):
            c.click(34,[121,143,164,99][idx-1])
            c.key('Enter')
            last=snap(name)
        assert diff(crop(last),crop(iso))==0
        preview=click(last,0,'preview')
        c.key('Space')
        play=snap('playing')
        c.key('Space')
        stop=snap('stopped')
        c.click(w-round(77*scale),round(38*scale))
        fresh=snap('reopen')
        cardinal(fresh,'front')
        left=click(fresh,3,'reentered')
        assert diff(crop(left),crop(iso))==0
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
