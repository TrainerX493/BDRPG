from pixels import *
import review as g
def audit():
 clean()
 check(stamp(B,base)==oldsha,'baseline')
 table=[]
 specs=[
 ('1280x720@1',[928,73,1272,359],[1119,94,1272,174],'top','framed','fit','iso','isoframe','narrow-top','narrow-selected',[1119,94,1272,358],'second-top','top'),
 ('1280x720@1.5',[752,110,1268,359],[1039,141,1268,261],'top-again','top-frame','fit-again','iso-again','iso-frame','narrow-selected','narrow',[1039,141,1268,261],'second','top'),
 ('1366x768@1',[1014,73,1358,383],[1205,94,1358,174],'top','framed','fit','iso','isoframe','narrow-top','narrow-iso',[1205,94,1358,174],'second','front'),
 ('1366x768@1.5',[837,110,1353,383],[1124,141,1353,261],'top','framed','fit','iso','isoframe','narrow-top','narrow-iso',[1124,141,1353,261],'second','iso')]
 for cfg,box,small,top,framed,fitname,iso,iso_frame,nt,ni,second_box,second,second_view in specs:
  a=D/('after-'+cfg)
  b=D/(('matched-before-' if cfg=='1366x768@1.5' else 'before-')+cfg)
  info=dict(size=cfg,before=b.name,after=a.name,measurements=[],comparisons={})
  def compare(d1,k1,d2,k2,rect,tag):
   im1=crop(screen(d1,k1),rect)
   im2=crop(screen(d2,k2),rect)
   diff=int(np.any(im1!=im2,axis=2).sum())
   info['comparisons'][tag]=dict(first=k1,second=k2,box=rect,changed_pixels=diff)
   check(diff==0,tag+' '+cfg+' '+str(diff))
  compare(b,'selected',a,'selected',box,'before-after front')
  compare(b,'top',a,top,box,'before-after top')
  compare(b,'iso',a,iso,box,'before-after iso')
  compare(a,top,a,fitname,box,'global Fit')
  if (a/'keyboard.png').exists():compare(a,framed,a,'keyboard',box,'keyboard')
  if cfg=='1280x720@1':
   compare(a,'wall',a,'start',box,'start refusal')
   compare(a,'wall',a,'opening',box,'opening refusal')
   compare(a,'wall',a,'portal',box,'portal refusal')
   compare(a,'grade',a,'graded',[1119,125,1272,358],'grade refusal')
   compare(a,'top',a,'restored',box,'pan Fit')
   compare(a,'top',a,'top2',box,'cycle')
   compare(a,'return-frame',a,'final-top',second_box,'return')
   compare(a,'selected',a,'framed',[212,68,916,694],'map viewport')
   compare(a,'selected',a,'framed',[928,385,1272,454],'inspector')
   compare(a,'selected',a,'framed',[0,698,1280,720],'revision')
   v=coverage(screen(a,'zoomed'),box)['surface']['bounds']
   p=coverage(screen(a,'pan'),box)['surface']['bounds']
   check(np.subtract(p,v).tolist()==[30,15,30,15] and v!=coverage(screen(a,'keyboard'),box)['surface']['bounds'],'pan and zoom')
   info['navigation']=dict(zoom=v,pan=p)
  if cfg=='1366x768@1.5':
   compare(a,'door-side',a,'opening2',[837,166,1353,383],'opening refusal')
   compare(a,'door-side',a,'portal',[837,166,1353,383],'portal refusal')
  if cfg=='1280x720@1.5':compare(a,'top-again',a,'fit-again',box,'global Fit repeat')

  checks=[(framed,'top','surface',box),(iso_frame,'iso','surface',box),(nt,'top','surface',small),(ni,'iso','surface',second_box if cfg=='1280x720@1' else small),(second,second_view,'second',second_box),('grade-wall','iso','grade',second_box),('wall','front' if cfg=='1280x720@1.5' else 'top','wall',box)]
  if cfg!='1280x720@1.5':checks.append(('door-side','side','door',box))
  if cfg=='1280x720@1':checks.extend([('front','front','surface',box),('side','side','surface',box),('wall-front','front','wall',box),('second-iso','iso','second',second_box)])

  for k,view,target,rect in checks:
   if k=='wall' and cfg=='1280x720@1.5':continue
   if k=='wall-front':continue
   q=measure(a,k,view,target,rect)
   info['measurements'].append(q)
   print(cfg,k,q['max_delta'],flush=True)
   check(q['max_delta']<=3.5,'projection '+cfg+' '+k)
  info['tile']=coverage(screen(a,'tile'),box)
  info['global']=coverage(screen(a,top),box)
  info['selected']=coverage(screen(a,framed),box)
  table.append(info)
  g.r['measurements']=table
 g.r['sum']={}
 raw=[]
 for f in sorted(D.glob('*/result.json')):
  n=f.parent.name
  if n.startswith('stock'):continue
  receipt=D/(n+'.json')
  j=json.loads(receipt.read_text())
  if j['status']=='running':
   receipt=D/(n+'-audit.json')
   j=json.loads(receipt.read_text())
  check(j['status']=='pass' and j['result']['status']=='passed' and j['result']['reason']==None,'status')
  check(all(sha(f.parent/name)==v for name,v in j['files'].items()),'files')
  check(sha(f.parent/'project/project.json')==sha(D/'geometry/project.json'),'final bytes')
  raw.append(dict(run=n,receipt=sha(receipt),result=j['result'],captures=j['captures'],acks=j['acks'],min_wait_ms=j['min_wait_ms']))
 g.r['sum']=dict(runs=raw,acks=sum(v['acks'] for v in raw),captures=sum(v['captures'] for v in raw),min_wait_ms=min(v['min_wait_ms'] for v in raw))
stage('native-verified',None,.4,pre=audit)
