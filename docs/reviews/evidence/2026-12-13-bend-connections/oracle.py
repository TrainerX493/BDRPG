"""Independent R1 ordered expectations. Run after the documented parity commands."""
from pathlib import Path
from hashlib import sha256
from collections import Counter
from itertools import product
from subprocess import run, PIPE, STDOUT
from tempfile import TemporaryDirectory
from shutil import copyfile
import re, sys
def check(ok, what):
    if not ok: raise ValueError(what)
def parts(x): return [] if x=='-' else x.split(',')
def plan(r,fs,bs,js):
    records={}
    for f in parts(fs):
        k,x,z,h=map(int,f.split(':'))
        if k in records or (x,z,h) in records.values(): return 'invalid'
        records[k]=(x,z,h)
    marks={}
    def key(a,b): return tuple(sorted((a,b)))
    for index,b in enumerate(parts(bs),1):
        k,d,kind=b.split(':')
        if int(k) not in records: return 'invalid'
        x,z,h=here=records[int(k)]
        dx,dz={'N':(0,-1),'E':(1,0),'S':(0,1),'W':(-1,0)}[d]
        edge=key(here,(x+dx,z+dz,h))
        if edge in marks: return 'invalid'
        marks[edge]=kind,index
    links=[]
    for (a,(x,z,h)),(b,(u,v,t)) in product(records.items(), repeat=2):
        if abs(x-u)+abs(z-v)!=1 or abs(t-h)>int(r): continue
        pair=[marks.get(key((x,z,k),(u,v,k)), ('free',0)) for k in sorted({h,t})]
        if any(kind=='wall' for kind,_ in pair): continue
        via=next((f'door:{i}' for kind,i in pair if kind=='door'),'walk')
        links.append(f'{a}>{b}:{via}')
    for j in parts(js):
        a,b=map(int,j.split(':'))
        if a not in records or b not in records: return 'invalid'
        links.append(f'{a}>{b}:portal')
    return ','.join(links) or '-'
def heading(h,t,m,xs):
    exits=set(map(int,parts(xs)))
    if max(exits | {int(h)})>31: return 'invalid'
    r=(int(h)+int(t))%32
    opts={x for x in exits if abs((x-r+16)%32-16)<=int(m)}
    c=r if r in exits else opts.pop() if len(opts)==1 else '-'
    return f'{r} {c}'
def answer(q):
    ty,label,*data=q.split()
    s={'H':heading,'M':plan}[ty](*data)
    return label+' '+s
def check_corpus():
    seen=Counter()
    for fol in ['', 'generated-60-10000', 'generated-7-10000']:
        folder=Path('target/bend-connections')/fol
        queries=(folder/'queries.txt').read_text().splitlines()
        answers=(folder/'answers.txt').read_text().splitlines()
        for q,a in zip(queries,answers,strict=True):
            check(answer(q)==a,(q,a,answer(q)))
            seen[(q[0],a.endswith(' invalid'))]+=1
        print(fol or 'fixtures',len(queries),'match native Python oracle in order')
    check(sum(seen.values())==20068,seen)
    print('Counts by query kind, invalid:',dict(seen))
def check_extra():
    cases=[]
    for i,(h,t,m) in enumerate(product([0,1,15,16,31,32,33],[0,32,-32,33,-33,2147483600,-2147483600],[0,1,15,16,255])):
        r=(h+t)%32
        for j,xs in enumerate([[r]*28,[r,32,r],[(r+16)%32]*33,[(r-1)%32,(r+1)%32],[],[(r+1)%32,(r+2)%32]*5+[r]]):
            exits=','.join(map(str,xs)) or '-'
            cases.append(f'H h{i}-{j} {h} {t} {m} {exits}')
    for i,(d,e,dx,dz) in enumerate([('N','S',0,-1),('W','E',-1,0),('E','W',1,0),('S','N',0,1)]):
        for j,(a,b,h) in enumerate(product(['wall','door','open'],['wall','door','open'],[-1,0,1])):
            fs=f'31:-1:-1:0,5:{dx-1}:{dz-1}:{h},7:-1:-1:1,9:{dx-1}:{dz-1}:3'
            bs=f'5:{e}:{a},31:{d}:{b},9:{e}:open,7:{d}:door'
            js='31:5,31:5,5:5,5:9,31:5'
            for k,bds in enumerate([bs,bs+',100:N:wall','-',','.join(reversed(bs.split(',')))]):
                cases.append(f'M m{i}-{j}-{k} 3 {fs} {bds} {js}')
    cases.extend(['M empty 0 - - -','M id-zero 0 0:0:0:0 - 0:0,0:0','M far 399 0:2147483647:0:32767,1:-2147483648:0:-32768 0:E:door,1:W:door 1:1','M unordered 1 20:0:0:-1,5:1:0:0,0:0:-1:0,1:0:0:0,90:1:0:1 5:W:door,0:S:wall,20:N:open 0:0,5:20,20:5,20:0','M repeat-id 1 9:0:0:-1,9:0:0:1 - -','M repeat-cell 1 9:0:0:-1,1:0:0:-1 - -','M missing-src 3 7:3:0:1 - 9:7','M missing-dst 3 7:3:0:1 - 7:9'])
    v=Path('verification')
    with TemporaryDirectory() as d:
        p=Path(d)
        for f in ['connections.bend','plan_spec.bend','heading_spec.bend','connection_parity.bend']: copyfile(v/f,p/f)
        adapter=(p/'connection_parity.bend').read_text()
        start=adapter.index('def plan.answer')
        end=adapter.index('def query')
        spec='import ./plan_spec.bend as P\nimport ./heading_spec.bend as H\n'+adapter[:start]+'''def print_plan(a: Maybe<&2, List<&2, C.Connection>>) -> String:
  match a:
    case None{}:
      "invalid"
    case Some{xs}:
      field(show_links(xs))

def plan(p: C.Plan) -> String:
  print_plan(P.plan_spec(p))

'''+adapter[end:].replace('C.request_heading(', 'H.heading_spec(')
        (p/'spec.bend').write_text(spec)
        chunks=[]
        for i in range(0,len(cases),60):
            path=p/f'q{i}'
            path.write_text('\n'.join(cases[i:i+60])+'\n')
            chunks.append(path.name)
        wanted=[answer(q) for q in cases]
        for mode in ['connection_parity','spec']:
            out=run(['bend',mode+'.bend',*chunks],cwd=d,stdout=PIPE,stderr=STDOUT,timeout=60,text=True)
            check(out.returncode==0,out.stdout[-1200:])
            for got,want,q in zip(out.stdout.splitlines(),wanted,cases,strict=True):
                check(got==want,(q,want,got))
            print(mode,len(wanted),'fresh cases match in order, sha256',sha256(out.stdout.encode()).hexdigest())
        for t in [-2147483600,-65537,-31,-2,1,25,33,2147483600]:
            at=2**48-(t%32)
            for h in [at-1,at]:
                path=p/'probe'
                path.write_text(f'H threshold {h} {t} 0 -\n')
                for mode in ('connection_parity','spec'):
                    out=run(['bend',mode+'.bend','probe'],cwd=d,stdout=PIPE,stderr=STDOUT,timeout=10,text=True)
                    if h==at and mode=='spec': check(out.returncode!=0 and 'largest immediate' in out.stdout,out.stdout)
                    else: check(out.returncode==0 and out.stdout=='threshold invalid\n',(h,t,mode,out.stdout))
        print('8 signed turns: last safe and first overflowing immediate, model invalid on both')
if __name__=='__main__':
    check_corpus()
    check_extra()
