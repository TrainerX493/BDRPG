import Base
import ./prior_r3/port.bend as P
import ./prior_r3/reference.bend as A
import ./prior_r3/nat_cardinal.bend as G
import ./prior_r3/axis_bridge.bend as Ax
import ./nat_threshold_helpers.bend as H
import ./word_geometry.bend as N

def fact_gap_zero(f: G.AxisFacts) -> Bool:
  G.Facts{_, _, _, gap_zero, _} = f
  gap_zero

def fact_same_axis(f: G.AxisFacts) -> Bool:
  G.Facts{same_axis, _, _, _, _} = f
  same_axis

def class_zero_matches_same(c: G.AxisClass) ->
    {fact_gap_zero(G.class_facts(c)) == fact_same_axis(G.class_facts(c)) : Bool}:
  match c:
    case G.Same{}:
      {==}
    case G.Dec{}:
      {==}
    case G.Inc{}:
      {==}
    case G.Far{}:
      {==}

def nat_gap_zero_matches_nat_eq(+a: Nat, +b: Nat) ->
    {Nat.is_eq(A.gap(a, b), 0n) == Nat.is_eq(a, b) : Bool}:
  +c = G.classify(a, b)
  %Equal.sym(G.AxisFacts, G.facts(a, b), G.class_facts(c), G.reflect(a, b)) :
    {fact_gap_zero(_) == fact_same_axis(_) : Bool}
  class_zero_matches_same(c)

def decoded_axis_gap_zero_matches_word_eq(+a: U32, +b: U32) ->
    {Nat.is_eq(A.gap(U32.to_nat(a), U32.to_nat(b)), 0n) == U32.is_eq(a, b) : Bool}:
  +x = U32.to_nat(a)
  +y = U32.to_nat(b)
  Equal.trans(Bool, Nat.is_eq(A.gap(x, y), 0n), Nat.is_eq(x, y),
    U32.is_eq(a, b), nat_gap_zero_matches_nat_eq(x, y), Ax.axis_eq(a, b))

def decoded_distance_zero_matches_word_equal(p: P.Site, q: P.Site) ->
    {Nat.is_eq(A.cell_distance(p, q), 0n) == N.equal_words(p, q) : Bool}:
  P.Site{+x, +z} = p
  P.Site{+u, +v} = q
  +x_gap = A.gap(U32.to_nat(x), U32.to_nat(u))
  +z_gap = A.gap(U32.to_nat(z), U32.to_nat(v))
  +x_zero = Nat.is_eq(x_gap, 0n)
  +z_zero = Nat.is_eq(z_gap, 0n)
  +x_equal = U32.is_eq(x, u)
  +z_equal = U32.is_eq(z, v)
  %Equal.sym(Bool, Nat.is_eq(Nat.add(x_gap, z_gap), 0n),
      Bool.and(x_zero, z_zero), H.sum_zero(x_gap, z_gap)) :
    {_ == Bool.and(x_equal, z_equal) : Bool}
  %Equal.sym(Bool, x_zero, x_equal, decoded_axis_gap_zero_matches_word_eq(x, u)) :
    {Bool.and(_, z_zero) == Bool.and(x_equal, z_equal) : Bool}
  %Equal.sym(Bool, z_zero, z_equal, decoded_axis_gap_zero_matches_word_eq(z, v)) :
    {Bool.and(x_equal, _) == Bool.and(x_equal, z_equal) : Bool}
  {==}

# A proof input for these exact same sites is mandatory. This helper is
# not the unconditional far root; it never supplies the unit theorem.
def decoded_far_transport_given_unit(+p: P.Site, +q: P.Site,
    unit_at_sites: {Nat.is_eq(A.cell_distance(p, q), 1n) == N.unit_words(p, q) : Bool}) ->
    {Nat.is_gt(A.cell_distance(p, q), 1n) == N.far_words(p, q) : Bool}:
  +d = A.cell_distance(p, q)
  +zero = Nat.is_eq(d, 0n)
  +one = Nat.is_eq(d, 1n)
  +same_words = N.equal_words(p, q)
  +unit_words = N.unit_words(p, q)
  %Equal.sym(Bool, Nat.is_gt(d, 1n), Bool.not(Bool.or(zero, one)), H.gt_one_cases(d)) :
    {_ == N.far_words(p, q) : Bool}
  %Equal.sym(Bool, zero, same_words, decoded_distance_zero_matches_word_equal(p, q)) :
    {Bool.not(Bool.or(_, one)) == N.far_words(p, q) : Bool}
  %Equal.sym(Bool, one, unit_words, unit_at_sites) :
    {Bool.not(Bool.or(same_words, _)) == N.far_words(p, q) : Bool}
  {==}
