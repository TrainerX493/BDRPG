from native import *
from PIL import Image
import numpy as np
def image(directory,name):
    return np.array(Image.open(directory/(name+".png")).convert("RGB"))
def calibration(case,role):
    folder=d/("cal1-"+role+"-"+case)
    pic=image(folder,"calibration-floor")
    exact=(pic==[24,26,31]).all(axis=2)|(pic==[38,41,48]).all(axis=2)
    xs=np.where(exact.sum(axis=0)>exact.sum(axis=0).max()*.72)[0]
    ys=np.where(exact.sum(axis=1)>exact.sum(axis=1).max()*.72)[0]
    pixel=(pic==[74,70,62]).all(axis=2)
    print(case,role,"canvas",xs.min(),ys.min(),xs.max()+1,ys.max()+1)
    for y in range(0,pic.shape[0],10):
        samples=np.where(pixel[y:y+10].any(axis=0))[0]
        if len(samples):print(y,samples[0],samples[-1],len(samples))
def rings(folder):
    for name in ("calibration-center-held","calibration-edge-held","calibration-p-center"):
        pic=image(folder,name)
        mask=(pic==[38,50,56]).all(axis=2)
        yy,xx=np.where(mask)
        if not len(yy):
            print(name,"no ring");continue
        print(name,"ring pixels",xx.min(),xx.max(),yy.min(),yy.max(),len(yy))
def rowdiff(folder):
    names=["floor","erase","wall","fill","select","door","clear"]
    rows=[image(folder,"calibration-row-"+name) for name in names]
    for idx,name in enumerate(names):
        allother=[r for i,r in enumerate(rows) if i!=idx]
        same=np.stack([(r==allother[0]).all(axis=2) for r in allother]).all(axis=0)
        diff=(rows[idx]!=allother[0]).any(axis=2)&same
        yy,xx=np.where(diff)
        print(name,len(yy),xx.min(),xx.max(),yy.min(),yy.max())
        # Uniform 5x5 interior patches provided all non-selected states agree.
        uniform=diff.copy()
        for pic in [rows[idx],allother[0]]:
            for dy in range(-2,3):
                for dx in range(-2,3):
                    uniform &= (np.roll(pic,(dy,dx),(0,1))==pic).all(axis=2)
        y,x=np.where(uniform)
        if len(y):
            print("samples",[(int(x[k]),int(y[k])) for k in range(0,len(y),max(1,len(y)//5))][:6])
if __name__=="__main__":
    if sys.argv[1]=="cal1":calibration(*sys.argv[2:])
    else:
        folder=d/("cal2-"+sys.argv[3]+"-"+sys.argv[2])
        rings(folder)
        rowdiff(folder)
