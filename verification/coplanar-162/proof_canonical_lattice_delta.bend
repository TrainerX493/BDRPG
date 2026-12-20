import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_projection_reference.bend as P
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order_nat.bend as H
import ./proof_support_int_project.bend as Z
import ./proof_canonical_integer.bend as K
import ./proof_canonical_classify.bend as C
import ./proof_canonical_pair_basis.bend as E

def Left(a: T.Signed, b: T.Signed) -> Nat:
  T.Signed{p, _} = a
  T.Signed{_, v} = b
  Nat.add(v, p)

def Right(a: T.Signed, b: T.Signed) -> Nat:
  T.Signed{_, n} = a
  T.Signed{u, _} = b
  Nat.add(u, n)

def lattice_delta(a: T.Signed, b: T.Signed, +p: Nat, +n: Nat,
    yes: {A.eq(E.delta(a, b), K.integral(p, n)) == True{} : Bool}) ->
    {Nat.add(Right(a, b), n) == Nat.add(Left(a, b), p) : Nat}:
  T.Signed{+ap, +an} = a
  T.Signed{+bp, +bn} = b
  +x = Nat.add(bp, an)
  +y = Nat.add(bn, ap)
  +old = A.eq(A.minus(K.integral(bp, bn), K.integral(ap, an)), K.integral(p, n))
  +new = A.eq(K.integral(x, y), K.integral(p, n))
  N.eq_sound(Nat.add(x, n), Nat.add(y, p),
    Equal.trans(Bool, Nat.is_eq(Nat.add(x, n), Nat.add(y, p)), new, True{},
      Equal.sym(Bool, new, Nat.is_eq(Nat.add(x, n), Nat.add(y, p)), K.equal(x, y, p, n)),
      Equal.trans(Bool, new, old, True{},
        Equal.cong(T.Rat, Bool, r => A.eq(r, K.integral(p, n)), K.integral(x, y),
          A.minus(K.integral(bp, bn), K.integral(ap, an)),
          Equal.sym(T.Rat, A.minus(K.integral(bp, bn), K.integral(ap, an)), K.integral(x, y), K.shape_minus(bp, bn, ap, an))), yes)))

def nat_cmp_self(n: Nat) -> {Nat.cmp(n, n) == EQ{} : Cmp}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      nat_cmp_self(p)

def nat_cmp_next(n: Nat) -> {Nat.cmp(n, 1n+n) == LT{} : Cmp}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      nat_cmp_next(p)

def nat_cmp_prior(n: Nat) -> {Nat.cmp(1n+n, n) == GT{} : Cmp}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      nat_cmp_prior(p)

def cmp_lattice(a: T.Signed, b: T.Signed) ->
    {A.cmp(A.of_signed(a), A.of_signed(b)) == Nat.cmp(Left(a, b), Right(a, b)) : Cmp}:
  T.Signed{+p, +n} = a
  T.Signed{+u, +v} = b
  %N.add_comm(p, v) : {A.cmp(K.integral(p, n), K.integral(u, v)) == Nat.cmp(_, Nat.add(u, n)) : Cmp}
  %N.add_comm(n, u) : {A.cmp(K.integral(p, n), K.integral(u, v)) == Nat.cmp(Nat.add(p, v), _) : Cmp}
  K.compare(p, n, u, v)

def lattice_cmp_zero(+x: Nat, +y: Nat, yes: {Nat.add(y, 0n) == Nat.add(x, 0n) : Nat}) ->
    {Nat.cmp(x, y) == EQ{} : Cmp}:
  %N.add_zero(y) : {Nat.cmp(x, _) == EQ{} : Cmp}
  %Equal.sym(Nat, Nat.add(y, 0n), Nat.add(x, 0n), yes) : {Nat.cmp(x, _) == EQ{} : Cmp}
  %Equal.sym(Nat, Nat.add(x, 0n), x, N.add_zero(x)) : {Nat.cmp(x, _) == EQ{} : Cmp}
  nat_cmp_self(x)

def lattice_cmp_east(+x: Nat, +y: Nat, yes: {Nat.add(y, 0n) == Nat.add(x, 1n) : Nat}) ->
    {Nat.cmp(x, y) == LT{} : Cmp}:
  %N.add_zero(y) : {Nat.cmp(x, _) == LT{} : Cmp}
  %Equal.sym(Nat, Nat.add(y, 0n), Nat.add(x, 1n), yes) : {Nat.cmp(x, _) == LT{} : Cmp}
  %C.increment(x) : {Nat.cmp(x, _) == LT{} : Cmp}
  nat_cmp_next(x)

def lattice_cmp_west(+x: Nat, +y: Nat, yes: {Nat.add(y, 1n) == Nat.add(x, 0n) : Nat}) ->
    {Nat.cmp(x, y) == GT{} : Cmp}:
  %N.add_zero(x) : {Nat.cmp(_, y) == GT{} : Cmp}
  %yes : {Nat.cmp(_, y) == GT{} : Cmp}
  %C.increment(y) : {Nat.cmp(_, y) == GT{} : Cmp}
  nat_cmp_prior(y)

def from_zero(+a: T.Signed, +b: T.Signed, yes: {A.eq(E.delta(a, b), A.nat(0n)) == True{} : Bool}) ->
    {A.cmp(A.of_signed(a), A.of_signed(b)) == EQ{} : Cmp}:
  %Equal.sym(Cmp, A.cmp(A.of_signed(a), A.of_signed(b)), Nat.cmp(Left(a, b), Right(a, b)), cmp_lattice(a, b)) :
    {_ == EQ{} : Cmp}
  lattice_cmp_zero(Left(a, b), Right(a, b), lattice_delta(a, b, 0n, 0n, yes))

def from_east(+a: T.Signed, +b: T.Signed, yes: {A.eq(E.delta(a, b), A.nat(1n)) == True{} : Bool}) ->
    {A.cmp(A.of_signed(a), A.of_signed(b)) == LT{} : Cmp}:
  %Equal.sym(Cmp, A.cmp(A.of_signed(a), A.of_signed(b)), Nat.cmp(Left(a, b), Right(a, b)), cmp_lattice(a, b)) :
    {_ == LT{} : Cmp}
  lattice_cmp_east(Left(a, b), Right(a, b), lattice_delta(a, b, 1n, 0n, yes))

def from_west(+a: T.Signed, +b: T.Signed, yes: {A.eq(E.delta(a, b), A.negative(A.nat(1n))) == True{} : Bool}) ->
    {A.cmp(A.of_signed(a), A.of_signed(b)) == GT{} : Cmp}:
  %Equal.sym(Cmp, A.cmp(A.of_signed(a), A.of_signed(b)), Nat.cmp(Left(a, b), Right(a, b)), cmp_lattice(a, b)) :
    {_ == GT{} : Cmp}
  lattice_cmp_west(Left(a, b), Right(a, b), lattice_delta(a, b, 0n, 1n, yes))

def left_scaled(+a: Nat, +b: Nat, +f: Nat, +k: Nat) ->
    {Nat.add(Nat.add(Nat.mul(f, a), k), Nat.mul(f, b)) == Nat.add(k, Nat.mul(f, Nat.add(a, b))) : Nat}:
  %N.add_comm(k, Nat.mul(f, a)) :
    {Nat.add(_, Nat.mul(f, b)) == Nat.add(k, Nat.mul(f, Nat.add(a, b))) : Nat}
  %Equal.sym(Nat, Nat.mul(f, Nat.add(a, b)), Nat.add(Nat.mul(f, a), Nat.mul(f, b)), M.mul_distrib_right(f, a, b)) :
    {Nat.add(Nat.add(k, Nat.mul(f, a)), Nat.mul(f, b)) == Nat.add(k, _) : Nat}
  N.add_assoc(k, Nat.mul(f, a), Nat.mul(f, b))

def right_scaled(+a: Nat, +b: Nat, +f: Nat, +k: Nat) ->
    {Nat.add(Nat.mul(f, a), Nat.add(Nat.mul(f, b), k)) == Nat.add(k, Nat.mul(f, Nat.add(a, b))) : Nat}:
  %Equal.sym(Nat, Nat.add(Nat.mul(f, b), k), Nat.add(k, Nat.mul(f, b)), N.add_comm(Nat.mul(f, b), k)) :
    {Nat.add(Nat.mul(f, a), _) == Nat.add(k, Nat.mul(f, Nat.add(a, b))) : Nat}
  %Equal.sym(Nat, Nat.mul(f, Nat.add(a, b)), Nat.add(Nat.mul(f, a), Nat.mul(f, b)), M.mul_distrib_right(f, a, b)) :
    {Nat.add(Nat.mul(f, a), Nat.add(k, Nat.mul(f, b))) == Nat.add(k, _) : Nat}
  N.swap_first(Nat.mul(f, a), k, Nat.mul(f, b))

def order_scaled(+p: Nat, +n: Nat, +u: Nat, +v: Nat, +f: Nat, +k: Nat) ->
    {Nat.cmp(Nat.add(Nat.add(Nat.mul(1n+f, p), k), Nat.mul(1n+f, v)),
             Nat.add(Nat.mul(1n+f, n), Nat.add(Nat.mul(1n+f, u), k))) ==
       Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}:
  %Equal.sym(Nat, Nat.add(Nat.add(Nat.mul(1n+f, p), k), Nat.mul(1n+f, v)),
     Nat.add(k, Nat.mul(1n+f, Nat.add(p, v))), left_scaled(p, v, 1n+f, k)) :
    {Nat.cmp(_, Nat.add(Nat.mul(1n+f, n), Nat.add(Nat.mul(1n+f, u), k))) == Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}
  %Equal.sym(Nat, Nat.add(Nat.mul(1n+f, n), Nat.add(Nat.mul(1n+f, u), k)),
     Nat.add(k, Nat.mul(1n+f, Nat.add(n, u))), right_scaled(n, u, 1n+f, k)) :
    {Nat.cmp(Nat.add(k, Nat.mul(1n+f, Nat.add(p, v))), _) == Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}
  %Equal.sym(Cmp, Nat.cmp(Nat.add(k, Nat.mul(1n+f, Nat.add(p, v))), Nat.add(k, Nat.mul(1n+f, Nat.add(n, u)))),
    Nat.cmp(Nat.mul(1n+f, Nat.add(p, v)), Nat.mul(1n+f, Nat.add(n, u))),
    H.cancel_cmp(k, Nat.mul(1n+f, Nat.add(p, v)), Nat.mul(1n+f, Nat.add(n, u)))) : {_ == Nat.cmp(Nat.add(p, v), Nat.add(n, u)) : Cmp}
  H.cmp_scale_left(Nat.add(p, v), Nat.add(n, u), f)

def scaled_cmp(a: T.Signed, b: T.Signed, +f: Nat, +k: Nat) ->
    {A.cmp(A.of_signed(P.scaled_offset(a, 1n+f, k)), A.of_signed(P.scaled_offset(b, 1n+f, k))) ==
     A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}:
  T.Signed{+p, +n} = a
  T.Signed{+u, +v} = b
  %Equal.sym(Cmp, A.cmp(K.integral(Nat.add(Nat.mul(1n+f, p), k), Nat.mul(1n+f, n)),
                       K.integral(Nat.add(Nat.mul(1n+f, u), k), Nat.mul(1n+f, v))),
     Nat.cmp(Nat.add(Nat.add(Nat.mul(1n+f, p), k), Nat.mul(1n+f, v)),
             Nat.add(Nat.mul(1n+f, n), Nat.add(Nat.mul(1n+f, u), k))),
     K.compare(Nat.add(Nat.mul(1n+f, p), k), Nat.mul(1n+f, n),
               Nat.add(Nat.mul(1n+f, u), k), Nat.mul(1n+f, v))) :
     {_ == A.cmp(K.integral(p, n), K.integral(u, v)) : Cmp}
  %Equal.sym(Cmp, A.cmp(K.integral(p, n), K.integral(u, v)), Nat.cmp(Nat.add(p, v), Nat.add(n, u)), K.compare(p, n, u, v)) :
     {Nat.cmp(Nat.add(Nat.add(Nat.mul(1n+f, p), k), Nat.mul(1n+f, v)),
             Nat.add(Nat.mul(1n+f, n), Nat.add(Nat.mul(1n+f, u), k))) == _ : Cmp}
  order_scaled(p, n, u, v, f, k)
