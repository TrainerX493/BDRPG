import json,hashlib,csv,re,statistics as st
from pathlib import Path
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(f):return list(csv.DictReader(open(f)))
for s in Path('freeze.sha256').read_text().splitlines():
 h,f=s.split('  ')
 assert digest(Path(f))==h
cases=read('cases-ns.csv')
seen={}
for c in cases:
 k=(c['test'],c['case'])
 v=(int(c['init_calls']),int(c['ui_calls']))
 assert v==seen.setdefault(k,v), (c['id'], k, v,seen[k])
assert len(seen)==160
for test in '23':
 nums=[v for (t,n),v in seen.items() if t==test]
 assert len(nums)==80
 print('test',test,'calls per 80 cases',sum(x for x,y in nums),sum(y for x,y in nums))
records=read('runs.csv')
phases=read('phases.csv')
done={r['id'] for r in records}
for s in 'ABPQ':
 for m in 'DR':
  inv=Path(m+'.names').read_text().splitlines()
  assert len(set(inv))==len(inv)==(539 if m=='D' else 545)
  assert s+'-list-'+m in done
  for rec in records:
   if rec['id'].startswith(s+'-full-') and rec['id'].endswith(m):
    assert int(rec['passed'])==len(inv)
  if s in 'PQ':
   for k in '23':
    isolated=[row for row in phases if row['id'].startswith(f'{s}-exact-{k}-') and row['id'].endswith(m)]
    assert len(isolated)==3 and sum(int(x['cases']) for x in isolated)==240
    print(s,k,m,'medians',*(f'{key}={st.median(float(x[key]) for x in isolated):.4f}' for key in ['elapsed','fixture','save','open','init','interaction','drop','init_callback','ui_callback']))
assert len(cases)==2240 and len(phases)==28
assert len([r for r in records if '-full-' in r['id']])==14
flags=[json.loads(l) for path in Path('B').glob('*.flags') for l in path.read_text().splitlines()]
assert {crate for crate,opts,test in flags if 'opt-level=1' in opts}=={'egui','epaint','harfrust','vello_cpu'}
assert all('debug-assertions=on' in opts and 'overflow-checks=off' not in opts for _,opts,_ in flags if 'opt-level=1' in opts)
assert len([n for n,o,t in flags if n=='bdrpg_editor' and t and not o])==2
assert {f.stem for s in 'ABPQ' for f in Path(s).glob('*.log')}==done
print('All raw logs accounted for.',len(records),'commands.',len(cases),'cases.')

