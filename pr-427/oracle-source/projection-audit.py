from pathlib import Path
source=Path(__file__).with_name('native-audit.py').read_text().replace('[1119,125,1272,358]','[1119,140,1272,358]').replace("'native-verified'","'native-projections'")
source=source.replace("   if k=='wall-front':continue","")
source=source.replace("   info['measurements'].append(q)", """   if k in ('door-side','wall-front'):
    i=0 if k=='door-side' else 2
    overlay=coverage(screen(a,k),rect)['wall' if i==0 else 'door']['bounds']
    check(overlay[0]<q['expected'][i]<overlay[2] and abs(overlay[2 if i==0 else 0]-q['actual'][i])<=1,'occlusion')
    ratio=.88*(rect[3]-rect[1])/3
    q['unoccluded_bounds']=q['expected']
    q['expected'][i]+=ratio*(.1 if i==0 else -.1)
    q['delta']=np.subtract(q['actual'],q['expected']).tolist()
    q['max_delta']=max(abs(x) for x in q['delta'])
    q['occluding_bounds']=overlay
    if k=='door-side':
     pic=crop(screen(a,k),rect)
     mask=color(pic,[236,185,91],3)
     h,w=mask.shape
     spans=(np.where(np.diff(mask[h//2]))[0]+1).tolist()
     lintel=(np.where(np.diff(mask[:,w//2]))[0]+1).tolist()
     q['openings']=dict(spans=spans,lintel=lintel)
     check(len(spans)==4 and len(lintel)==2 and abs(spans[2]-spans[1]-1.2*ratio)<3 and abs(lintel[1]-lintel[0]-.8*ratio)<3,'lintel and jambs')
   info['measurements'].append(q)""")
source=source.replace("q['unoccluded_bounds']=q['expected']","q['unoccluded_bounds']=q['expected'].copy()")
exec(compile(source,'native-audit.py','exec'))
