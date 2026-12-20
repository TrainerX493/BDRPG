import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as P
import ./proof_canonical_scan.bend as V

def reverse_cmp(c: Cmp) -> Cmp:
  match c:
    case LT{}:
      GT{}
    case EQ{}:
      EQ{}
    case GT{}:
      LT{}

def nat_reverse(a: Nat, b: Nat) -> {reverse_cmp(Nat.cmp(a, b)) == Nat.cmp(b, a) : Cmp}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+x 1n+y:
      nat_reverse(x, y)

def swap_mass(+p: Nat, +n: Nat, +u: Nat, +v: Nat) ->
    {reverse_cmp(Nat.cmp(Nat.add(p, v), Nat.add(n, u))) ==
     Nat.cmp(Nat.add(u, n), Nat.add(v, p)) : Cmp}:
  %N.add_comm(n, u) :
    {reverse_cmp(Nat.cmp(Nat.add(p, v), Nat.add(n, u))) == Nat.cmp(_, Nat.add(v, p)) : Cmp}
  %N.add_comm(p, v) :
    {reverse_cmp(Nat.cmp(Nat.add(p, v), Nat.add(n, u))) == Nat.cmp(Nat.add(n, u), _) : Cmp}
  nat_reverse(Nat.add(p, v), Nat.add(n, u))

def rat_reverse(a: T.Rat, b: T.Rat) -> {reverse_cmp(A.cmp(a, b)) == A.cmp(b, a) : Cmp}:
  T.Frac{p, n, da} = a
  T.Frac{u, v, db} = b
  +d = Nat.add(da, 1n)
  +e = Nat.add(db, 1n)
  swap_mass(Nat.mul(p, e), Nat.mul(n, e), Nat.mul(u, d), Nat.mul(v, d))

def eq_reversed(order: Cmp, yes: {Cmp.is_eq(order) == True{} : Bool}) ->
    {Cmp.is_eq(reverse_cmp(order)) == True{} : Bool}:
  match order:
    case EQ{}:
      {==}
    case LT{}:
      Empty.absurd({False{} == True{} : Bool}, N.false_not_true(yes))
    case GT{}:
      Empty.absurd({False{} == True{} : Bool}, N.false_not_true(yes))

def no_le_reversed(order: Cmp, no: {Cmp.is_le(order) == False{} : Bool}) ->
    {Cmp.is_le(reverse_cmp(order)) == True{} : Bool}:
  match order:
    case LT{}:
      Empty.absurd({False{} == True{} : Bool}, N.false_not_true(Equal.sym(Bool, True{}, False{}, no)))
    case EQ{}:
      Empty.absurd({True{} == True{} : Bool}, N.false_not_true(Equal.sym(Bool, True{}, False{}, no)))
    case GT{}:
      {==}

def eq_swap(+a: T.Rat, +b: T.Rat, yes: {A.eq(a, b) == True{} : Bool}) ->
    {A.eq(b, a) == True{} : Bool}:
  %rat_reverse(a, b) : {Cmp.is_eq(_) == True{} : Bool}
  eq_reversed(A.cmp(a, b), yes)

def same_swap(+a: T.Rat, +b: T.Rat, same: R.Same(a, b)) -> R.Same(b, a):
  P.eq_sound(b, a, eq_swap(a, b, P.eq_complete(a, b, same)))

def not_le_swapped(+a: T.Rat, +b: T.Rat, no: {A.le(a, b) == False{} : Bool}) ->
    {A.le(b, a) == True{} : Bool}:
  %rat_reverse(a, b) : {Cmp.is_le(_) == True{} : Bool}
  no_le_reversed(A.cmp(a, b), no)

def balanced_gap(c: R.SpecCrossSums, same: R.balanced(c)) -> R.nonnegative_gap(c):
  R.CrossSums{+left, +right} = c
  (0n, Equal.trans(Nat, Nat.add(left, 0n), left, right, N.add_zero(left), same))

def same_at_most(+a: T.Rat, +b: T.Rat, same: R.Same(a, b)) -> R.AtMost(a, b):
  balanced_gap(R.cleared_pair(a, b), same)

def order_refl(+a: T.Rat) -> R.AtMost(a, a):
  same_at_most(a, a, P.same_refl(a))

def direction_refl(+a: T.Rat, up: Bool) -> V.Direction(a, a, up):
  match up:
    case True{}:
      order_refl(a)
    case False{}:
      order_refl(a)

def oriented_case(+a: T.Rat, +b: T.Rat, up: Bool, same: {A.le(a, b) == up : Bool}) ->
    V.Direction(a, b, up):
  match up:
    case True{}:
      P.le_sound(a, b, same)
    case False{}:
      P.le_sound(b, a, not_le_swapped(a, b, same))

def ordered_endpoints(+a: T.Rat, +b: T.Rat) -> V.Direction(a, b, A.le(a, b)):
  oriented_case(a, b, A.le(a, b), {==})

def y_coordinate(p: T.Point) -> T.Rat:
  T.Point{_, y, _} = p
  y

def HeightSame(a: T.Point, b: T.Point) -> Type:
  R.Same(y_coordinate(b), y_coordinate(a))

def HorizontalAligned(a: T.Point, b: T.Point) -> Type:
  T.Point{x, _, z} = a
  T.Point{u, _, v} = b
  Or(R.Same(x, u), R.Same(z, v))

def false_flag_cross(+x: T.Rat, +z: T.Rat, +u: T.Rat, +v: T.Rat,
    neq: {A.eq(x, u) == False{} : Bool},
    aligned: Or(R.Same(x, u), R.Same(z, v))) -> R.Same(v, z):
  match aligned:
    case Inl{same_x}:
      Empty.absurd(R.Same(v, z),
        N.false_not_true(Equal.trans(Bool, False{}, A.eq(x, u), True{},
          Equal.sym(Bool, A.eq(x, u), False{}, neq), P.eq_complete(x, u, same_x))))
    case Inr{same_z}:
      same_swap(z, v, same_z)

def cross_flag(flag: Bool, +x: T.Rat, -y: T.Rat, +z: T.Rat, +u: T.Rat, -w: T.Rat, +v: T.Rat,
    eq: {A.eq(x, u) == flag : Bool}, aligned: Or(R.Same(x, u), R.Same(z, v))) ->
    R.Same(O.across(Bool.pick(O.Axis, flag, O.AlongZ{}, O.AlongX{}), T.Point{u, w, v}),
           O.across(Bool.pick(O.Axis, flag, O.AlongZ{}, O.AlongX{}), T.Point{x, y, z})):
  match flag:
    case True{}:
      same_swap(x, u, P.eq_sound(x, u, eq))
    case False{}:
      false_flag_cross(x, z, u, v, eq, aligned)

def check_cross(+a: T.Point, +b: T.Point, aligned: HorizontalAligned(a, b)) ->
    R.Same(O.across(O.axis(a, b), b), O.across(O.axis(a, b), a)):
  T.Point{+x, y, z} = a
  T.Point{+u, w, v} = b
  cross_flag(A.eq(x, u), x, y, z, u, w, v, {==}, aligned)

def axis_straight(+a: T.Point, +b: T.Point, +k: O.Axis, heights: HeightSame(a, b),
    cross: R.Same(O.across(k, b), O.across(k, a))) ->
    {O.vertices([a, b], k, A.le(O.along(k, a), O.along(k, b)),
      y_coordinate(a), O.across(k, a), O.along(k, a)) == True{} : Bool}:
  T.Point{_, _, _} = a
  T.Point{_, _, _} = b
  +first = O.along(k, a)
  +last = O.along(k, b)
  +up = A.le(first, last)
  +h = y_coordinate(a)
  +other = O.across(k, a)
  V.scan_complete([a, b], k, up, h, other, first,
    (P.same_refl(h), (P.same_refl(other), (direction_refl(first, up),
      (heights, (cross, (ordered_endpoints(first, last), Unit{})))))))

def straight_order(+a: T.Point, +b: T.Point, heights: HeightSame(a, b), aligned: HorizontalAligned(a, b)) ->
    {O.order_on_centres(a, b, [a, b]) == True{} : Bool}:
  T.Point{_, _, _} = a
  axis_straight(a, b, O.axis(a, b), heights, check_cross(a, b, aligned))
