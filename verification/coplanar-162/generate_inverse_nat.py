from pathlib import Path
import generate_affine_nat as G

G.p=Path('proof_canonical_inverse_balance.bend')
G.p.write_text(G.header)
a,t,k,x=map(G.Expr.var,'atkx')
one=G.Expr.nat(1)
src=G.anchor.replace('proof_canonical_affine_balance.bend as Q','proof_canonical_inverse_balance.bend as Q')
bridges=[
    G.bridge('product_assoc_exact',(x,t,k),(x*t)*k,x*(t*k)),
    G.bridge('product_one_exact',(x,),x*one,x),
    G.bridge('affine_from_end_minus',(a,x,t),(one-t)*a+t*x,a-t*(a-x),'S.blend(t, a, x)'),
]
p,q='p','q'
forward=(p,'0n',q)
inverse=(q,'0n',p)
l,r=G.balance(G.times(forward,inverse),one.parts)
with G.p.open('a') as o:
    o.write(f'\ndef reciprocal_balance(+p: Nat, +q: Nat) ->\n    {{{G.fmt(l)} == {G.fmt(r)} : Nat}}:\n')
    o.write(G.Certificate(l,r).proof()+'\n')
l,r=G.balance(('p','n','q'),('g','0n','q'))
with G.p.open('a') as o:
    o.write(f'\ndef sign_balance(+n: Nat, +g: Nat, +q: Nat) ->\n    {{{G.fmt(G.replace(l,(1,2),'Nat.add(n, g)'))} == {G.fmt(r)} : Nat}}:\n') if False else None
l,r=G.balance((G.add('n','g'),'n','q'),('g','0n','q'))
with G.p.open('a') as o:
    o.write(f'\ndef sign_balance(+n: Nat, +g: Nat, +q: Nat) ->\n    {{{G.fmt(l)} == {G.fmt(r)} : Nat}}:\n')
    o.write(G.Certificate(l,r).proof()+'\n')
Path('proof_canonical_inverse_operations.bend').write_text(src+'\n'+'\n'.join(bridges))
