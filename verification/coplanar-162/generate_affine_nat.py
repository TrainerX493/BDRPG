"""Emit explicit AC/distributivity proofs in Bend. Output, not this script, is checked."""
from collections import defaultdict
from pathlib import Path
import sys

def add(a,b): return ('a',a,b)
def mul(a,b): return ('m',a,b)
def is_node(e,op): return isinstance(e,tuple) and e[0] == op
def at(root,p):
    for i in p: root=root[i]
    return root
def replace(root,p,v):
    if not p: return v
    return (root[0], replace(root[1],p[1:],v),root[2]) if p[0]==1 else (root[0],root[1],replace(root[2],p[1:],v))
def fmt(e):
    if isinstance(e,str): return e
    return 'Nat.'+ ('add(' if e[0]=='a' else 'mul(') + fmt(e[1])+', '+fmt(e[2])+')'
def fargs(*args): return ', '.join(map(fmt,args))

class Certificate:
    def __init__(self,L,R):
        self.roots=[L,R]
        self.lines=[]
    def get(self,i,p):
        return at(self.roots[i],p)
    def rew(self,i,p,rhs,why=None):
        lhs=self.get(i,p)
        if lhs==rhs:return
        if why is not None:
            context=list(self.roots)
            context[i]=replace(context[i],p,'_')
            self.lines.append(f"  %Equal.sym(Nat, {fargs(lhs,rhs)}, {why}) :")
            self.lines.append(f"    {{{fmt(context[0])} == {fmt(context[1])} : Nat}}")
        self.roots[i]=replace(self.roots[i],p,rhs)
    def norm(self,i,p):
        e=self.get(i,p)
        if not isinstance(e,tuple): return
        self.norm(i,p+(1,))
        self.norm(i,p+(2,))
        op,l,r=self.get(i,p)
        if op=='m':
            if is_node(l,'a'):
                x,y=l[1:]
                self.rew(i,p,add(mul(x,r),mul(y,r)),f"M.mul_distrib_left({fargs(x,y,r)})")
                self.norm(i,p)
                return
            if is_node(r,'a'):
                x,y=r[1:]
                self.rew(i,p,add(mul(l,x),mul(l,y)),f"M.mul_distrib_right({fargs(l,x,y)})")
                self.norm(i,p)
                return
        self.ac(i,p,op)
    def ac(self,i,p,op):
        _,l,r=self.get(i,p)
        f=add if op=='a' else mul
        A='N.add_' if op=='a' else 'M.mul_'
        C='N.add_comm' if op=='a' else 'N.mul_comm'
        S='N.swap_first' if op=='a' else 'mul_swap_first'
        if op=='a':
            if l=='0n': self.rew(i,p,r); return
            if r=='0n': self.rew(i,p,l,f"N.add_zero({fmt(l)})");return
        else:
            if l=='0n':self.rew(i,p,l);return
            if r=='0n':self.rew(i,p,r,f"N.mul_zero({fmt(l)})");return
            if l=='1n':self.rew(i,p,r,f"N.add_zero({fmt(r)})");return
            if r=='1n':self.rew(i,p,l,f"Z.mul_one({fmt(l)})");return
        if is_node(l,op):
            x,y=l[1:]
            self.rew(i,p,f(x,f(y,r)),f"{A}assoc({fargs(x,y,r)})")
            self.ac(i,p+(2,),op)
            self.ac(i,p,op)
            return
        if is_node(r,op):
            x,y=r[1:]
            if fmt(l)>fmt(x):
                self.rew(i,p,f(x,f(l,y)),f"{S}({fargs(l,x,y)})")
                self.ac(i,p+(2,),op)
            return
        if fmt(l)>fmt(r):
            self.rew(i,p,f(r,l),f"{C}({fargs(l,r)})")
    def proof(self):
        self.norm(0,())
        self.norm(1,())
        assert self.roots[0]==self.roots[1],tuple(map(fmt,self.roots))
        return '\n'.join(self.lines+['  {==}'])

def pos_parts(s):
    return tuple(s+v for v in ('p','n','d'))
def neg(a):
    p,n,d=a
    return n,p,d
def plus(a,b):
    p,n,d=a
    u,v,e=b
    return add(mul(p,e),mul(u,d)),add(mul(n,e),mul(v,d)),mul(d,e)
def times(a,b):
    p,n,d=a
    u,v,e=b
    return add(mul(p,u),mul(n,v)),add(mul(p,v),mul(n,u)),mul(d,e)
def minus(a,b):return plus(a,neg(b))
def balance(a,b):
    p,n,d=a
    u,v,e=b
    return add(mul(e,p),mul(d,v)),add(mul(e,n),mul(d,u))

P,N,D=ap,an,ad=pos_parts('a')
up,un,ud=pos_parts('b')
tp,tn,td=pos_parts('t')
one=('1n','0n','1n')
a=(ap,an,ad);b=(up,un,ud); t=(tp,tn,td)
l=plus(times(minus(one,t),a),times(t,b))
r=plus(a,times(t,minus(b,a)))
lbal,rbal=balance(l,r)
proof=Certificate(lbal,rbal).proof()
header='''import Base
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_int_project.bend as Z

# Exact, generated semiring calculations. Only Base Nat and proven
# associative, commutative and distributive rewrites are used.
def mul_swap_first(+a: Nat, +b: Nat, +c: Nat) ->
    {Nat.mul(a, Nat.mul(b, c)) == Nat.mul(b, Nat.mul(a, c)) : Nat}:
  %M.mul_assoc(a, b, c) : {_ == Nat.mul(b, Nat.mul(a, c)) : Nat}
  %N.mul_comm(b, a) : {Nat.mul(_, c) == Nat.mul(b, Nat.mul(a, c)) : Nat}
  M.mul_assoc(b, a, c)
'''
binds=', '.join('+'+x+': Nat' for x in a+b+t)
p=Path('proof_canonical_affine_balance.bend')
p.write_text(header+f'\ndef blend_balance({binds}) ->\n    {{{fmt(lbal)} == {fmt(rbal)} : Nat}}:\n'+proof+'\n')
print(f'{p.name}: {p.stat().st_size} bytes, {len(proof.splitlines())//2} explicit rewrites')

# Bridge the generated natural certificates back to the checked exact
# primitive A operations. Each bridge carries both operands' exact parts.
class Expr:
    def __init__(self, term, parts, reason):
        self.term=term
        self.parts=parts
        self.reason=reason
    def binary(self,other,op):
        return Expr(f'A.{op}({self.term}, {other.term})',
             {'plus':plus,'minus':minus,'times':times}[op](self.parts,other.parts),
             f'F.{op}_via({self.term}, {other.term}, {fargs(*self.parts,*other.parts)}, {self.reason}, {other.reason})')
    def __add__(self,o):return self.binary(o,'plus')
    def __sub__(self,o):return self.binary(o,'minus')
    def __mul__(self,o):return self.binary(o,'times')
    def __neg__(self):
        return Expr(f'A.negative({self.term})',neg(self.parts),f'F.neg_via({self.term}, {fargs(*self.parts)}, {self.reason})')
    @classmethod
    def var(cls,n):
        return cls(n,pos_parts(n),f'F.exact_parts({n})')
    @classmethod
    def nat(cls,n):
        return cls(f'A.nat({n}n)',(f'{n}n','0n','1n'),f'F.literal_parts({n}n, 0n, 0n)')

a,b,t,k,x=map(Expr.var,'abtkx')
zero=Expr.nat(0)
one=Expr.nat(1)
def bridge(name,args,left,right,label='',preexisting=None):
    lefts,rights=balance(left.parts,right.parts)
    if preexisting is None:
        bind=', '.join('+'+q+': Nat' for z in args for q in z.parts)
        ident=f'{name}_balance'
        with p.open('a') as f:
            f.write(f'\ndef {ident}({bind}) ->\n    {{{fmt(lefts)} == {fmt(rights)} : Nat}}:\n')
            f.write(Certificate(lefts,rights).proof()+'\n')
    else:
        ident=preexisting
    pars=', '.join('+'+v.term+': T.Rat' for v in args)
    asgn=[]
    for v in args:
        for j,component in enumerate(('F.credit','F.debit','R.denominator')):
            asgn.append(f'  +{v.parts[j]} = {component}({v.term})')
    asgn='\n'.join(asgn)
    result=label or left.term
    call=f'Q.{ident}({fargs(*(q for v in args for q in v.parts))})'
    return f'''def {name}({pars}) -> R.Same({result}, {right.term}):
{asgn}
  F.same_via({left.term}, {right.term},
    {fargs(*left.parts)}, {fargs(*right.parts)},
    {left.reason},
    {right.reason},
    {call})
'''
anchor='''import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./proof_canonical_rational_parts.bend as F
import ./proof_canonical_affine_balance.bend as Q

# Connect checked natural algebra to the actual archived exact operations.
'''
dest=Path('proof_canonical_affine_operations.bend')
dest.write_text(anchor+'\n'+'\n'.join([
    bridge('affine_from_start',(a,b,t),(one-t)*a+t*b,a+t*(b-a),'S.blend(t, a, b)','blend_balance'),
    bridge('add_sub_restore',(a,x),a+(x-a),x),
    bridge('sub_sub_restore',(a,x),a-(a-x),x),
    bridge('times_flip',(a,b),a*b,b*a),
    bridge('product_of_negative',(t,k),t*(-k),-(t*k)),
    bridge('reverse_difference',(a,b),a-b,-(b-a)),
    bridge('zero_product',(t,),t*zero,zero),
    bridge('add_zero_exact',(a,),a+zero,a),
    bridge('subtract_self',(a,),a-a,zero),
    bridge('add_difference',(a,b,k),(a+k)-(b+k),a-b),
    bridge('minus_add_cancel',(a,k),(a+k)-k,a),
    bridge('minus_regroup',(a,b,k),a-(b+k),(a-b)-k),
    bridge('one_minus_zero',(a,),one-a,one-a),
]))
print(f'{p.name}: {p.stat().st_size} bytes after additional identity certificates')
print(f'{dest.name}: {dest.stat().st_size} bytes')
