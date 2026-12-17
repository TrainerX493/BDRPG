import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./proof_support_nat.bend as N
import ./proof_support_order_nat.bend as H
import ./proof_canonical_integer.bend as K
import ./proof_canonical_magnitude.bend as M

# Every pair of natural credits/debits has a common base and a single
# nonnegative remaining magnitude; a strict side has a successor gap.
def split_nat(x: Nat, y: Nat, -P: Nat -> Nat -> Type,
    equal: @base:Nat -> P(base, base),
    high: @base:Nat -> @gap:Nat -> P(Nat.add(base, 1n+gap), base),
    low: @base:Nat -> @gap:Nat -> P(base, Nat.add(base, 1n+gap))) -> P(x, y):
  match x y:
    case 0n 0n:
      equal(0n)
    case 0n 1n+k:
      low(0n, k)
    case 1n+k 0n:
      high(0n, k)
    case 1n+a 1n+b:
      split_nat(a, b, p => q => P(1n+p, 1n+q),
        base => equal(1n+base), base => gap => high(1n+base, gap), base => gap => low(1n+base, gap))

def AxisFacts(-sep: T.Rat, -difference: T.Rat) -> Type:
  Exists(Nat, magnitude => Exists(Nat, base =>
    Pair({sep == K.pos(base, magnitude) : T.Rat},
      Pair({A.eq(difference, A.nat(0n)) == Nat.is_eq(magnitude, 0n) : Bool},
           {I.one_step(difference) == Nat.is_eq(magnitude, 1n) : Bool}))))

def RawFacts(-p: Nat, -n: Nat) -> Type:
  AxisFacts(A.maximum(K.integral(p, n), K.integral(n, p)), K.integral(n, p))

def equal_raw(+base: Nat) -> RawFacts(base, base):
  %N.add_zero(base) : AxisFacts(A.maximum(K.integral(_, base), K.integral(base, _)), K.integral(base, _))
  (0n, (base, (M.max_pos_first(base, 0n), (M.neg_zero(base, 0n), M.neg_step(base, 0n)))))

def high_raw(+base: Nat, +d: Nat) -> RawFacts(Nat.add(base, 1n+d), base):
  +g = Nat.add(1n, d)
  (g, (base, (M.max_pos_first(base, g), (M.neg_zero(base, g), M.neg_step(base, g)))))

def low_raw(+base: Nat, +d: Nat) -> RawFacts(base, Nat.add(base, 1n+d)):
  +g = Nat.add(1n, d)
  (g, (base, (M.max_pos_last(base, g), (M.pos_zero(base, g), M.pos_step(base, g)))))

def magnitude_for_raw(p: Nat, n: Nat) -> RawFacts(p, n):
  split_nat(p, n, x => y => RawFacts(x, y),
    x => equal_raw(x), x => d => high_raw(x, d), x => d => low_raw(x, d))

def reverse_delta(+p: Nat, +n: Nat, +q: Nat, +m: Nat) ->
    {A.minus(K.integral(q, m), K.integral(p, n)) == K.integral(Nat.add(n, q), Nat.add(p, m)) : T.Rat}:
  %N.add_comm(q, n) : {A.minus(K.integral(q, m), K.integral(p, n)) == K.integral(_, Nat.add(p, m)) : T.Rat}
  %N.add_comm(m, p) : {A.minus(K.integral(q, m), K.integral(p, n)) == K.integral(Nat.add(q, n), _) : T.Rat}
  K.shape_minus(q, m, p, n)

def axis_facts(a: T.Signed, b: T.Signed) ->
    AxisFacts(S.separation(A.of_signed(a), A.of_signed(b)), A.minus(A.of_signed(b), A.of_signed(a))):
  T.Signed{+p, +n} = a
  T.Signed{+q, +m} = b
  +positive = K.integral(Nat.add(p, m), Nat.add(n, q))
  +negative = K.integral(Nat.add(n, q), Nat.add(p, m))
  %Equal.sym(T.Rat, A.minus(K.integral(p, n), K.integral(q, m)), positive, K.shape_minus(p, n, q, m)) :
    AxisFacts(A.maximum(_, A.minus(K.integral(q, m), K.integral(p, n))), A.minus(K.integral(q, m), K.integral(p, n)))
  %Equal.sym(T.Rat, A.minus(K.integral(q, m), K.integral(p, n)), negative, reverse_delta(p, n, q, m)) :
    AxisFacts(A.maximum(positive, _), _)
  magnitude_for_raw(Nat.add(p, m), Nat.add(n, q))

def sum_magnitude(+a: Nat, +b: Nat, +g: Nat, +h: Nat) ->
    {A.eq(A.plus(K.pos(a, g), K.pos(b, h)), A.nat(1n)) == Nat.is_eq(Nat.add(g, h), 1n) : Bool}:
  %Equal.sym(T.Rat, A.plus(K.pos(a, g), K.pos(b, h)),
      K.integral(Nat.add(Nat.add(a, g), Nat.add(b, h)), Nat.add(a, b)),
      K.shape_plus(Nat.add(a, g), a, Nat.add(b, h), b)) :
    {A.eq(_, A.nat(1n)) == Nat.is_eq(Nat.add(g, h), 1n) : Bool}
  %Equal.sym(Nat, Nat.add(Nat.add(a, g), Nat.add(b, h)), Nat.add(Nat.add(a, b), Nat.add(g, h)),
      H.move_left(a, g, b, h)) :
    {A.eq(K.integral(_, Nat.add(a, b)), A.nat(1n)) == Nat.is_eq(Nat.add(g, h), 1n) : Bool}
  Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(K.pos(Nat.add(a, b), Nat.add(g, h)), A.nat(1n)),
    Nat.cmp(Nat.add(g, h), 1n), K.pos_cmp_nat(Nat.add(a, b), Nat.add(g, h), 1n))

def and_true(b: Bool) -> {b && True{} == b : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

def sum_one(+g: Nat, h: Nat) ->
    {Nat.is_eq(Nat.add(g, h), 1n) ==
       ((Nat.is_eq(g, 1n) && Nat.is_eq(h, 0n)) || (Nat.is_eq(g, 0n) && Nat.is_eq(h, 1n))) : Bool}:
  match g h:
    case 0n _:
      {==}
    case 1n+x 0n:
      %Equal.sym(Nat, Nat.add(1n+x, 0n), 1n+x, N.add_zero(1n+x)) :
        {Nat.is_eq(_, 1n) == ((Nat.is_eq(1n+x, 1n) && True{}) || False{}) : Bool}
      %M.or_false(Nat.is_eq(1n+x, 1n) && True{}) :
        {Nat.is_eq(1n+x, 1n) == _ : Bool}
      Equal.sym(Bool, Nat.is_eq(1n+x, 1n) && True{}, Nat.is_eq(1n+x, 1n), and_true(Nat.is_eq(1n+x, 1n)))
    case 1n 1n+_:
      {==}
    case 2n+_ 1n+_:
      {==}

def CrossAdjoins(-sx: T.Rat, -sz: T.Rat, -dx: T.Rat, -dz: T.Rat) -> Type:
  {A.eq(A.plus(sx, sz), A.nat(1n)) ==
   ((I.one_step(dx) && A.eq(dz, A.nat(0n))) || (A.eq(dx, A.nat(0n)) && I.one_step(dz))) : Bool}

def compare_extracted(-sx: T.Rat, -sz: T.Rat, -dx: T.Rat, -dz: T.Rat, +gx: Nat, +gz: Nat, +bx: Nat, +bz: Nat,
    absx: {sx == K.pos(bx, gx) : T.Rat}, absz: {sz == K.pos(bz, gz) : T.Rat},
    zx: {A.eq(dx, A.nat(0n)) == Nat.is_eq(gx, 0n) : Bool},
    zz: {A.eq(dz, A.nat(0n)) == Nat.is_eq(gz, 0n) : Bool},
    ux: {I.one_step(dx) == Nat.is_eq(gx, 1n) : Bool}, uz: {I.one_step(dz) == Nat.is_eq(gz, 1n) : Bool}) ->
    CrossAdjoins(sx, sz, dx, dz):
  %Equal.sym(T.Rat, sx, K.pos(bx, gx), absx) :
    {A.eq(A.plus(_, sz), A.nat(1n)) == ((I.one_step(dx) && A.eq(dz, A.nat(0n))) ||
       (A.eq(dx, A.nat(0n)) && I.one_step(dz))) : Bool}
  %Equal.sym(T.Rat, sz, K.pos(bz, gz), absz) :
    {A.eq(A.plus(K.pos(bx, gx), _), A.nat(1n)) == ((I.one_step(dx) && A.eq(dz, A.nat(0n))) ||
       (A.eq(dx, A.nat(0n)) && I.one_step(dz))) : Bool}
  %Equal.sym(Bool, I.one_step(dx), Nat.is_eq(gx, 1n), ux) :
    {A.eq(A.plus(K.pos(bx, gx), K.pos(bz, gz)), A.nat(1n)) == ((_ && A.eq(dz, A.nat(0n))) ||
       (A.eq(dx, A.nat(0n)) && I.one_step(dz))) : Bool}
  %Equal.sym(Bool, A.eq(dz, A.nat(0n)), Nat.is_eq(gz, 0n), zz) :
    {A.eq(A.plus(K.pos(bx, gx), K.pos(bz, gz)), A.nat(1n)) == ((Nat.is_eq(gx, 1n) && _) ||
       (A.eq(dx, A.nat(0n)) && I.one_step(dz))) : Bool}
  %Equal.sym(Bool, A.eq(dx, A.nat(0n)), Nat.is_eq(gx, 0n), zx) :
    {A.eq(A.plus(K.pos(bx, gx), K.pos(bz, gz)), A.nat(1n)) == ((Nat.is_eq(gx, 1n) && Nat.is_eq(gz, 0n)) ||
       (_ && I.one_step(dz))) : Bool}
  %Equal.sym(Bool, I.one_step(dz), Nat.is_eq(gz, 1n), uz) :
    {A.eq(A.plus(K.pos(bx, gx), K.pos(bz, gz)), A.nat(1n)) == ((Nat.is_eq(gx, 1n) && Nat.is_eq(gz, 0n)) ||
       (Nat.is_eq(gx, 0n) && _)) : Bool}
  %Equal.sym(Bool, A.eq(A.plus(K.pos(bx, gx), K.pos(bz, gz)), A.nat(1n)), Nat.is_eq(Nat.add(gx, gz), 1n),
      sum_magnitude(bx, bz, gx, gz)) :
    {_ == ((Nat.is_eq(gx, 1n) && Nat.is_eq(gz, 0n)) || (Nat.is_eq(gx, 0n) && Nat.is_eq(gz, 1n))) : Bool}
  sum_one(gx, gz)

def compare_axes(-sx: T.Rat, -sz: T.Rat, -dx: T.Rat, -dz: T.Rat,
    x: AxisFacts(sx, dx), z: AxisFacts(sz, dz)) -> CrossAdjoins(sx, sz, dx, dz):
  (gx, (bx, (absx, (zx, ux)))) = x
  (gz, (bz, (absz, (zz, uz)))) = z
  compare_extracted(sx, sz, dx, dz, gx, gz, bx, bz, absx, absz, zx, zz, ux, uz)

def adjacency(p: T.RectPair) -> {S.adjacent_pair(p) == I.plain_pair(p) : Bool}:
  T.RectPair{_, T.FloorRow{a, +x, +z, h}, T.FloorRow{b, +u, +v, y}, _, _, _} = p
  -sx = S.separation(A.of_signed(x), A.of_signed(u))
  -sz = S.separation(A.of_signed(z), A.of_signed(v))
  -dx = A.minus(A.of_signed(u), A.of_signed(x))
  -dz = A.minus(A.of_signed(v), A.of_signed(z))
  Equal.cong(Bool, Bool, cardinal => Bool.not(A.tile_equal(a, b)) && A.eq(A.of_signed(h), A.of_signed(y)) && cardinal,
    A.eq(A.plus(sx, sz), A.nat(1n)),
    ((I.one_step(dx) && A.eq(dz, A.nat(0n))) || (A.eq(dx, A.nat(0n)) && I.one_step(dz))),
    compare_axes(sx, sz, dx, dz, axis_facts(x, u), axis_facts(z, v)))
