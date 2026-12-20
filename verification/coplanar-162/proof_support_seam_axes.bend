import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_inset_box.bend as B
import ./proof_support_closed_rectangle.bend as C
import ./proof_support_authored_edges.bend as F
import ./proof_support_order.bend as O
import ./proof_support_primitives.bend as Q
import ./proof_canonical_pair_basis.bend as E
import ./proof_canonical_lattice_delta.bend as D
import ./proof_canonical_geometry.bend as G

type Axis is Data:
  Axis{start: T.Signed, end: T.Signed, cell_predecessor: Nat}

def axis_a(axis: Axis) -> T.Signed:
  Axis{a, _, _} = axis
  a

def axis_b(axis: Axis) -> T.Signed:
  Axis{_, b, _} = axis
  b

def axis_cp(axis: Axis) -> Nat:
  Axis{_, _, cp} = axis
  cp

def a_low(axis: Axis) -> T.Rat:
  Axis{a, _, cp} = axis
  F.authored_low(a, Nat.add(cp, 1n))

def a_high(axis: Axis) -> T.Rat:
  Axis{a, _, cp} = axis
  F.authored_high(a, Nat.add(cp, 1n))

def b_low(axis: Axis) -> T.Rat:
  Axis{_, b, cp} = axis
  F.authored_low(b, Nat.add(cp, 1n))

def b_high(axis: Axis) -> T.Rat:
  Axis{_, b, cp} = axis
  F.authored_high(b, Nat.add(cp, 1n))

def middle(a: T.Signed, cp: Nat) -> T.Rat:
  I.middle(a, Nat.add(cp, 1n))

def outer_low(axis: Axis) -> T.Rat:
  Axis{a, b, +cp} = axis
  B.low_edge(middle(a, cp), middle(b, cp), Nat.add(cp, 1n))

def outer_high(axis: Axis) -> T.Rat:
  Axis{a, b, +cp} = axis
  B.high_edge(middle(a, cp), middle(b, cp), Nat.add(cp, 1n))

def OuterSelection(axis: Axis, selected: Bool) -> Type:
  match selected:
    case True{}:
      Pair(R.Same(a_low(axis), outer_low(axis)), R.Same(b_high(axis), outer_high(axis)))
    case False{}:
      Pair(R.Same(b_low(axis), outer_low(axis)), R.Same(a_high(axis), outer_high(axis)))

def lower_face(+a: T.Signed, +cp: Nat) ->
    R.Same(F.authored_low(a, Nat.add(cp, 1n)), A.minus(middle(a, cp), A.nat(Nat.add(cp, 1n)))):
  O.same_sym(A.minus(middle(a, cp), A.nat(Nat.add(cp, 1n))), F.authored_low(a, Nat.add(cp, 1n)),
    F.lower_from_middle(a, Nat.add(cp, 1n)))

def upper_face(+a: T.Signed, +cp: Nat) ->
    R.Same(F.authored_high(a, Nat.add(cp, 1n)), A.plus(middle(a, cp), A.nat(Nat.add(cp, 1n)))):
  F.from_structural(F.authored_high(a, Nat.add(cp, 1n)), A.plus(middle(a, cp), A.nat(Nat.add(cp, 1n))),
    Equal.sym(T.Rat, A.plus(middle(a, cp), A.nat(Nat.add(cp, 1n))), F.authored_high(a, Nat.add(cp, 1n)),
      F.high_from_middle(a, Nat.add(cp, 1n))))

def axis_selection(ax: Axis, direction: Bool, eq: {A.le(middle(axis_a(ax), axis_cp(ax)), middle(axis_b(ax), axis_cp(ax))) == direction : Bool}) ->
    OuterSelection(ax, direction):
  Axis{+a, +b, +cp} = ax
  match direction:
    case True{}:
      +l = middle(a, cp)
      +r = middle(b, cp)
      +c = A.nat(Nat.add(cp, 1n))
      %Equal.sym(Bool, A.le(l, r), True{}, eq) : Pair(R.Same(a_low(ax), A.minus(Bool.pick(T.Rat, _, l, r), c)),
                 R.Same(b_high(ax), A.plus(Bool.pick(T.Rat, _, r, l), c)))
      (lower_face(a, cp), upper_face(b, cp))
    case False{}:
      +l = middle(a, cp)
      +r = middle(b, cp)
      +c = A.nat(Nat.add(cp, 1n))
      %Equal.sym(Bool, A.le(l, r), False{}, eq) : Pair(R.Same(b_low(ax), A.minus(Bool.pick(T.Rat, _, l, r), c)),
                 R.Same(a_high(ax), A.plus(Bool.pick(T.Rat, _, r, l), c)))
      (lower_face(b, cp), upper_face(a, cp))

def same_le(+a: T.Signed, +b: T.Signed, +cp: Nat, e: {A.cmp(A.of_signed(a), A.of_signed(b)) == EQ{} : Cmp}) ->
    {A.le(middle(a, cp), middle(b, cp)) == True{} : Bool}:
  Equal.cong(Cmp, Bool, t => Cmp.is_le(t), A.cmp(middle(a, cp), middle(b, cp)), EQ{},
    G.implied_cmp(a, b, cp, EQ{}, e))

def less_le(+a: T.Signed, +b: T.Signed, +cp: Nat, e: {A.cmp(A.of_signed(a), A.of_signed(b)) == LT{} : Cmp}) ->
    {A.le(middle(a, cp), middle(b, cp)) == True{} : Bool}:
  Equal.cong(Cmp, Bool, t => Cmp.is_le(t), A.cmp(middle(a, cp), middle(b, cp)), LT{},
    G.implied_cmp(a, b, cp, LT{}, e))

def greater_le(+a: T.Signed, +b: T.Signed, +cp: Nat, e: {A.cmp(A.of_signed(a), A.of_signed(b)) == GT{} : Cmp}) ->
    {A.le(middle(a, cp), middle(b, cp)) == False{} : Bool}:
  Equal.cong(Cmp, Bool, t => Cmp.is_le(t), A.cmp(middle(a, cp), middle(b, cp)), GT{},
    G.implied_cmp(a, b, cp, GT{}, e))

def Twice(-b: Bool) -> Type:
  Pair({b == True{} : Bool}, {b == True{} : Bool})

def two_flags(-b: Bool, e: {b == True{} : Bool}) -> Twice(b):
  %e : Pair({b == _ : Bool}, {b == _ : Bool})
  ({==}, {==})

def Parallel(-ax: Axis) -> Type:
  Pair(Pair(R.Same(a_low(ax), outer_low(ax)), R.Same(a_high(ax), outer_high(ax))),
       Pair(R.Same(b_low(ax), outer_low(ax)), R.Same(b_high(ax), outer_high(ax))))

def OrderedLimits(-lo: T.Rat, -hi: T.Rat, -other_lo: T.Rat, -other_hi: T.Rat, -outer0: T.Rat, -outer1: T.Rat) -> Type:
  Pair(R.Same(lo, outer0), Pair(R.Same(hi, other_lo), R.Same(other_hi, outer1)))

def Ascending(ax: Axis) -> Type:
  OrderedLimits(a_low(ax), a_high(ax), b_low(ax), b_high(ax), outer_low(ax), outer_high(ax))

def Descending(ax: Axis) -> Type:
  OrderedLimits(b_low(ax), b_high(ax), a_low(ax), a_high(ax), outer_low(ax), outer_high(ax))

def assemble_ascending(-ax: Axis, sel: OuterSelection(ax, True{}), seam: R.Same(a_high(ax), b_low(ax))) ->
    Ascending(ax):
  (lo, hi) = sel
  (lo, (seam, hi))

def assemble_descending(-ax: Axis, sel: OuterSelection(ax, False{}), seam: R.Same(b_high(ax), a_low(ax))) ->
    Descending(ax):
  (lo, hi) = sel
  (lo, (seam, hi))

def duplicate_same_eq(+a: T.Rat, +b: T.Rat, pair: Twice(A.eq(a, b))) -> Pair(R.Same(a, b), R.Same(a, b)):
  (l, r) = pair
  (Q.eq_sound(a, b, l), Q.eq_sound(a, b, r))

def duplicate_same(+a: T.Rat, +b: T.Rat, eq: R.Same(a, b)) -> Pair(R.Same(a, b), R.Same(a, b)):
  duplicate_same_eq(a, b, two_flags(A.eq(a, b), Q.eq_complete(a, b, eq)))

def parallel_chain_parts(+ax: Axis,
    lo: Pair(R.Same(a_low(ax), outer_low(ax)), R.Same(a_low(ax), outer_low(ax))),
    hi: Pair(R.Same(b_high(ax), outer_high(ax)), R.Same(b_high(ax), outer_high(ax))),
    low: R.Same(a_low(ax), b_low(ax)), high: R.Same(a_high(ax), b_high(ax))) -> Parallel(ax):
  (a0, b0) = lo
  (a1, b1) = hi
  ((a0, O.same_trans(a_high(ax), b_high(ax), outer_high(ax), high, a1)),
   (O.same_trans(b_low(ax), a_low(ax), outer_low(ax), O.same_sym(a_low(ax), b_low(ax), low), b0), b1))

def parallel_chain(+ax: Axis, lo: R.Same(a_low(ax), outer_low(ax)), hi: R.Same(b_high(ax), outer_high(ax)),
    low: R.Same(a_low(ax), b_low(ax)), high: R.Same(a_high(ax), b_high(ax))) -> Parallel(ax):
  parallel_chain_parts(ax, duplicate_same(a_low(ax), outer_low(ax), lo), duplicate_same(b_high(ax), outer_high(ax), hi), low, high)

def assemble_parallel(+ax: Axis, sel: OuterSelection(ax, True{}),
    parallel: Pair(R.Same(a_low(ax), b_low(ax)), R.Same(a_high(ax), b_high(ax)))) ->
    Parallel(ax):
  (lo, hi) = sel
  (low, high) = parallel
  # Each equality is observational (rational), not identity of fraction encodings.
  parallel_chain(ax, lo, hi, low, high)

def ascending_parts(+a: T.Signed, +b: T.Signed, +cp: Nat, e: Twice(A.eq(E.delta(a, b), A.nat(1n)))) ->
    Ascending(Axis{a, b, cp}):
  (one, two) = e
  assemble_ascending(Axis{a, b, cp},
    axis_selection(Axis{a, b, cp}, True{}, less_le(a, b, cp, D.from_east(a, b, one))),
    F.follows_seam(a, b, Nat.add(cp, 1n), two))

def descending_parts(+a: T.Signed, +b: T.Signed, +cp: Nat, e: Twice(A.eq(E.delta(a, b), A.negative(A.nat(1n))))) ->
    Descending(Axis{a, b, cp}):
  (one, two) = e
  assemble_descending(Axis{a, b, cp},
    axis_selection(Axis{a, b, cp}, False{}, greater_le(a, b, cp, D.from_west(a, b, one))),
    F.precedes_seam(a, b, Nat.add(cp, 1n), two))

def ascending(+a: T.Signed, +b: T.Signed, cp: Nat, yes: {A.eq(E.delta(a, b), A.nat(1n)) == True{} : Bool}) ->
    Ascending(Axis{a, b, cp}):
  ascending_parts(a, b, cp, two_flags(A.eq(E.delta(a, b), A.nat(1n)), yes))

def descending(+a: T.Signed, +b: T.Signed, cp: Nat, yes: {A.eq(E.delta(a, b), A.negative(A.nat(1n))) == True{} : Bool}) ->
    Descending(Axis{a, b, cp}):
  descending_parts(a, b, cp, two_flags(A.eq(E.delta(a, b), A.negative(A.nat(1n))), yes))

def parallel_parts(+a: T.Signed, +b: T.Signed, +cp: Nat,
    es: Pair({A.cmp(A.of_signed(a), A.of_signed(b)) == EQ{} : Cmp}, {A.cmp(A.of_signed(a), A.of_signed(b)) == EQ{} : Cmp})) ->
    Parallel(Axis{a, b, cp}):
  (one, two) = es
  assemble_parallel(Axis{a, b, cp}, axis_selection(Axis{a, b, cp}, True{}, same_le(a, b, cp, one)), F.parallel_faces(a, b, cp, two))

def parallel(+a: T.Signed, +b: T.Signed, cp: Nat, yes: {A.eq(E.delta(a, b), A.nat(0n)) == True{} : Bool}) ->
    Parallel(Axis{a, b, cp}):
  parallel_parts(a, b, cp, F.twice_eq_cmp(A.cmp(A.of_signed(a), A.of_signed(b)), D.from_zero(a, b, yes)))

