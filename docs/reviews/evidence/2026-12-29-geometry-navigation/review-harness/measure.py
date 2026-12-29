from resume import *
from PIL import Image
import numpy as np
def image(name,frame):
    return np.asarray(Image.open(D/name/(frame+'.png')).convert('RGB'))
def crop(im,box):
    x,y,r,b=box
    return im[y:b,x:r]
def actions(name):return [json.loads(l) for l in (D/name/'actions.jsonl').read_text().splitlines()]
def measure(frame,box,v,at):
    x,y,r,b=box
    a=crop(frame,box)
    if v!='top':
        j,i=np.where((a==[236,185,91]).all(2))
        mask=i>int((r-x)*.65)
        i,j=i[mask],j[mask]
        return np.array([x+i.min(),y+j.min(),x+i.max()+1,y+j.max()+1])
    mask=(a==[103,123,145]).all(2)
    i,j=at[0]-x,at[1]-y
    row=np.where(mask[j])[0]
    col=np.where(mask[:,i+3])[0]
    def ends(points,index):
        left=right=points[np.argmin(abs(points-index))]
        while left-1 in points:left-=1
        while right+1 in points:right+=1
        return left,right+1
    l,r=ends(row,i)
    t,b=ends(col,j)
    return np.array([x+l,y+t,x+r,y+b])
def evaluate(case):
    d='after-'+case
    src=actions(d)
    for v in ['front','side','top']:
        box=next(a['box'] for a in src if a['event']=='box' and a['view']==v)
        at=next(a['at'] for a in src if a['event']=='anchor' and a['view']==v)
        base=image(d,v)
        arr=crop(base,box)
        def changes(name,root=d):
            return int((arr!=crop(image(root,name),box)).any(2).sum())
        record(f'{d} {v} {box} anchor {at} before pixel differences {changes(v,"before-"+case)} fitted differences {changes(v+"-fit")}')
        if v=='top':record(f'{d} Space pixel differences {changes("space")}')
        if v=='front':record(f'{d} reopen {changes("reopen")} cycle {changes("cycled")} blur {changes("blur")} release changes {np.count_nonzero(crop(image(d,"released"),box)!=crop(image(d,"cross"),box))}')
        points=[]
        for suffix in ['','-z1','-z2','-pan','-other']:
            pos=at if suffix not in ['-pan','-other'] else [at[0]-27,at[1]+19]
            p=measure(image(d,v+suffix),box,v,pos)
            points.append(p)
        zooms=[]
        for a,b in zip(points[:2],points[1:3]):
            factor=(b[2]-b[0])/(a[2]-a[0])
            resid=b-np.tile(at,2)-(a-np.tile(at,2))*factor
            zooms.append([round(factor,3),np.round(resid,2).tolist()])
        record(f'{d} {v} landmark {np.array(points).tolist()} zoom and residual px {zooms} pan {list((points[3]-points[2]).tolist())}')
    for name in ['front','narrow','short']:
        a=image(d,name)
        q=(a==[28,33,43]).all(2)
        y,x=np.where(q[:a.shape[0]//2+6,a.shape[1]//2:])
        record(f'{d} {name} viewport void bounds x{int(x.min())+a.shape[1]//2} to {int(x.max())+a.shape[1]//2} y{int(y.min())} to {int(y.max())}')
if __name__=='__main__':
    for case in sys.argv[1:]:evaluate(case)
