import csv,datetime as dt,json,re,hashlib,sys,math
from pathlib import Path
names=json.loads(Path('shortlist.json').read_text())['exact'][1:3]
allruns=[json.loads(l) for l in Path('runs.jsonl').read_text().splitlines()]
def digest(f):return hashlib.sha256(f.read_bytes()).hexdigest()
def save(path,rows):
 if rows:
  with Path(path).open('w') as f:
   w=csv.DictWriter(f,fieldnames=list(rows[0]),lineterminator='\n')
   w.writeheader()
   w.writerows(rows)
def cargo(s):
 vals=re.findall(r'([\d.]+)([ms])',s)
 return round(sum(float(x)*(60 if u=='m' else 1) for x,u in vals),3)
runrows=[]
phases=[]
cases=[]
last=[]
for i,r in enumerate(allruns):
 rid=r['id']
 side,kind,*args,mode=rid.split('-')
 p=Path(side)
 log=p/(rid+'.log')
 events=p/(rid+'.events')
 assert digest(log)==r['sha'] and digest(events)==r['eventsha']
 text=log.read_text()
 assert r['exit']==0 and not r.get('timeout') and r['oom']==0
 assert r['memmax']=='6442450944' and r['swap']=='0'
 if i:assert r['unix_ns']>=allruns[i-1]['end_unix_ns']
 assert abs((r['end_unix_ns']-r['unix_ns'])/1e9-r['wall'])<0.01
 rec=dict(id=rid,start=r['start'],end=r['end'],wall=r['wall'],cpu=r['cpu'],rss_KiB=r['rss'],peak_MiB=round(r['peak']/2**20,2),free_MiB=r['free_mib'],load1=r['load1'],crates=r['compiles'],cargo=cargo(r['finished'][0]) if r['finished'] else '',passed='',failed='',ignored='',measured='',filtered='',libtest='',exit=r['exit'],cmd=r['cmd'],logsha=r['sha'],eventsha=r['eventsha'])
 if kind in ('full','exact','list','warm'):
  assert r['compiles']==0
  assert Path(json.loads((p/(mode+'.id')).read_text())['path']).name in text
 inv=Path(mode+'.names').read_text().splitlines()
 if kind=='list':
  assert re.findall(r'(?m)^(\S+): test$',text)==inv
 if kind in ('full','exact'):
  t=re.search(r'test result: ok. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out; finished in ([\d.]+)s',text)
  assert t
  fields=list(map(int,t.groups()[:5]))
  rec.update(zip(['passed','failed','ignored','measured','filtered'],fields))
  rec['libtest']=float(t[6])
  assert fields[1:4]==[0]*3 and fields[0]+fields[4]==len(inv)
  times={}
  data=[line.split('\t',1) for line in events.read_text().splitlines()]
  for stamp,line in data:
   ts=int(stamp)/1e9
   if line.startswith('running '):beg=ts
   elif line.startswith('test result:'):end=ts
   elif line.endswith(' ... ok'):
    name=line.split()[1]
    assert name not in times
    times[name]=ts
  assert sorted(times)==sorted(inv if kind=='full' else [names[int(args[0])-2]])
  assert len(times)==fields[0]
  assert abs(end-beg-float(t[6]))<0.20, (rid,beg,end,t[6])
  if kind=='full':
   ordered=list(times)
   other=max(v for k,v in times.items() if k not in names)
   last.append(dict(id=rid,running=beg,finish=end,other=other,other_name=next(k for k in reversed(ordered) if k not in names),escape=times[names[0]],held=times[names[1]],escape_back=len(ordered)-ordered.index(names[0]),held_back=len(ordered)-ordered.index(names[1]),final_two=round(times[ordered[-1]]-times[ordered[-3]],6),after_other=round(times[ordered[-1]]-other,6),last_one=round(times[ordered[-1]]-times[ordered[-2]],6),until_exit=round(r['wall']-other,6),last_six=' '.join(ordered[-6:])))
  if side in ('P','Q'):
   for q in ([2,3] if kind=='full' else [int(args[0])]):
    raw=(p/rid/str(q)).read_text().splitlines()
    unix,elapsed=map(int,raw[0].split(','))
    vals=[list(map(int,l.split(','))) for l in raw[1:]]
    assert len(vals)==80 and all(len(a)==10 and a[7]<=a[3] and a[9]<=a[4] for a in vals)
    cols='fixture save open init interaction drop init_calls init_callback ui_calls ui_callback'.split()
    for n,a in enumerate(vals,1):
     cases.append(dict(id=rid,test=q,case=n,**dict(zip(cols,a))))
    sums=[sum(col) for col in zip(*vals)]
    total=sum(sums[:6])
    start=(unix-r['unix_ns'])/1e9
    elapsed=elapsed/1e9
    observed=times[names[q-2]]
    diff=observed-start-elapsed
    assert 0<=elapsed-total/1e9<0.5 and -0.010<diff<0.5,(rid,diff,total,elapsed)
    phases.append(dict(id=rid,test=q,cases=len(vals),start=start,elapsed=elapsed,ok=observed,ok_delay=round(diff,7),**dict(zip(cols,[x if k.endswith('calls') else x/1e9 for k,x in zip(cols,sums)]))))
 runrows.append(rec)
save('runs.csv',runrows)
save('phases.csv',phases)
save('cases-ns.csv',cases)
save('tail.csv',last)
print('Validated',len(runrows),'commands,',len(cases),'cases')
for a in last:
 print(a['id'],a['escape_back'],a['held_back'],a['after_other'],a['last_one'])
for r in phases:
 if 'full' in r['id']:print(r['id'],r['test'],*[round(r[k],3) for k in ('start','elapsed','ok','fixture','save','open','init','interaction','drop')])

