import numpy as np
from PIL import Image
import time
def run(check):
    def observe(name):
        check.capture(name)
        im=np.array(Image.open(check.out/(name+'.png')).convert('RGB'))
        return im[115:320,14:150].copy(),im[75:353,930:1265].copy()
    check.click(1202,38)
    check.move(1055,228)
    before,g=observe('before')
    check.seat.wheel(-64)
    check.seat.move((55,202))
    check.record('adjacent-seat-frames',steps=-64,at=[55,202])
    check.settle()
    mixed,m=observe('mixed')
    check.move(1055,228)
    check.seat.wheel(-60)
    check.record('seat-wheel',steps=-60,at=[1055,228])
    time.sleep(.08)
    check.seat.move((55,202))
    check.record('seat-move',at=[55,202])
    check.settle()
    tail,t=observe('tail')
    check.wheel(55,202,100)
    after,a=observe('foreign')
    for n,x,y in [('mixed',before,mixed),('tail',mixed,tail),('foreign',tail,after),('wheel',m,t),('pure',t,a)]:
        check.record('pixel-difference',test=n,changed=int((x!=y).any(axis=2).sum()))
    check.key('Ctrl+S')
    time.sleep(.3)
