import Base
import ./proof_support_nat.bend as N

def mul_distrib_left(a: Nat, -b: Nat, +c: Nat) ->
    {Nat.mul(Nat.add(a, b), c) == Nat.add(Nat.mul(a, c), Nat.mul(b, c)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %Equal.sym(Nat, Nat.mul(Nat.add(p, b), c), Nat.add(Nat.mul(p, c), Nat.mul(b, c)),
          mul_distrib_left(p, b, c)) :
        {Nat.add(c, _) == Nat.add(Nat.add(c, Nat.mul(p, c)), Nat.mul(b, c)) : Nat}
      Equal.sym(Nat, Nat.add(Nat.add(c, Nat.mul(p, c)), Nat.mul(b, c)),
        Nat.add(c, Nat.add(Nat.mul(p, c), Nat.mul(b, c))), N.add_assoc(c, Nat.mul(p, c), Nat.mul(b, c)))

def mul_distrib_right(+a: Nat, +b: Nat, +c: Nat) ->
    {Nat.mul(a, Nat.add(b, c)) == Nat.add(Nat.mul(a, b), Nat.mul(a, c)) : Nat}:
  %N.mul_comm(Nat.add(b, c), a) : {_ == Nat.add(Nat.mul(a, b), Nat.mul(a, c)) : Nat}
  %N.mul_comm(b, a) : {Nat.mul(Nat.add(b, c), a) == Nat.add(_, Nat.mul(a, c)) : Nat}
  %N.mul_comm(c, a) : {Nat.mul(Nat.add(b, c), a) == Nat.add(Nat.mul(b, a), _) : Nat}
  mul_distrib_left(b, c, a)

def mul_assoc(+a: Nat, +b: Nat, +c: Nat) ->
    {Nat.mul(Nat.mul(a, b), c) == Nat.mul(a, Nat.mul(b, c)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %Equal.sym(Nat, Nat.mul(Nat.add(b, Nat.mul(p, b)), c),
          Nat.add(Nat.mul(b, c), Nat.mul(Nat.mul(p, b), c)), mul_distrib_left(b, Nat.mul(p, b), c)) :
        {_ == Nat.add(Nat.mul(b, c), Nat.mul(p, Nat.mul(b, c))) : Nat}
      Equal.cong(Nat, Nat, x => Nat.add(Nat.mul(b, c), x), Nat.mul(Nat.mul(p, b), c),
        Nat.mul(p, Nat.mul(b, c)), mul_assoc(p, b, c))

def commute_factor(+a: Nat, +b: Nat, +c: Nat) ->
    {Nat.mul(Nat.mul(a, b), c) == Nat.mul(b, Nat.mul(c, a)) : Nat}:
  %N.mul_comm(b, a) : {Nat.mul(_, c) == Nat.mul(b, Nat.mul(c, a)) : Nat}
  %N.mul_comm(a, c) : {Nat.mul(Nat.mul(b, a), c) == Nat.mul(b, _) : Nat}
  mul_assoc(b, a, c)

def reweight_pair(+p: Nat, +q: Nat, +da: Nat, +db: Nat, +dc: Nat) ->
    {Nat.add(Nat.mul(Nat.mul(db, dc), p), Nat.mul(Nat.mul(da, dc), q)) ==
     Nat.mul(dc, Nat.add(Nat.mul(p, db), Nat.mul(q, da))) : Nat}:
  %Equal.sym(Nat, Nat.mul(Nat.mul(db, dc), p), Nat.mul(dc, Nat.mul(p, db)),
      commute_factor(db, dc, p)) :
    {Nat.add(_, Nat.mul(Nat.mul(da, dc), q)) == Nat.mul(dc, Nat.add(Nat.mul(p, db), Nat.mul(q, da))) : Nat}
  %Equal.sym(Nat, Nat.mul(Nat.mul(da, dc), q), Nat.mul(dc, Nat.mul(q, da)),
      commute_factor(da, dc, q)) :
    {Nat.add(Nat.mul(dc, Nat.mul(p, db)), _) == Nat.mul(dc, Nat.add(Nat.mul(p, db), Nat.mul(q, da))) : Nat}
  Equal.sym(Nat, Nat.mul(dc, Nat.add(Nat.mul(p, db), Nat.mul(q, da))),
    Nat.add(Nat.mul(dc, Nat.mul(p, db)), Nat.mul(dc, Nat.mul(q, da))),
    mul_distrib_right(dc, Nat.mul(p, db), Nat.mul(q, da)))
