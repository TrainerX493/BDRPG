import csv,statistics as st,sys
from pathlib import Path
def read(name):return list(csv.DictReader(open(name)))
rows=read("phases.csv")
for r in rows:
 for k in r:
  if k!='id':r[k]=float(r[k])
 r['setup']=r['fixture']+r['save']+r['open']
 r['ui']=r['init']+r['interaction']
 r['callbacks']=r['init_callback']+r['ui_callback']
 r['ui_pct']=r['ui']/r['elapsed']*100
 r['callbacks_pct']=r['callbacks']/r['elapsed']*100
def triple(vals):
 return f'{st.median(vals):.4f} [{min(vals):.4f}–{max(vals):.4f}]'
out=['| Mode | Test | Creation | Save | Open | Harness | Interaction | Drop | Total |','|---|---|---:|---:|---:|---:|---:|---:|---:|']
other=['| Mode | Test | Init callbacks | Init callback s | UI callbacks | UI callback s | Callback % | Setup s |','|---|---|---:|---:|---:|---:|---:|---:|']
for mode in ('D','R'):
 for key in (2,3):
  selected=[r for r in rows if r['id'].startswith('P-exact') and r['id'].endswith(mode) and r['test']==key]
  if not selected: continue
  label='Escape' if key==2 else 'Held'
  med=lambda k:st.median(r[k] for r in selected)
  out.append('| '+mode+' | '+label+' | '+' | '.join(f'{med(k):.4f}' for k in ['fixture','save','open','init','interaction','drop','elapsed'])+' |')
  other.append(f"| {mode} | {label} | {int(med('init_calls'))} | {med('init_callback'):.3f} | {int(med('ui_calls'))} | {med('ui_callback'):.3f} | {med('callbacks_pct'):.2f} | {med('setup'):.4f} |")
  print(mode,key,'n',len(selected),'Total',triple([r['elapsed'] for r in selected]),'setup ms',triple([r['setup']*1000 for r in selected]),'callbacks%',triple([r['callbacks_pct'] for r in selected]))
Path('phase_table.md').write_text('\n'.join(out)+'\n')
Path('callback_table.md').write_text('\n'.join(other)+'\n')
print('\n'.join(out+other))
if Path('tail.csv').exists():
 for x in read("tail.csv"):
  if x['id'][0]!='P':continue
  print(x['id'],'from running',*[round(float(x[k])-float(x['running']),3) for k in ('other','escape','held','finish')])
  for r in rows:
   if r['id']==x['id']:
    print(int(r['test']),*(f'{k}={r[k]:.3f}' for k in ['elapsed','setup','init','interaction','drop','callbacks_pct']), 'relative start',round(r['start']-float(x['running']),3))

