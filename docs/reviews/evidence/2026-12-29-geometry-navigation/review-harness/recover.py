from PIL import Image
import numpy as np, time
def run(check):
    zoom=check.options.scale
    geo,cycle,fit,at,box,park=(((1202,38),(1006,61),(1040,61),(1116,232),(928,73,1272,359),(640,717)) if zoom==1 else ((1163,56),(872,90),(920,90),(1023,247),(752,111,1268,358),(640,717)))
    def shot(name):
        check.step(name)
        check.move(*park)
        check.capture(name)
        return np.array(Image.open(check.out/(name+'.png')).crop(box))
    def do_zoom(point):
        check.move(*point)
        check.wheel(*point,-60)
    def keyboard(key,tag):
        check.move(*park)
        for n in range(42):
            check.key('Tab')
            name=tag+'-tab%02d'%n
            check.capture(name)
            fx,fy=fit
            if np.asarray(Image.open(check.out/(name+'.png')).convert('RGB'))[fy-8:fy+8,fx-8:fx+8].max()>200:
                check.record('fit-focus',index=n,at=fit)
                break
        check.key(key)
        return shot(tag+'-restored')
    def open_map(row):
        check.move(34,row)
        for n in range(2):
            for down in [True,False]:
                check.seat.button('left',down)
                check.record('button',at=[34,row],button='left',down=down)
                time.sleep(.065)
        check.settle()
    check.click(*geo)
    if zoom==1:
        front=shot('front')
        check.click(*cycle)
        side=shot('side')
        do_zoom((1231,259))
        shot('side-manual')
        check.click(1042,61)
        check.record('fit',view='side',equal=bool(np.array_equal(shot('side-fit'),side)))
    else:
        check.click(*cycle)
    check.click(*cycle)
    top=shot('top')
    do_zoom(at)
    shot('top-manual')
    if zoom==1:
        check.click(*fit)
        check.record('fit',view='top',equal=bool(np.array_equal(shot('top-fit'),top)))
        do_zoom(at)
    check.record('fit',key='Space',equal=bool(np.array_equal(keyboard('Space','space'),top)))
    if zoom==1:
        do_zoom(at)
        check.record('fit',key='Enter',equal=bool(np.array_equal(keyboard('Enter','enter'),top)))
        check.click(*cycle)
        do_zoom((1182,236))
        shot('manual')
        for name,row in [('loft',121),('empty',143),('deck',164),('hall',99)]:
            open_map(row)
            view=shot(name)
        check.record('return',equal=bool(np.array_equal(view,front)))
    check.key('Ctrl+S')
    time.sleep(.3)
