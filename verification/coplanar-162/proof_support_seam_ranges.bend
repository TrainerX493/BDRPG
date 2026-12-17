import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_seam_axes.bend as X
import ./proof_support_closed_rectangle.bend as C
import ./proof_support_bounds_transport.bend as B
import ./proof_support_inset_box.bend as J
import ./proof_support_order.bend as O

def a_span(+axis: X.Axis) -> R.AtMost(X.a_low(axis), X.a_high(axis)):
  X.Axis{_, _, _} = axis
  C.own_right(X.a_low(axis), Nat.double(Nat.add(X.axis_cp(axis), 1n)))

def b_span(+axis: X.Axis) -> R.AtMost(X.b_low(axis), X.b_high(axis)):
  X.Axis{_, _, _} = axis
  C.own_right(X.b_low(axis), Nat.double(Nat.add(X.axis_cp(axis), 1n)))

def OuterRange(-axis: X.Axis, -x: T.Rat) -> Type:
  B.Range(X.outer_low(axis), x, X.outer_high(axis))

def ARange(-axis: X.Axis, -x: T.Rat) -> Type:
  B.Range(X.a_low(axis), x, X.a_high(axis))

def BRange(-axis: X.Axis, -x: T.Rat) -> Type:
  B.Range(X.b_low(axis), x, X.b_high(axis))

def ordered_split_at(+l0: T.Rat, +l1: T.Rat, +r0: T.Rat, +r1: T.Rat, +o0: T.Rat, +o1: T.Rat, +x: T.Rat,
    matching: X.OrderedLimits(l0, l1, r0, r1, o0, o1), extent: B.Range(o0, x, o1),
    split: Or(R.AtMost(x, l1), R.AtMost(l1, x))) -> Or(B.Range(l0, x, l1), B.Range(r0, x, r1)):
  (low, (seam, high)) = matching
  (lo, hi) = extent
  match split:
    case Inl{left}:
      Inl{(J.replace_lower_hi(o0, l0, x, O.same_sym(l0, o0, low), lo), left)}
    case Inr{right}:
      Inr{(J.replace_lower_hi(l1, r0, x, seam, right), J.replace_upper_hi(o1, r1, x, O.same_sym(r1, o1, high), hi))}

def ordered_split(l0: T.Rat, +l1: T.Rat, r0: T.Rat, r1: T.Rat, o0: T.Rat, o1: T.Rat, +x: T.Rat,
    matching: X.OrderedLimits(l0, l1, r0, r1, o0, o1), extent: B.Range(o0, x, o1)) ->
    Or(B.Range(l0, x, l1), B.Range(r0, x, r1)):
  ordered_split_at(l0, l1, r0, r1, o0, o1, x, matching, extent, C.total_order(x, l1))

def ordered_join(+l0: T.Rat, +l1: T.Rat, +r0: T.Rat, +r1: T.Rat, +o0: T.Rat, +o1: T.Rat, +x: T.Rat,
    matching: X.OrderedLimits(l0, l1, r0, r1, o0, o1), lhs: R.AtMost(l0, l1), rhs: R.AtMost(r0, r1),
    covered: Or(B.Range(l0, x, l1), B.Range(r0, x, r1))) -> B.Range(o0, x, o1):
  (low, (seam, high)) = matching
  match covered:
    case Inl{(lo, hi)}:
      (J.replace_lower_hi(l0, o0, x, low, lo),
       J.replace_upper_hi(r1, o1, x, high, O.le_trans(x, r0, r1, J.replace_upper_hi(l1, r0, x, seam, hi), rhs)))
    case Inr{(lo, hi)}:
      (J.replace_lower_hi(l0, o0, x, low, O.le_trans(l0, l1, x, lhs, J.replace_lower_hi(r0, l1, x, O.same_sym(l1, r0, seam), lo))),
       J.replace_upper_hi(r1, o1, x, high, hi))

def swap_or(-L: Type, -R: Type, choice: Or(L, R)) -> Or(R, L):
  match choice:
    case Inl{l}:
      Inr{l}
    case Inr{r}:
      Inl{r}

def Split(-axis: X.Axis, -x: T.Rat) -> Type:
  OuterRange(axis, x) -> Or(ARange(axis, x), BRange(axis, x))

def Join(-axis: X.Axis, -x: T.Rat) -> Type:
  Or(ARange(axis, x), BRange(axis, x)) -> OuterRange(axis, x)

def split_asc(+axis: X.Axis, +x: T.Rat, fact: X.Ascending(axis)) -> Split(axis, x):
  hit => ordered_split(X.a_low(axis), X.a_high(axis), X.b_low(axis), X.b_high(axis), X.outer_low(axis), X.outer_high(axis), x, fact, hit)

def split_desc(+axis: X.Axis, +x: T.Rat, fact: X.Descending(axis)) -> Split(axis, x):
  hit => swap_or(BRange(axis, x), ARange(axis, x),
    ordered_split(X.b_low(axis), X.b_high(axis), X.a_low(axis), X.a_high(axis), X.outer_low(axis), X.outer_high(axis), x, fact, hit))

def join_asc(+axis: X.Axis, +x: T.Rat, fact: X.Ascending(axis)) -> Join(axis, x):
  hit => ordered_join(X.a_low(axis), X.a_high(axis), X.b_low(axis), X.b_high(axis), X.outer_low(axis), X.outer_high(axis), x,
    fact, a_span(axis), b_span(axis), hit)

def join_desc(+axis: X.Axis, +x: T.Rat, fact: X.Descending(axis)) -> Join(axis, x):
  hit => ordered_join(X.b_low(axis), X.b_high(axis), X.a_low(axis), X.a_high(axis), X.outer_low(axis), X.outer_high(axis), x,
    fact, b_span(axis), a_span(axis), swap_or(ARange(axis, x), BRange(axis, x), hit))

def AuthoredBoth(-along: X.Axis, -across: X.Axis, -x: T.Rat, -z: T.Rat) -> Type:
  Or(Pair(ARange(along, x), ARange(across, z)), Pair(BRange(along, x), BRange(across, z)))

def MergedBoth(-along: X.Axis, -across: X.Axis, -x: T.Rat, -z: T.Rat) -> Type:
  Pair(OuterRange(along, x), OuterRange(across, z))

def make_both(+along: X.Axis, +across: X.Axis, +x: T.Rat, +z: T.Rat,
    align: X.Parallel(across), hits: Or(ARange(along, x), BRange(along, x)), cross: OuterRange(across, z)) ->
    AuthoredBoth(along, across, x, z):
  ((a0, a1), (b0, b1)) = align
  match hits:
    case Inl{a}:
      Inl{(a, J.replace_range(X.outer_low(across), X.outer_high(across), z, X.a_low(across), X.a_high(across),
        O.same_sym(X.a_low(across), X.outer_low(across), a0), O.same_sym(X.a_high(across), X.outer_high(across), a1), cross))}
    case Inr{b}:
      Inr{(b, J.replace_range(X.outer_low(across), X.outer_high(across), z, X.b_low(across), X.b_high(across),
        O.same_sym(X.b_low(across), X.outer_low(across), b0), O.same_sym(X.b_high(across), X.outer_high(across), b1), cross))}

def split_both(+along: X.Axis, +across: X.Axis, +x: T.Rat, +z: T.Rat,
    use: Split(along, x), align: X.Parallel(across), aggregate: MergedBoth(along, across, x, z)) ->
    AuthoredBoth(along, across, x, z):
  (active, cross) = aggregate
  make_both(along, across, x, z, align, use(active), cross)

def join_both(+along: X.Axis, +across: X.Axis, +x: T.Rat, +z: T.Rat, use: Join(along, x), align: X.Parallel(across),
    hits: AuthoredBoth(along, across, x, z)) -> MergedBoth(along, across, x, z):
  ((a0, a1), (b0, b1)) = align
  match hits:
    case Inl{(a, cross)}:
      (use(Inl{a}), J.replace_range(X.a_low(across), X.a_high(across), z, X.outer_low(across), X.outer_high(across), a0, a1, cross))
    case Inr{(b, cross)}:
      (use(Inr{b}), J.replace_range(X.b_low(across), X.b_high(across), z, X.outer_low(across), X.outer_high(across), b0, b1, cross))

def swap_merged(-along: X.Axis, -across: X.Axis, -x: T.Rat, -z: T.Rat, hit: MergedBoth(along, across, x, z)) ->
    MergedBoth(across, along, z, x):
  (a, b) = hit
  (b, a)

def swap_authored(-along: X.Axis, -across: X.Axis, -x: T.Rat, -z: T.Rat, hit: AuthoredBoth(along, across, x, z)) ->
    AuthoredBoth(across, along, z, x):
  match hit:
    case Inl{(a, b)}:
      Inl{(b, a)}
    case Inr{(a, b)}:
      Inr{(b, a)}

