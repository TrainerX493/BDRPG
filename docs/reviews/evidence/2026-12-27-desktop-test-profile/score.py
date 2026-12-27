import csv,json,statistics as st
from pathlib import Path
def load(name):return list(csv.DictReader(open(name)))
runs=load('runs.csv')
by={x['id']:x for x in runs}
tail={r['id']:r for r in load('tail.csv')}
def merge(a,b):return {**a,**b}
def get(k):return merge(by[k],tail.get(k,{}))
keys=['wall','cpu','cargo','libtest','after_other','last_one','final_two','rss_KiB','peak_MiB']
windows=[('A',1),('B',1),('B',2),('A',2),('A',3),('B',3)]
scored=[x['id'] for x in runs if x['id'][:1] in 'AB' and '-full-' in x['id']]
assert scored==[f'{a}-full-{n}-{m}' for a,n in windows for m in 'DR'][:len(scored)]
def amount(k,mode,col):
 vs=[float(get(k+'-'+m)[col]) for m in mode]
 return max(vs) if col in ['rss_KiB','peak_MiB'] else sum(vs)
scores={}
for a,i in windows:
 key=f'{a}-full-{i}'
 if key+'-R' not in by:continue
 scores[a+str(i)]={mode:{c:amount(key,mode,c) for c in keys} for mode in ['D','R','DR']}
for name,r in scores.items():
 print(name,*(f'{k}={r["DR"][k]:.3f}' for k in ['wall','cpu','libtest','after_other','cargo']))
for i in range(1,4):
 a,b=[scores.get(n+str(i)) for n in 'AB']
 if a and b:print('round',i,round(100*(1-b['DR']['wall']/a['DR']['wall']),3))
if len(scores)==6:
 for a in 'AB':
  for m in ('D','R'):
   for i in range(1,4):
    v=get(f'{a}-full-{i}-{m}')
    assert int(v['passed'])==(539 if m=='D' else 545) and int(v['crates'])==0
    assert all(v[c]=='0' for c in ('failed','ignored','measured','filtered','exit'))
  scores[a]={m:{k:st.median(scores[a+str(n)][m][k] for n in range(1,4)) for k in keys} for m in ('D','R','DR')}
 for k in keys:
  a,b=[scores[x]['DR'][k] for x in 'AB']
  print(k,f'{a:.3f} → {b:.3f} ({100*(1-b/a):.2f}% lower)')
 for a in 'AB':
  for kind in ('prep','warm'):
   print(a,kind,round(amount(a+'-'+kind,'DR','wall'),3))
 Path('scores.json').write_text(json.dumps(scores,indent=2)+'\n')

