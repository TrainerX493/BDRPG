import os,sys,itertools,hashlib
from pathlib import Path
sys.path.insert(0,str(Path(sys.argv[1])/'semantics'))
from journal import journal
from plan import plan
M=(1<<64)-1
K=1<<31
P=10**99
V=lambda x=0,z=0,l=0,p=2,w=4,h=4,a=0,n=2: ('Show',x,z,l,p,w,h,a,n)
S=lambda e,u=0,v=0,a=0: ('Propose',a,e,u,v)
A=lambda i,a=0: ('Settle',a,i)
U=('Undo',);D=('Redo',)
def cases(seed,facts):
    result=journal(seed,facts)
    assert result!=('BadSeed',)
    groups=0
    for m in range(1<<max(0,len(facts)-1)):
        cuts=[0]+[j+1 for j in range(len(facts)-1) if (m>>j)&1]+[len(facts)]
        batches=tuple(facts[a:b] for a,b in zip(cuts,cuts[1:]))
        assert plan(seed,batches)==result
        assert plan(seed,((),)+tuple(itertools.chain.from_iterable((b,()) for b in batches)))==result
        groups+=2
    return result,groups
# signed components before validation; malformed only on second map.
v=((M,M,((M,K-1,-K,-32768),(1,-K,K-1,32767))),)
for m in [(-1,0,()),(M+1,0,()),(1,-1,()),(1,M+1,()),(M,M,()),(2,1,((0,0,0,0),)),(2,1,((2,0,0,0),)),(2,2,((1,0,0,0),(2,0,0,0))),(2,2,((1,0,0,0),(1,0,0,1))),(2,2,((1,-K-1,0,0),)),(2,2,((1,0,K,0),)),(2,2,((1,0,0,32768),))]:
    seed=(0,v+(m,)); f=(A(0),)
    assert journal(seed,f)==plan(seed,((),f,()))==('BadSeed',)
seed=(1,v+((1,M-1,((1,0,0,0),(3,0,0,1))),))
assert journal(seed,())==plan(seed,())==plan(seed,((),(),()))
assert not any(m[-1] for m in plan(seed,())[0][-1])
assert plan(seed,())[0][-1][0][2][1][0][0]==1
# exact last ID with Undo, Same, Exhausted (retain both marks and old redo), then travel.
f=(V(1,1),S(1),A(2),U,V(),S(5),A(6),S(5,2,2),A(8),D)
(_,r),count=cases(seed,f)
assert r[2][2][1]==('Paint',1,1,((M,1,1,0),))
assert r[3][4][-1][1][-1] and r[3][4][-1][1][1]==M
assert r[6][3]==('Same',) and r[6][4]==r[4][4]==r[8][4]
assert r[8][3]==('Refused','Exhausted',(1,1,0))
assert r[9][4]==r[2][4] and r[9][2]==(('Travel',1,'Redo',0,1),)
# old display remains the proposal's source; stale and foreign requests don't cancel it; tab-switch order.
f=(V(-P,-P,-12,160,160*P+1,160*P+1,1,P),S(1,160*P,160*P,P),V(l=13),('Tab',1,0),S(3),('Revoke',P,1),('Tab',3,1),('Tab',3,0),A(2,P))
(_,r),g=cases(seed,f);count+=g
assert r[1][4][3][-1]==((0,0,-12),)
assert [x[3] for x in r[3:7]]==[('Refused','Stale'),('Refused','Busy'),('Refused','Foreign'),('Same',)]
assert r[7][2]==(('Cancel',r[1][4][3]),('Switch',1,M)) and r[7][4][2:5]==(None,None,0)
assert r[8][3]==('Refused','Missing')
# 2x2 clipping plus allocations on abandoned histories; cannot flush unmatched stage.
b=(0, ((5,6,((6,0,0,0),(3,0,0,1))),))
f=(('Brush',2),V(0,K-1,1,2,1,1),S(2),A(3),U,V(-1,-1),S(6),V(9,9),A(7),D,V(K-1,K-1),S(11))
(_,r),g=cases(b,f);count+=g
assert r[3][2][1]==('Paint',5,1,((7,0,K-1,1),(8,1,K-1,1)))
assert r[8][2][1]==('Paint',5,2,((9,-1,-1,0),(10,0,-1,0),(11,-1,0,0)))
assert r[9][3]==('Refused','Empty') and r[-1][4][3][-1]==((K-1,K-1,0),)
# timeline with 52, branch after 49 Undo, then redo over new lineage
f=tuple(itertools.chain.from_iterable((V(j+1),S(3*j+1),A(3*j+2)) for j in range(52)))+(U,)*49
f+=(V(999),S(206),A(207),U,U,U,D,D,D)
x=journal(b,f)
assert x==plan(b,(f[:207],(),f[207:]))==plan(b,tuple((t,) for t in f))
r=x[1]
assert [z[4][-1][0][2][0] for z in r[-7:]]==[53,3,2,2,3,53,53]
assert [s[0] for s in r[207][4][-1][0][3]]==[3,2]
assert all(z[4][-1][0][1]==59 and z[4][4]==53 for z in r[-7:])
print('checked 12 malformed seeds, empty bursts,',count,'all-split and empty-seam groupings; 52-edit branch held revision 2 limit and mark 59')
