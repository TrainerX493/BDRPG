from review import *
from PIL import Image
import numpy as np
def screen(folder,name):
 return np.asarray(Image.open(folder/(name+'.png')).convert('RGB'))
def bounds(mask):
 y,x=np.where(mask)
 return [int(x.min()),int(y.min()),int(x.max()+1),int(y.max()+1)] if x.size else []
def color(im,rgb,tol=0):return np.max(np.abs(im.astype('int16')-rgb),axis=2)<=tol
def crop(im,box):
 x,y,u,v=box
 return im[y:v,x:u]
def geometry(im):
 h,w=im.shape[:2]
 mask=color(im,[28,33,43])
 rows=np.where(mask[:h//2+4,w//2:].sum(axis=1)>80)[0]
 groups=np.split(rows,np.where(np.diff(rows)>4)[0]+1)
 candidates=[a for a in groups if len(a)>25 and a[0]>40]
 a=max(candidates,key=len)
 y=int(a[0])
 cols=np.where(mask[y:y+len(a),w//2:].sum(axis=0)>len(a)*.3)[0]+w//2
 return [int(cols[0]),y,int(cols[-1]+1),int(a[-1]+1)]
def coverage(im,box):
 pic=crop(im,box)
 z={}
 for k,rgb in [('surface',[193,161,255]),('door',[236,185,91]),('wall',[166,180,200]),('floor',[86,105,126])]:
  mask=color(pic,rgb,3)
  z[k]=dict(count=int(mask.sum()),bounds=bounds(mask))
 return z
def fit(pts,view,box):
 x,y,z=np.array(pts).T
 axes={'front':[x,-y],'side':[z,-y],'top':[x,z],'iso':[(x-z)/np.sqrt(2),(x+z-2*y)/np.sqrt(6)]}
 a=np.array(axes[view]).T
 lo=a.min(0)
 hi=a.max(0)
 center=(lo+hi)/2
 size=np.subtract(box[2:],box[:2])
 span=hi-lo
 ratio=min(.88*size/np.maximum(span,1e-12))
 expected=np.r_[size/2-span*ratio/2,size/2+span*ratio/2]
 return dict(center=center.tolist(),extent=span.tolist(),expected=expected.tolist())
def points(lo,hi):
 import itertools
 return list(itertools.product(*zip(lo,hi)))
def target(k):
 if k=='surface':return points([11,.175,-14/3],[15,.175,-2/3])
 if k=='second':return points([-19/3,-.325,1],[-8/3,-.325,4])
 if k=='floor':return points([0,0,0],[2,0,2])
 if k=='wall':return points([0,0,-.1],[2,3,.1])
 if k=='door':return points([1.9,0,0],[2.1,3,2])
 if k=='grade':return [[x,y,z] for x,foot in [(2,.375),(4,1.125)] for y in (foot,foot+3) for z in (1.9,2.1)]
def measure(folder,name,view,k,box):
 im=screen(folder,name)
 key='wall' if k=='grade' else 'surface' if k=='second' else k
 p=coverage(im,box)[key]
 check(p['count']>0,name)
 geometry=fit(target(k),view,box)
 actual=p['bounds']
 delta=np.subtract(actual,geometry['expected'])
 return dict(name=name,view=view,target=k,box=box,sha256=sha(folder/(name+'.png')),**geometry,actual=actual,delta=delta.tolist(),max_delta=float(abs(delta).max()))
if __name__=='__main__':
 folder=D/sys.argv[1]
 for name in sys.argv[2:]:
  im=screen(folder,name)
  box=geometry(im)
  print(name,box,coverage(im,box))
