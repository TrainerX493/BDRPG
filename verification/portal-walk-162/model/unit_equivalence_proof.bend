import Base
import ./geometry_equalities.bend as L
import ./word_geometry.bend as N
import ./prior_r3/port.bend as P
import ./prior_r3/reference.bend as A
import ./prior_r3/nat_cardinal.bend as G
import ./prior_r3/axis_bridge.bend as B

# Group the directional facts exactly as the fixed word expression does.
def unit_facts(x: G.AxisFacts, z: G.AxisFacts) -> Bool:
  G.Facts{xe, xd, xi, _, _} = x
  G.Facts{ze, zd, zi, _, _} = z
  Bool.or(Bool.and(Bool.or(xd, xi), ze), Bool.and(xe, Bool.or(zd, zi)))

# These are the four symbolic classes of each axis, not particular words.
def class_unit(x: G.AxisClass, z: G.AxisClass) ->
    {G.distance_fact(G.class_facts(x), G.class_facts(z)) ==
      unit_facts(G.class_facts(x), G.class_facts(z)) : Bool}:
  match x z:
    case G.Same{} G.Same{}:
      {==}
    case G.Same{} G.Dec{}:
      {==}
    case G.Same{} G.Inc{}:
      {==}
    case G.Same{} G.Far{}:
      {==}
    case G.Dec{} G.Same{}:
      {==}
    case G.Dec{} G.Dec{}:
      {==}
    case G.Dec{} G.Inc{}:
      {==}
    case G.Dec{} G.Far{}:
      {==}
    case G.Inc{} G.Same{}:
      {==}
    case G.Inc{} G.Dec{}:
      {==}
    case G.Inc{} G.Inc{}:
      {==}
    case G.Inc{} G.Far{}:
      {==}
    case G.Far{} G.Same{}:
      {==}
    case G.Far{} G.Dec{}:
      {==}
    case G.Far{} G.Inc{}:
      {==}
    case G.Far{} G.Far{}:
      {==}

def facts_unit(+ax: Nat, +bx: Nat, +az: Nat, +bz: Nat) ->
    {G.distance_fact(G.facts(ax, bx), G.facts(az, bz)) ==
      unit_facts(G.facts(ax, bx), G.facts(az, bz)) : Bool}:
  %Equal.sym(G.AxisFacts, G.facts(ax, bx), G.class_facts(G.classify(ax, bx)),
      G.reflect(ax, bx)) :
    {G.distance_fact(_, G.facts(az, bz)) == unit_facts(_, G.facts(az, bz)) : Bool}
  %Equal.sym(G.AxisFacts, G.facts(az, bz), G.class_facts(G.classify(az, bz)),
      G.reflect(az, bz)) :
    {G.distance_fact(G.class_facts(G.classify(ax, bx)), _) ==
      unit_facts(G.class_facts(G.classify(ax, bx)), _) : Bool}
  class_unit(G.classify(ax, bx), G.classify(az, bz))

def nat_unit(+ax: Nat, +bx: Nat, +az: Nat, +bz: Nat) ->
    {Nat.is_eq(Nat.add(A.gap(ax, bx), A.gap(az, bz)), 1n) ==
      unit_facts(G.facts(ax, bx), G.facts(az, bz)) : Bool}:
  +gx = A.gap(ax, bx)
  +gz = A.gap(az, bz)
  +xf = G.facts(ax, bx)
  +zf = G.facts(az, bz)
  Equal.trans(Bool, Nat.is_eq(Nat.add(gx, gz), 1n),
    G.distance_fact(xf, zf), unit_facts(xf, zf),
    G.sum_one(gx, gz), facts_unit(ax, bx, az, bz))

def or_respects(+a: Bool, +b: Bool, +c: Bool, +d: Bool,
    eq_left: {a == b : Bool}, eq_right: {c == d : Bool}) ->
    {Bool.or(a, c) == Bool.or(b, d) : Bool}:
  Equal.trans(Bool, Bool.or(a, c), Bool.or(b, c), Bool.or(b, d),
    Equal.cong(Bool, Bool, t => Bool.or(t, c), a, b, eq_left),
    Equal.cong(Bool, Bool, t => Bool.or(b, t), c, d, eq_right))

def and_respects(+a: Bool, +b: Bool, +c: Bool, +d: Bool,
    eq_left: {a == b : Bool}, eq_right: {c == d : Bool}) ->
    {Bool.and(a, c) == Bool.and(b, d) : Bool}:
  Equal.trans(Bool, Bool.and(a, c), Bool.and(b, c), Bool.and(b, d),
    Equal.cong(Bool, Bool, t => Bool.and(t, c), a, b, eq_left),
    Equal.cong(Bool, Bool, t => Bool.and(b, t), c, d, eq_right))

def nat_step(+a: Nat, +b: Nat) -> Bool:
  Bool.or(Nat.is_eq(a, 1n+b), Nat.is_eq(1n+a, b))

def axis_step_matches(+a: U32, +b: U32) ->
    {nat_step(U32.to_nat(a), U32.to_nat(b)) == N.axis_step(a, b) : Bool}:
  +x = U32.to_nat(a)
  +y = U32.to_nat(b)
  or_respects(Nat.is_eq(x, 1n+y), N.axis_down(a, b),
    Nat.is_eq(1n+x, y), N.axis_up(a, b), B.axis_dec(a, b), B.axis_inc(a, b))

def unit_words_match(+x: U32, +u: U32, +z: U32, +v: U32) ->
    {unit_facts(G.facts(U32.to_nat(x), U32.to_nat(u)),
      G.facts(U32.to_nat(z), U32.to_nat(v))) ==
      N.unit_words(P.Site{x, z}, P.Site{u, v}) : Bool}:
  +nx = U32.to_nat(x)
  +nu = U32.to_nat(u)
  +nz = U32.to_nat(z)
  +nv = U32.to_nat(v)
  +xe0 = Nat.is_eq(nx, nu)
  +ze0 = Nat.is_eq(nz, nv)
  +xs0 = nat_step(nx, nu)
  +zs0 = nat_step(nz, nv)
  +xe1 = U32.is_eq(x, u)
  +ze1 = U32.is_eq(z, v)
  +xs1 = N.axis_step(x, u)
  +zs1 = N.axis_step(z, v)
  or_respects(Bool.and(xs0, ze0), Bool.and(xs1, ze1),
    Bool.and(xe0, zs0), Bool.and(xe1, zs1),
    and_respects(xs0, xs1, ze0, ze1, axis_step_matches(x, u), B.axis_eq(z, v)),
    and_respects(xe0, xe1, zs0, zs1, B.axis_eq(x, u), axis_step_matches(z, v)))

def L.decoded_distance_one_matches_word_unit(p, q):
  match p q:
    case P.Site{+x, +z} P.Site{+u, +v}:
      Equal.trans(Bool, Nat.is_eq(A.cell_distance(P.Site{x, z}, P.Site{u, v}), 1n),
        unit_facts(G.facts(U32.to_nat(x), U32.to_nat(u)),
          G.facts(U32.to_nat(z), U32.to_nat(v))),
        N.unit_words(P.Site{x, z}, P.Site{u, v}),
        nat_unit(U32.to_nat(x), U32.to_nat(u), U32.to_nat(z), U32.to_nat(v)),
        unit_words_match(x, u, z, v))
