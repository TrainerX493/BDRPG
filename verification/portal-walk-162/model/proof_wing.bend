import Base
import ./domain.bend as D
import ./reference.bend as R
import ./proof_identity.bend as Q
import ./prior_r3/port.bend as P
import ./prior_r3/reference.bend as A
import ./prior_r3/subject.bend as W
import ./prior_r3/identity_helpers.bend as I
import ./prior_r3/table_exact.bend as T
import ./prior_r3/commit_from_bucket.bend as K

def RouteFacts(-a: D.Floor, -b: D.Floor, -c: D.Floor,
    -from: P.TileId, -to: P.TileId, -edge: D.SharedEdge) -> Type:
  Pair({P.same_tile(D.tile(b), D.tile(c)) == False{} : Bool},
    Pair({R.ordinary_pair(b, c, edge) == True{} : Bool},
      Pair({Nat.is_eq(A.cell_distance(D.site(b), D.site(c)), 1n) == True{} : Bool},
        Pair({P.same_tile(from, D.tile(a)) == True{} : Bool},
          {P.same_tile(to, D.tile(b)) == True{} : Bool}))))

def and_left(a: Bool, b: Bool, proof: {Bool.and(a, b) == True{} : Bool}) ->
    {a == True{} : Bool}:
  Pair.fst({a == True{} : Bool}, {b == True{} : Bool}, I.and_sound(a, b, proof))

def and_right(a: Bool, b: Bool, proof: {Bool.and(a, b) == True{} : Bool}) ->
    {b == True{} : Bool}:
  Pair.snd({a == True{} : Bool}, {b == True{} : Bool}, I.and_sound(a, b, proof))

def extract(+a: D.Floor, +b: D.Floor, +c: D.Floor, id: D.TransitionId,
    +from: P.TileId, +to: P.TileId, +edge: D.SharedEdge,
    +good: {R.admitted(D.AuthoredMap{a, b, c, D.AuthoredPortal{id, from, to}, edge}) ==
      True{} : Bool}) -> RouteFacts(a, b, c, from, to, edge):
  +unique = R.distinct_tiles(a, b, c)
  +different = Bool.not(R.same_level(a, b))
  +ordinary = R.ordinary_pair(b, c, edge)
  +far_b = Nat.is_gt(A.cell_distance(D.site(a), D.site(b)), 1n)
  +far_c = Nat.is_gt(A.cell_distance(D.site(a), D.site(c)), 1n)
  +source_ok = P.same_tile(from, D.tile(a))
  +dest_ok = P.same_tile(to, D.tile(b))
  +first = Bool.and(unique, different)
  +second = Bool.and(first, ordinary)
  +third = Bool.and(second, far_b)
  +fourth = Bool.and(third, far_c)
  +fifth = Bool.and(fourth, source_ok)
  +g5 = and_left(fifth, dest_ok, good)
  dest_proof = and_right(fifth, dest_ok, good)
  g4 = and_left(fourth, source_ok, g5)
  source_proof = and_right(fourth, source_ok, g5)
  g3 = and_left(third, far_c, g4)
  +g2 = and_left(second, far_b, g3)
  g1 = and_left(first, ordinary, g2)
  +ordinary_proof = and_right(first, ordinary, g2)
  ids = and_left(unique, different, g1)
  +b_eq_c = P.same_tile(D.tile(b), D.tile(c))
  b_not_c = and_right(
    Bool.and(Bool.not(P.same_tile(D.tile(a), D.tile(b))),
      Bool.not(P.same_tile(D.tile(a), D.tile(c)))), Bool.not(b_eq_c), ids)
  adjacent = Nat.is_eq(A.cell_distance(D.site(b), D.site(c)), 1n)
  pair_side = and_left(R.side_pair(b, c), R.ordinary_edge(edge), ordinary_proof)
  units = and_right(R.same_level(b, c), adjacent, pair_side)
  (Q.not_truth_false(b_eq_c, b_not_c), (ordinary_proof, (units, (source_proof, dest_proof))))

def sub_self(n: Nat) -> {Nat.sub(n, n) == 0n : Nat}:
  match n:
    case 0n:
      {==}
    case 1n+k:
      sub_self(k)

def max_same(+a: Nat) -> Nat:
  Nat.max(a, a)

def gap_self(+n: Nat) -> {A.gap(n, n) == 0n : Nat}:
  Equal.cong(Nat, Nat, a => max_same(a), Nat.sub(n, n), 0n, sub_self(n))

def distance_self(site: P.Site) -> {A.cell_distance(site, site) == 0n : Nat}:
  P.Site{+x, +z} = site
  +u = U32.to_nat(x)
  +v = U32.to_nat(z)
  %Equal.sym(Nat, A.gap(u, u), 0n, gap_self(u)) :
    {Nat.add(_, A.gap(v, v)) == 0n : Nat}
  gap_self(v)

def self_not_side(+site: P.Site) ->
    {Nat.is_eq(A.cell_distance(site, site), 1n) == True{} : Bool} -> Empty:
  %Equal.sym(Nat, A.cell_distance(site, site), 0n, distance_self(site)) :
    {Nat.is_eq(_, 1n) == True{} : Bool} -> Empty
  proof => I.false_not_true(proof)

def same_not_side(+a: P.Site, -b: P.Site, same: {a == b : P.Site}) ->
    {Nat.is_eq(A.cell_distance(a, b), 1n) == True{} : Bool} -> Empty:
  %same : {Nat.is_eq(A.cell_distance(a, _), 1n) == True{} : Bool} -> Empty
  self_not_side(a)

def distinct_sites(+a: P.Site, +b: P.Site,
    unit: {Nat.is_eq(A.cell_distance(a, b), 1n) == True{} : Bool}) ->
    {P.same_site(a, b) == False{} : Bool}:
  Q.false_from_exclusion(P.same_site(a, b),
    same => same_not_side(a, b, I.site_sound(a, b, same), unit))

def floor_pair(u: P.TileId, x: P.Site, v: P.TileId, y: P.Site) ->
    List<&2, P.Floor>:
  [P.Floor{u, x}, P.Floor{v, y}]

def admitted_pair(+u: P.TileId, +x: P.Site, +v: P.TileId, +y: P.Site,
    ids: {P.same_tile(u, v) == False{} : Bool},
    units: {Nat.is_eq(A.cell_distance(x, y), 1n) == True{} : Bool}) ->
    {P.admitted_map(floor_pair(u, x, v, y)) == True{} : Bool}:
  +tile_eq = P.same_tile(u, v)
  +site_eq = P.same_site(x, y)
  +neither = Bool.and(Bool.not(tile_eq), Bool.not(site_eq))
  neither_yes = I.and_intro(Bool.not(tile_eq), Bool.not(site_eq),
    Q.not_from_false(tile_eq, ids), Q.not_from_false(site_eq, distinct_sites(x, y, units)))
  fresh_yes = I.and_intro(neither, True{}, neither_yes, {==})
  I.and_intro(Bool.and(neither, True{}), True{}, fresh_yes, {==})

def first_site(+u: P.TileId, +x: P.Site, +v: P.TileId, +y: P.Site) ->
    {A.authored_site(floor_pair(u, x, v, y), u) == Some{x} : Maybe<&2, P.Site>}:
  %Equal.sym(Bool, P.same_tile(u, u), True{}, I.tile_self(u)) :
    {Bool.pick(Maybe<&2, P.Site>, _, Some{x}, A.authored_site([P.Floor{v, y}], u)) ==
      Some{x} : Maybe<&2, P.Site>}
  {==}

def second_site(+u: P.TileId, +x: P.Site, +v: P.TileId, +y: P.Site,
    ids: {P.same_tile(u, v) == False{} : Bool}) ->
    {A.authored_site(floor_pair(u, x, v, y), v) == Some{y} : Maybe<&2, P.Site>}:
  %Equal.sym(Bool, P.same_tile(v, u), False{}, Q.reverse_tile_neq(u, v, ids)) :
    {Bool.pick(Maybe<&2, P.Site>, _, Some{x}, A.authored_site([P.Floor{v, y}], v)) ==
      Some{y} : Maybe<&2, P.Site>}
  %Equal.sym(Bool, P.same_tile(v, v), True{}, I.tile_self(v)) :
    {Bool.pick(Maybe<&2, P.Site>, _, Some{y}, None{}) == Some{y} : Maybe<&2, P.Site>}
  {==}

def walk_row(+u: P.TileId, +v: P.TileId) -> P.Entry:
  P.Entry{P.Neighbor{u, v}, u, v, P.Walk{}}

def reference_bucket(+u: P.TileId, +x: P.Site, +v: P.TileId, +y: P.Site,
    ids: {P.same_tile(u, v) == False{} : Bool},
    units: {Nat.is_eq(A.cell_distance(x, y), 1n) == True{} : Bool}) ->
    {A.entries(floor_pair(u, x, v, y), P.Neighbor{u, v}) ==
      [walk_row(u, v)] : List<&2, P.Entry>}:
  +layout = floor_pair(u, x, v, y)
  +key = {P.Neighbor{u, v} : P.Key}
  %Equal.sym(Maybe<&2, P.Site>, A.authored_site(layout, u), Some{x}, first_site(u, x, v, y)) :
    {A.entries_if(A.adjacent_sites(_, A.authored_site(layout, v)), key) ==
      [walk_row(u, v)] : List<&2, P.Entry>}
  %Equal.sym(Maybe<&2, P.Site>, A.authored_site(layout, v), Some{y}, second_site(u, x, v, y, ids)) :
    {A.entries_if(A.adjacent_sites(Some{x}, _), key) == [walk_row(u, v)] : List<&2, P.Entry>}
  %Equal.sym(Bool, Nat.is_eq(A.cell_distance(x, y), 1n), True{}, units) :
    {A.entries_if(_, key) == [walk_row(u, v)] : List<&2, P.Entry>}
  {==}

def walk_lookup(+u: P.TileId, +x: P.Site, +v: P.TileId, +y: P.Site,
    +ids: {P.same_tile(u, v) == False{} : Bool},
    +units: {Nat.is_eq(A.cell_distance(x, y), 1n) == True{} : Bool}) ->
    {W.find_link(W.compile(floor_pair(u, x, v, y)), P.Neighbor{u, v}) ==
      Some{walk_row(u, v)} : Maybe<&2, P.Entry>}:
  +layout = floor_pair(u, x, v, y)
  +compile = W.compile(layout)
  +key = {P.Neighbor{u, v} : P.Key}
  +exact = Equal.trans(List<&2, P.Entry>, W.entries_at(compile, key), A.entries(layout, key),
    [walk_row(u, v)], T.table(layout, key, admitted_pair(u, x, v, y, ids, units)),
    reference_bucket(u, x, v, y, ids, units))
  +view = W.entries_at(compile, key)
  +expected = {[walk_row(u, v)] : List<&2, P.Entry>}
  Equal.trans(Maybe<&2, P.Entry>, W.find_link(compile, key), K.bucket_head(view),
    Some{walk_row(u, v)}, K.find_view(compile, key),
    Equal.cong(List<&2, P.Entry>, Maybe<&2, P.Entry>, bucket => K.bucket_head(bucket),
      view, expected, exact))
