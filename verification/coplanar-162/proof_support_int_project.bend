import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_projection_reference.bend as P
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as J

def signed_cong(-p: Nat, -n: Nat, -q: Nat, -m: Nat, h: {p == q : Nat}, t: {n == m : Nat}) ->
    {T.Signed{p, n} == T.Signed{q, m} : T.Signed}:
  %h : {T.Signed{p, n} == T.Signed{_, m} : T.Signed}
  %t : {T.Signed{p, n} == T.Signed{p, _} : T.Signed}
  {==}

def frac_cong(-p: Nat, -n: Nat, -q: Nat, -m: Nat, -d: Nat, h: {p == q : Nat}, t: {n == m : Nat}) ->
    {T.Frac{p, n, d} == T.Frac{q, m, d} : T.Rat}:
  %h : {T.Frac{p, n, d} == T.Frac{_, m, d} : T.Rat}
  %t : {T.Frac{p, n, d} == T.Frac{p, _, d} : T.Rat}
  {==}

def mul_one(+v: Nat) -> {Nat.mul(v, 1n) == v : Nat}:
  Equal.trans(Nat, Nat.mul(v, 1n), Nat.add(v, 0n), v, N.mul_comm(v, 1n), N.add_zero(v))

def plus_units(+p: Nat, +q: Nat) -> {Nat.add(Nat.mul(p, 1n), Nat.mul(q, 1n)) == Nat.add(p, q) : Nat}:
  %Equal.sym(Nat, Nat.mul(p, 1n), p, mul_one(p)) : {Nat.add(_, Nat.mul(q, 1n)) == Nat.add(p, q) : Nat}
  %Equal.sym(Nat, Nat.mul(q, 1n), q, mul_one(q)) : {Nat.add(p, _) == Nat.add(p, q) : Nat}
  {==}

def plus_signed(a: T.Signed, b: T.Signed) -> T.Signed:
  T.Signed{p, n} = a
  T.Signed{q, m} = b
  T.Signed{Nat.add(p, q), Nat.add(n, m)}

def plus_of_ints(a: T.Signed, b: T.Signed) ->
    {A.plus(A.of_signed(a), A.of_signed(b)) == A.of_signed(plus_signed(a, b)) : T.Rat}:
  T.Signed{p, n} = a
  T.Signed{q, m} = b
  frac_cong(Nat.add(Nat.mul(p, 1n), Nat.mul(q, 1n)), Nat.add(Nat.mul(n, 1n), Nat.mul(m, 1n)),
    Nat.add(p, q), Nat.add(n, m), 0n, plus_units(p, q), plus_units(n, m))

def factor_credit(+p: Nat, n: Nat, +f: Nat) ->
    {Nat.add(Nat.mul(p, f), Nat.mul(n, 0n)) == Nat.add(Nat.mul(f, p), 0n) : Nat}:
  %Equal.sym(Nat, Nat.mul(n, 0n), 0n, N.mul_zero(n)) :
    {Nat.add(Nat.mul(p, f), _) == Nat.add(Nat.mul(f, p), 0n) : Nat}
  Equal.cong(Nat, Nat, x => Nat.add(x, 0n), Nat.mul(p, f), Nat.mul(f, p), N.mul_comm(p, f))

def factor_debit(p: Nat, +n: Nat, +f: Nat) -> {Nat.add(Nat.mul(p, 0n), Nat.mul(n, f)) == Nat.mul(f, n) : Nat}:
  %Equal.sym(Nat, Nat.mul(p, 0n), 0n, N.mul_zero(p)) : {Nat.add(_, Nat.mul(n, f)) == Nat.mul(f, n) : Nat}
  N.mul_comm(n, f)

def scale_of_int(z: T.Signed, +f: Nat) ->
    {A.times(A.of_signed(z), A.nat(f)) == A.of_signed(P.scaled_offset(z, f, 0n)) : T.Rat}:
  T.Signed{+p, +n} = z
  frac_cong(Nat.add(Nat.mul(p, f), Nat.mul(n, 0n)), Nat.add(Nat.mul(p, 0n), Nat.mul(n, f)),
    Nat.add(Nat.mul(f, p), 0n), Nat.mul(f, n), 0n, factor_credit(p, n, f), factor_debit(p, n, f))

def is_signed(z: T.Signed, -r: T.Rat, same: {r == A.of_signed(z) : T.Rat}) -> R.SignedValue(z, r):
  %Equal.sym(T.Rat, r, A.of_signed(z), same) : R.SignedValue(z, _)
  J.signed_embedding(z)

def scaled_value(+z: T.Signed, +f: Nat) -> R.SignedValue(P.scaled_offset(z, f, 0n), A.times(A.of_signed(z), A.nat(f))):
  is_signed(P.scaled_offset(z, f, 0n), A.times(A.of_signed(z), A.nat(f)), scale_of_int(z, f))

def offset_amount(z: T.Signed, +f: Nat, -k: Nat) ->
    {plus_signed(P.scaled_offset(z, f, 0n), T.Signed{k, 0n}) == P.scaled_offset(z, f, k) : T.Signed}:
  T.Signed{p, n} = z
  signed_cong(Nat.add(Nat.add(Nat.mul(f, p), 0n), k), Nat.add(Nat.mul(f, n), 0n),
    Nat.add(Nat.mul(f, p), k), Nat.mul(f, n),
    Equal.cong(Nat, Nat, x => Nat.add(x, k), Nat.add(Nat.mul(f, p), 0n), Nat.mul(f, p), N.add_zero(Nat.mul(f, p))),
    N.add_zero(Nat.mul(f, n)))

def shifted_scale(+z: T.Signed, +f: Nat, +k: Nat) ->
    {A.plus(A.times(A.of_signed(z), A.nat(f)), A.nat(k)) == A.of_signed(P.scaled_offset(z, f, k)) : T.Rat}:
  %Equal.sym(T.Rat, A.times(A.of_signed(z), A.nat(f)), A.of_signed(P.scaled_offset(z, f, 0n)),
      scale_of_int(z, f)) : {A.plus(_, A.nat(k)) == A.of_signed(P.scaled_offset(z, f, k)) : T.Rat}
  %offset_amount(z, f, k) :
    {A.plus(A.of_signed(P.scaled_offset(z, f, 0n)), A.nat(k)) == A.of_signed(_) : T.Rat}
  plus_of_ints(P.scaled_offset(z, f, 0n), T.Signed{k, 0n})

def shifted_value(+z: T.Signed, +f: Nat, +k: Nat) ->
    R.SignedValue(P.scaled_offset(z, f, k), A.plus(A.times(A.of_signed(z), A.nat(f)), A.nat(k))):
  is_signed(P.scaled_offset(z, f, k), A.plus(A.times(A.of_signed(z), A.nat(f)), A.nat(k)), shifted_scale(z, f, k))

def doubled_matches(+c: Nat) -> {Nat.double(c) == Nat.add(c, c) : Nat}:
  match c:
    case 0n:
      {==}
    case 1n+p:
      %Equal.sym(Nat, Nat.add(p, 1n+p), 1n+Nat.add(p, p), N.add_succ(p, p)) :
        {2n+Nat.double(p) == 1n+_ : Nat}
      Equal.cong(Nat, Nat, x => 2n+x, Nat.double(p), Nat.add(p, p), doubled_matches(p))
