import Base
import ../highest-support-162/order.bend as O
import ./map.bend as P
import ./numbers.bend as N

# Facts about True and False, and about spots.

def Yes(b: Bool) -> Type:
  {b == True{} : Bool}

def No(b: Bool) -> Type:
  {b == False{} : Bool}

def and_left(a: Bool, -b: Bool, both: Yes(a && b)) -> Yes(a):
  match a:
    case True{}:
      {==}
    case False{}:
      both

def and_right(a: Bool, -b: Bool, both: Yes(a && b)) -> Yes(b):
  match a:
    case True{}:
      both
    case False{}:
      Empty.absurd(Yes(b), O.false_not_true(both))

def and_both(-a: Bool, -b: Bool, left: Yes(a), right: Yes(b)) -> Yes(a && b):
  %Equal.sym(Bool, a, True{}, left) : Yes(_ && b)
  right

def or_left(-a: Bool, -b: Bool, left: Yes(a)) -> Yes(a || b):
  %Equal.sym(Bool, a, True{}, left) : Yes(_ || b)
  {==}

def or_right(a: Bool, -b: Bool, right: Yes(b)) -> Yes(a || b):
  match a:
    case True{}:
      {==}
    case False{}:
      right

def or_either(a: Bool, -b: Bool, some: Yes(a || b)) -> Or(Yes(a), Yes(b)):
  match a:
    case True{}:
      Inl{{==}}
    case False{}:
      Inr{some}

def not_yes(b: Bool, no: Yes(Bool.not(b))) -> No(b):
  match b:
    case True{}:
      Empty.absurd(No(True{}), O.false_not_true(no))
    case False{}:
      {==}

def no_yes(-b: Bool, no: No(b)) -> Yes(Bool.not(b)):
  %Equal.sym(Bool, b, False{}, no) : Yes(Bool.not(_))
  {==}

def three(-a: Bool, -b: Bool, e: {a == b : Bool}) -> Pair({a == b : Bool}, Pair({a == b : Bool}, {a == b : Bool})):
  %e : Pair({a == _ : Bool}, Pair({a == _ : Bool}, {a == _ : Bool}))
  ({==}, ({==}, {==}))

# Either answer, with the proof of it.
def either(b: Bool) -> Or(Yes(b), No(b)):
  match b:
    case True{}:
      Inl{{==}}
    case False{}:
      Inr{{==}}

# Two answers that are True together are equal.
def agree(a: Bool, b: Bool, ab: Yes(a) -> Yes(b), ba: Yes(b) -> Yes(a)) -> {a == b : Bool}:
  match a b:
    case True{} True{}:
      {==}
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, O.false_not_true(ab({==})))
    case False{} True{}:
      Empty.absurd({False{} == True{} : Bool}, O.false_not_true(ba({==})))
    case False{} False{}:
      {==}

# ---------------- Spots ----------------

def spot_eq(-x: Nat, -z: Nat, -u: Nat, -v: Nat, xu: {x == u : Nat}, zv: {z == v : Nat}) ->
    {P.Spot{x, z} == P.Spot{u, v} : P.Spot}:
  %xu : {P.Spot{x, z} == P.Spot{_, v} : P.Spot}
  %zv : {P.Spot{x, z} == P.Spot{x, _} : P.Spot}
  {==}

def same_spot.at(+x: Nat, +z: Nat, +u: Nat, +v: Nat, both: Pair(Yes(Nat.is_eq(x, u) && Nat.is_eq(z, v)), Yes(Nat.is_eq(x, u) && Nat.is_eq(z, v)))) ->
    {P.Spot{x, z} == P.Spot{u, v} : P.Spot}:
  (one, other) = both
  spot_eq(x, z, u, v, N.eq_same(x, u, and_left(Nat.is_eq(x, u), Nat.is_eq(z, v), one)),
    N.eq_same(z, v, and_right(Nat.is_eq(x, u), Nat.is_eq(z, v), other)))

def same_spot(a: P.Spot, b: P.Spot, yes: Yes(P.same_spot(a, b))) -> {a == b : P.Spot}:
  match a b:
    case P.Spot{+x, +z} P.Spot{+u, +v}:
      same_spot.at(x, z, u, v, N.two(Bool, Nat.is_eq(x, u) && Nat.is_eq(z, v), True{}, yes))

def spot_same(s: P.Spot) -> Yes(P.same_spot(s, s)):
  match s:
    case P.Spot{x, z}:
      and_both(Nat.is_eq(x, x), Nat.is_eq(z, z), N.eq_refl(x), N.eq_refl(z))

def spots_same(+a: P.Spot, -b: P.Spot, e: {a == b : P.Spot}) -> Yes(P.same_spot(a, b)):
  %e : Yes(P.same_spot(a, _))
  spot_same(a)

# There and back again.
def home(s: P.Spot, side: P.Side, in: Yes(P.inside(s, side))) -> {P.next(P.next(s, side), P.opposite(side)) == s : P.Spot}:
  match s side:
    case P.Spot{x, +z} P.East{}:
      spot_eq(Nat.sub(x, 0n), z, x, z, O.sub_zero(x), {==})
    case P.Spot{+x, z} P.South{}:
      spot_eq(x, Nat.sub(z, 0n), x, z, {==}, O.sub_zero(z))
    case P.Spot{0n, z} P.West{}:
      Empty.absurd({P.next(P.next(P.Spot{0n, z}, P.West{}), P.East{}) == P.Spot{0n, z} : P.Spot}, O.false_not_true(in))
    case P.Spot{1n+x, +z} P.West{}:
      spot_eq(1n+Nat.sub(x, 0n), z, 1n+x, z, Equal.cong(Nat, Nat, a => 1n+a, Nat.sub(x, 0n), x, O.sub_zero(x)), {==})
    case P.Spot{x, 0n} P.North{}:
      Empty.absurd({P.next(P.next(P.Spot{x, 0n}, P.North{}), P.South{}) == P.Spot{x, 0n} : P.Spot}, O.false_not_true(in))
    case P.Spot{+x, 1n+z} P.North{}:
      spot_eq(x, 1n+Nat.sub(z, 0n), x, 1n+z, {==}, Equal.cong(Nat, Nat, a => 1n+a, Nat.sub(z, 0n), z, O.sub_zero(z)))

def inside_back(s: P.Spot, side: P.Side) -> Yes(P.inside(P.next(s, side), P.opposite(side))):
  match s side:
    case P.Spot{_, _} P.East{}:
      {==}
    case P.Spot{_, _} P.South{}:
      {==}
    case P.Spot{_, _} P.West{}:
      {==}
    case P.Spot{_, _} P.North{}:
      {==}

def opposite_twice(side: P.Side) -> {P.opposite(P.opposite(side)) == side : P.Side}:
  match side:
    case P.East{}:
      {==}
    case P.South{}:
      {==}
    case P.West{}:
      {==}
    case P.North{}:
      {==}

# ---------------- Several at once ----------------

def And4(-a: Bool, -b: Bool, -c: Bool, -d: Bool) -> Type:
  Pair(Yes(a), Pair(Yes(b), Pair(Yes(c), Yes(d))))

def and4(a: Bool, b: Bool, c: Bool, d: Bool, all: Yes(a && b && c && d)) -> And4(a, b, c, d):
  match a b c d:
    case True{} True{} True{} True{}:
      ({==}, ({==}, ({==}, {==})))
    case True{} True{} True{} False{}:
      Empty.absurd(And4(True{}, True{}, True{}, False{}), O.false_not_true(all))
    case True{} True{} False{} d:
      Empty.absurd(And4(True{}, True{}, False{}, d), O.false_not_true(all))
    case True{} False{} c d:
      Empty.absurd(And4(True{}, False{}, c, d), O.false_not_true(all))
    case False{} b c d:
      Empty.absurd(And4(False{}, b, c, d), O.false_not_true(all))
