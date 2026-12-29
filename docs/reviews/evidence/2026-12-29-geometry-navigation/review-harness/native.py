from pathlib import Path
import time, json, hashlib, subprocess
import numpy as np
from PIL import Image
def run(check):
    d=check.out
    side,case=d.name.split('-')
    candidate=side=='after'
    scale=check.options.scale
    w,h=check.size
    geo,cycle,divider,short,stop={
        'a':((1202,38),(1006,61),(919,322,190,0),(1201,359,0,-190),(1052,61)),
        'b':((1163,56),(872,90),(744,272,285,0),(1170,359,0,-135),(939,90)),
        'c':((1290,38),(1095,61),(1006,299,196,0),(1281,383,0,-209),(1144,61)),
        'd':((1250,56),(957,91),(824,319,290,0),(1210,384,0,-122),(1026,91))}[case]
    fit=(cycle[0]+round(54*scale),cycle[1])
    back=(cycle[0]-round(58*scale),cycle[1])
    park=(w//2,h-3)
    def frame(name):
        check.step(name)
        check.move(*park)
        check.capture(name)
        return np.array(Image.open(d/(name+'.png')).convert('RGB'))
    def snap(name):
        raw=(check.project/'project.json').read_bytes()
        (d/(name+'.json')).write_bytes(raw)
        check.record('saved-project',name=name,sha256=hashlib.sha256(raw).hexdigest())
        return raw
    def bounds(im):
        void=(im==[28,33,43]).all(axis=2)
        ys=np.where(void[60:h//2+4,w-25])[0]+60
        xs=np.where(void[ys[len(ys)//2],w//2:])[0]+w//2
        return int(xs.min()),int(ys.min()),int(xs.max()+1),int(ys.max()+1)
    def crop(im,box):
        x,y,r,b=box
        return im[y:b,x:r]
    def landmark(im,box):
        a=crop(im,box)
        y,x=np.where((a==[236,185,91]).all(axis=2))
        if len(x):
            return [int(x.min()+box[0]),int(y.min()+box[1]),int(x.max()+box[0]),int(y.max()+box[1])]
    original=snap('initial')
    frame('stopped')
    check.click(*geo)
    for i,v in enumerate(['front','side','top']):
        if i: check.click(*cycle)
        base=frame(v)
        box=bounds(base)
        x,y,r,b=box
        check.record('box',view=v,box=box,door=landmark(base,box))
        if not candidate:continue
        cx,cy=(x+r)//2,(y+b)//2
        k=.88*min((r-x)/(16.2 if i==1 else 18.2),(b-y)/(16.2 if i==2 else 7.))
        # From authored metres. Front and Side doorway centers, Top ramp checker.
        u,t=[(8,2.3),(7,2.3),(1,1)][i]
        a=(round(cx+u*k),round(cy+t*k))
        check.record('anchor',view=v,at=a,px_per_m=k)
        check.move(*a)
        check.wheel(*a,-32)
        z=frame(v+'-z1')
        check.record('measured',view=v,door=landmark(z,box))
        check.move(*a)
        check.wheel(*a,-32)
        zz=frame(v+'-z2')
        check.record('measured',view=v,door=landmark(zz,box))
        check.drag(cx,cy,-27,19,'middle',5)
        p=frame(v+'-pan')
        check.record('measured',view=v,door=landmark(p,box))
        check.move(cx-32,cy-18)
        check.wheel(cx-32,cy-18,25)
        frame(v+'-other')
        check.click(*fit)
        restored=frame(v+'-fit')
        check.record('restored',view=v,equal=bool(np.array_equal(crop(base,box),crop(restored,box))))
        if i==0:
            check.drag(cx,cy,x-cx-60,0,'middle',5)
            frame('cross')
            check.move(cx,cy)
            frame('released')
            check.click(*fit)
            check.move(cx,cy)
            check.seat.button('middle',True)
            check.record('middle-down',at=[cx,cy])
            time.sleep(.2)
            sock,=check.runtime.glob('sway-ipc.*.sock')
            for ws in ['review-empty','1']:
                subprocess.run(['swaymsg','-s',str(sock),'workspace',ws],check=True,stdout=subprocess.PIPE)
                check.record('private-workspace',name=ws)
                time.sleep(.35)
            check.move(cx+40,cy+30)
            check.seat.button('middle',False)
            check.record('middle-up')
            frame('blur')
        if i==2:
            check.move(*a)
            check.wheel(*a,-80)
            frame('manual')
            check.click(*fit)
            check.move(*a)
            check.wheel(*a,-80)
            check.key('Tab')
            check.capture('tab')
            check.key('Space')
            frame('space')
    if candidate:
        check.click(*cycle)
        frame('cycled')
        check.move(cx,cy)
        check.wheel(cx,cy,-70)
        frame('manual-front')
        check.click(*back)
        frame('back')
        check.click(*geo)
        frame('reopen')
        check.key('Ctrl+S')
        time.sleep(.3)
        assert snap('navigation')==original
        if case=='a':
            check.move(cx,cy)
            check.wheel(cx,cy,35)
            frame('edit-before')
            check.click(663,438)
            frame('edit')
            check.key('Ctrl+S')
            time.sleep(.3)
            snap('paint')
            check.key('Ctrl+Z')
            frame('undo')
            check.key('Ctrl+Y')
            frame('redo')
            check.key('Ctrl+Z')
            frame('undo2')
            check.key('Ctrl+S')
            time.sleep(.3)
            snap('undo-saved')
            for name,row in [('loft',121),('empty',143),('deck',164),('hall',99)]:
                check.click(34,row)
                check.key('Enter')
                frame(name)
            check.click(*back)
            check.key('Space')
            frame('play')
            check.key('Up')
            frame('step')
            check.key('Space')
            frame('pause')
            check.click(*stop)
            frame('stop')
            check.click(*geo)
            frame('after-play')
        check.move(divider[0],divider[1])
        check.capture('divider-hover')
        check.drag(*divider)
        frame('narrow')
        check.move(short[0],short[1])
        check.capture('short-hover')
        check.drag(*short)
        frame('short')
        check.key('Ctrl+S')
        time.sleep(.3)
        snap('final')
    else:
        check.click(*cycle)
        frame('cycled')
        check.drag(*divider)
        frame('narrow')
        check.drag(*short)
        frame('short')
        snap('final')
