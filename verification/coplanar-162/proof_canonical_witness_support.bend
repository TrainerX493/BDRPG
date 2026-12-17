import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_witnesses.bend as W
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_identity.bend as D
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as H
import ./proof_support_adequacy.bend as Aeq
import ./proof_support_sum_order.bend as J
import ./proof_support_center_agreement.bend as Agt
import ./proof_support_bounds_transport.bend as Tr
import ./proof_canonical_centres.bend as X
import ./proof_canonical_padding.bend as Pad
import ./proof_canonical_box.bend as B
import ./proof_canonical_admitted_axis.bend as G
import ./proof_canonical_route_context.bend as C
import ./proof_canonical_scan_to_ordered.bend as F
import ./proof_canonical_implies_support.bend as Q
import ./proof_canonical_straight.bend as Sg

def WitnessPairValid() -> {S.valid_pair(W.pair()) == True{} : Bool}:
  {==}

def PadFor(p: T.RectPair) -> Nat:
  T.RectPair{_, _, _, c, _, w} = p
  Nat.sub(c, w)

def witness_padding() -> R.AtMost(A.nat(600n), A.nat(PadFor(W.pair()))):
  P.le_sound(A.nat(600n), A.nat(PadFor(W.pair())), {==})

def end_height(+p: T.RectPair, axes: G.AxisFacts(I.start(p), I.destination(p))) ->
    R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))):
  (height, _) = axes
  F.same_height_projection(I.start(p), I.destination(p), height)

def witness_level() -> R.Same(X.y_coord(I.destination(W.pair())), X.y_coord(I.start(W.pair()))):
  end_height(W.pair(), C.facts_for_pair(W.pair(), WitnessPairValid()))

def raised_range(+a: T.Rat, +b: T.Rat, +z: T.Rat, +pad: Nat, +amount: Nat,
    lo: R.AtMost(A.minimum(a, b), z), hi: R.AtMost(z, A.maximum(a, b)),
    fits: R.AtMost(A.nat(amount), A.nat(pad))) -> Pad.Padded(a, b, pad, A.plus(z, A.nat(amount))):
  +mn = A.minimum(a, b)
  +mx = A.maximum(a, b)
  +high = A.plus(z, A.nat(amount))
  (H.le_trans(A.minus(mn, A.nat(pad)), mn, high, Pad.sub_pad(pad, mn), H.le_trans(mn, z, high, lo, Pad.add_pad(amount, z))),
   J.added_order(z, mx, A.nat(amount), A.nat(pad), hi, fits))

def first_in_interval(a: T.Point, b: T.Point, +pad: Nat) ->
    {I.in_bounds(I.inset_bounds(a, b, A.nat(pad)), a) == True{} : Bool}:
  T.Point{+x, +y, +z} = a
  T.Point{+u, +v, +w} = b
  B.inside_parts(x, y, z, u, v, w, x, y, z, pad, P.same_refl(y),
    Pad.fixed_inside(x, u, pad, x, P.same_refl(x)), Pad.fixed_inside(z, w, pad, z, P.same_refl(z)))

def last_in_interval(a: T.Point, b: T.Point, +pad: Nat, same: R.Same(X.y_coord(b), X.y_coord(a))) ->
    {I.in_bounds(I.inset_bounds(a, b, A.nat(pad)), b) == True{} : Bool}:
  T.Point{+x, y, +z} = a
  T.Point{+u, +v, +w} = b
  B.inside_parts(x, y, z, u, v, w, u, v, w, pad, same,
    Pad.expand(x, u, pad, u, Pad.min_last(x, u, Aeq.extrema(x, u)), Pad.max_last(x, u, Aeq.extrema(x, u))),
    Pad.expand(z, w, pad, w, Pad.min_last(z, w, Aeq.extrema(z, w)), Pad.max_last(z, w, Aeq.extrema(z, w))))

def above_first(a: T.Point, b: T.Point, +pad: Nat, fits: R.AtMost(A.nat(600n), A.nat(pad))) ->
    {I.in_bounds(I.inset_bounds(a, b, A.nat(pad)), W.lift_z(a)) == True{} : Bool}:
  T.Point{+x, +y, +z} = a
  T.Point{+u, +v, +w} = b
  B.inside_parts(x, y, z, u, v, w, x, y, A.plus(z, A.nat(600n)), pad,
    P.same_refl(y), Pad.fixed_inside(x, u, pad, x, P.same_refl(x)),
    raised_range(z, w, z, pad, 600n, Pad.min_first(z, w, Aeq.extrema(z, w)), Pad.max_first(z, w, Aeq.extrema(z, w)), fits))

def above_last(a: T.Point, b: T.Point, +pad: Nat, same: R.Same(X.y_coord(b), X.y_coord(a)),
    fits: R.AtMost(A.nat(600n), A.nat(pad))) ->
    {I.in_bounds(I.inset_bounds(a, b, A.nat(pad)), W.lift_z(b)) == True{} : Bool}:
  T.Point{+x, y, +z} = a
  T.Point{+u, +v, +w} = b
  B.inside_parts(x, y, z, u, v, w, u, v, A.plus(w, A.nat(600n)), pad, same,
    Pad.expand(x, u, pad, u, Pad.min_last(x, u, Aeq.extrema(x, u)), Pad.max_last(x, u, Aeq.extrema(x, u))),
    raised_range(z, w, w, pad, 600n, Pad.min_last(z, w, Aeq.extrema(z, w)), Pad.max_last(z, w, Aeq.extrema(z, w)), fits))

def equal_after_z_raise(a: T.Point, b: T.Point, same: R.SamePoint(a, b)) -> R.SamePoint(W.lift_z(a), W.lift_z(b)):
  T.Point{_, _, z} = a
  T.Point{_, _, w} = b
  (x, (y, dz)) = same
  (x, (y, J.added_equal(z, w, A.nat(600n), A.nat(600n), dz, P.same_refl(A.nat(600n)))))

def raw_start(+p: T.RectPair) -> {I.in_bounds(I.bounds(p), I.start(p)) == True{} : Bool}:
  T.RectPair{_, _, _, _, _, _} = p
  first_in_interval(I.start(p), I.destination(p), PadFor(p))

def raw_last(+p: T.RectPair, same: R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p)))) ->
    {I.in_bounds(I.bounds(p), I.destination(p)) == True{} : Bool}:
  T.RectPair{_, _, _, _, _, _} = p
  last_in_interval(I.start(p), I.destination(p), PadFor(p), same)

def raw_start_raised(+p: T.RectPair, fits: R.AtMost(A.nat(600n), A.nat(PadFor(p)))) ->
    {I.in_bounds(I.bounds(p), W.lift_z(I.start(p))) == True{} : Bool}:
  T.RectPair{_, _, _, _, _, _} = p
  above_first(I.start(p), I.destination(p), PadFor(p), fits)

def raw_last_raised(+p: T.RectPair, same: R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))),
    fits: R.AtMost(A.nat(600n), A.nat(PadFor(p)))) ->
    {I.in_bounds(I.bounds(p), W.lift_z(I.destination(p))) == True{} : Bool}:
  T.RectPair{_, _, _, _, _, _} = p
  above_last(I.start(p), I.destination(p), PadFor(p), same, fits)

def start_supported(+p: T.RectPair) -> {I.in_bounds(I.bounds(p), S.first_centre(p)) == True{} : Bool}:
  Tr.bounds_transport(I.bounds(p), I.start(p), S.first_centre(p), C.FirstAgreement(p), raw_start(p))

def last_supported(+p: T.RectPair, equal: R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p)))) ->
    {I.in_bounds(I.bounds(p), S.last_centre(p)) == True{} : Bool}:
  +a = I.destination(p)
  +b = S.last_centre(p)
  Tr.bounds_transport(I.bounds(p), a, b, X.point_swap(b, a, Agt.last_centre_agrees(p)), raw_last(p, equal))

def raised_start_supported(+p: T.RectPair, fits: R.AtMost(A.nat(600n), A.nat(PadFor(p)))) ->
    {I.in_bounds(I.bounds(p), W.lift_z(S.first_centre(p))) == True{} : Bool}:
  +a = I.start(p)
  +b = S.first_centre(p)
  Tr.bounds_transport(I.bounds(p), W.lift_z(a), W.lift_z(b), equal_after_z_raise(a, b, C.FirstAgreement(p)), raw_start_raised(p, fits))

def raised_last_supported(+p: T.RectPair, equal: R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))),
    fits: R.AtMost(A.nat(600n), A.nat(PadFor(p)))) -> {I.in_bounds(I.bounds(p), W.lift_z(S.last_centre(p))) == True{} : Bool}:
  +a = I.destination(p)
  +b = S.last_centre(p)
  Tr.bounds_transport(I.bounds(p), W.lift_z(a), W.lift_z(b), equal_after_z_raise(a, b, X.point_swap(b, a, Agt.last_centre_agrees(p))),
    raw_last_raised(p, equal, fits))

def every_add(+b: I.Bounds, +x: T.Point, +xs: List<&2, T.Point>, point: {I.in_bounds(b, x) == True{} : Bool},
    rest: {I.every_vertex(b, xs) == True{} : Bool}) -> {I.every_vertex(b, x <> xs) == True{} : Bool}:
  D.and_intro(I.in_bounds(b, x), I.every_vertex(b, xs), point, rest)

def support_by_vertices(+p: T.RectPair, r: T.Route, g: {I.gate(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    fits: {I.every_vertex(I.bounds(p), C.vertices(r)) == True{} : Bool}) ->
    {I.check(T.Offer{p, r}) == T.Accepted{} : T.Decision}:
  T.Route{_, _, _, points} = r
  %Equal.sym(T.Gate, I.gate(T.Offer{p, r}), T.PairReady{p, r}, g) : {I.gate_result(_) == T.Accepted{} : T.Decision}
  Q.vertices_to_decision(I.bounds(p), points, fits)

def generic_detour(+p: T.RectPair) -> T.Route:
  +a = S.first_centre(p)
  +b = S.last_centre(p)
  S.address(p, [a, W.lift_z(a), W.lift_z(b), b])

def generic_backtrack(+p: T.RectPair) -> T.Route:
  +a = S.first_centre(p)
  +b = S.last_centre(p)
  S.address(p, [a, b, a, b])

def detour_vertices(+p: T.RectPair,
    levels: Pair(R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))),
      R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p)))),
    pads: Pair(R.AtMost(A.nat(600n), A.nat(PadFor(p))), R.AtMost(A.nat(600n), A.nat(PadFor(p))))) ->
    {I.every_vertex(I.bounds(p), C.vertices(generic_detour(p))) == True{} : Bool}:
  T.RectPair{_, T.FloorRow{_, _, _, _}, T.FloorRow{_, _, _, _}, _, _, _} = p
  (level_mid, level_last) = levels
  (padding_first, padding_last) = pads
  +bounds = I.bounds(p)
  +a = S.first_centre(p)
  +b = S.last_centre(p)
  every_add(bounds, a, [W.lift_z(a), W.lift_z(b), b], start_supported(p),
    every_add(bounds, W.lift_z(a), [W.lift_z(b), b], raised_start_supported(p, padding_first),
      every_add(bounds, W.lift_z(b), [b], raised_last_supported(p, level_mid, padding_last),
        every_add(bounds, b, [], last_supported(p, level_last), {==}))))

def backtrack_vertices(+p: T.RectPair,
    levels: Pair(R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))),
      R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))))) ->
    {I.every_vertex(I.bounds(p), C.vertices(generic_backtrack(p))) == True{} : Bool}:
  T.RectPair{_, T.FloorRow{_, _, _, _}, T.FloorRow{_, _, _, _}, _, _, _} = p
  (level_mid, level_last) = levels
  +bounds = I.bounds(p)
  +a = S.first_centre(p)
  +b = S.last_centre(p)
  every_add(bounds, a, [b, a, b], start_supported(p),
    every_add(bounds, b, [a, b], last_supported(p, level_mid),
      every_add(bounds, a, [b], start_supported(p),
        every_add(bounds, b, [], last_supported(p, level_last), {==}))))
