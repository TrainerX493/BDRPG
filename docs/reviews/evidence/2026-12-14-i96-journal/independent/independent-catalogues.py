import os, sys, tempfile
from pathlib import Path
k=Path(sys.argv[1])
sys.path.insert(0,str(k/'identity_checks'))
from observe import actual,choose as C,publish as P,observe,encode
L=2**32-1
t=('t',0); s=('s',0); e=('e',1,0); f=('e',2,0); l=('l',0)
a=('b', t, ('n',0,0)); b=('b', t, ('n',0,1)); other=('s',s,('.',)); r=('r',None,('.',))
m=('i',l,('x',0))
rows=((other,(l,)),(b,()),(a,(e,)),(other,(s,)),(a,(t,f)))
# Duplicates, different related lists, hidden rows, NoRelated stays on distinct object.
p=P(L,None,rows,'b',L); q=P(L,f,rows,None,L)
case1=(C(L,L),p,C(2,1),C(1,1),C(3,L),q,P(L,f,rows,'s',L),P(0,f,(),revision=L),q)
want1='x:-;p:F/F:.:-;a:F/F:e2/0:b:t0:n0/0;z:F/F:e2/0:b:t0:n0/0;y:F/F:e2/0:b:t0:n0/0;p:F/F:e2/0:b:t0:n0/0;p:F/F:e2/0:-;p:0/F:e2/0:-;p:F/F:e2/0:b:t0:n0/0;'.replace('F',str(L))
# Revocation on inspection change and rollback; filter/no-preference fallback.
u=P(1,t,rows); case2=(u,C(2),u,P(1,s,rows),u,P(1,None,((r,()),)),C(0),u)
want2='p:1/0:t0:b:t0:n0/1;a:1/0:t0:b:t0:n0/0;p:1/0:t0:b:t0:n0/0;p:1/0:s0:s:s0:.;p:1/0:t0:b:t0:n0/1;p:1/0:.:-;a:1/0:.:r:.:.;p:1/0:t0:b:t0:n0/1;'
# Level map preference, filters, rejected choice overriding remembered choice.
r3=((r,(t,)),(('s',None,('.',)),()),(other,()))
page3=P(3,None,r3)
case3=(page3,C(1),P(3,None,r3,'r'),page3,C(0),page3)
want3='p:3/0:.:-;a:3/0:.:s:.:.;p:3/0:.:-;p:3/0:.:s:.:.;a:3/0:.:r:.:.;p:3/0:.:-;'
# Same transition/same boundary ID/different edge; successful and refused replacement.
r4=((m,(e,s)),(('i',e,('x',1)),(l,)),(('i',f,('x',1)),(l,)))
case4=(P(0,e,r4),C(2,0),P(0,l,r4),P(0,l,r4[0:1]),C(1),P(0,l,r4),P(0,l,r4,revision=1),P(0,l,r4))
want4='p:0/0:e1/0:i:e1/0:x1;a:0/0:l0:i:e2/0:x1;p:0/0:l0:i:e2/0:x1;p:0/0:l0:i:l0:x0;y:0/0:l0:i:l0:x0;p:0/0:l0:i:e2/0:x1;p:0/1:l0:i:l0:x0;p:0/0:l0:i:l0:x0;'
# Rust filter-only shortcut excluded: previous visible A mentions object, B now subject.
ar=(other,(t,)); br=(a,()); case5=(P(0,t,(ar,br),'s'),P(0,t,(ar,br)))
want5='p:0/0:t0:s:s0:.;p:0/0:t0:b:t0:n0/0;'
# Revision on other owner and refusal cannot revoke choice for first map, then direct choice updates.
case6=(u,C(2),P(2,t,rows),C(2),P(2,t,rows,revision=1),C(2,4),u,C(1),u)
want6='p:1/0:t0:b:t0:n0/1;a:1/0:t0:b:t0:n0/0;p:2/0:t0:b:t0:n0/1;a:2/0:t0:b:t0:n0/0;p:2/1:t0:b:t0:n0/1;z:2/1:t0:b:t0:n0/1;p:1/0:t0:b:t0:n0/0;a:1/0:t0:b:t0:n0/1;p:1/0:t0:b:t0:n0/1;'
cases=[(case1,want1),(case2,want2),(case3,want3),(case4,want4),(case5,want5),(case6,want6)]
with tempfile.TemporaryDirectory() as d:
    w=Path(d)
    for name in ('identity.bend','identity_spec.bend'):
        (w/name).write_bytes((k/'identity'/name).read_bytes())
    got=actual(Path(os.environ['BEND_HOME']),w,[i for i,j in cases])
assert len(got)==len(cases)
for i,((case,want),g) in enumerate(zip(cases,got),1):
    assert g==want+' | '+want,(i,g,want)
    assert encode(observe(case))==want
print('hand-calculated traces',len(cases),'events',sum(len(case) for case,_ in cases),'all matched')
