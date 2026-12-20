import Base
import ./domain.bend as D
import ./reference.bend as R
import ./subject.bend as S
import ./proof_identity.bend as Q
import ./proof_wing.bend as E
import ./prior_r3/port.bend as P
import ./prior_r3/subject.bend as W
import ./prior_r3/reference.bend as A
import ./prior_r3/identity_helpers.bend as I

def portal_row(p: D.PortalRecord) -> D.Selected:
  D.AuthoredPortal{id, from, to} = p
  D.Link{D.Transition{id}, from, to, D.ViaPortal{}}

def walk_row(+b: P.TileId, +c: P.TileId) -> D.Selected:
  D.Link{D.Neighbor{b, c}, b, c, D.Walk{}}

def landed(+row: D.Selected) -> D.Step:
  D.Landed{row, D.At{D.destination(row)}}

def two_landings(p: D.Selected, w: D.Selected) -> D.Trace:
  D.TwoSteps{landed(p), landed(w)}

def catalog(b: D.Floor, c: D.Floor, p: D.PortalRecord) -> S.Catalog:
  S.Catalog{p, W.compile([S.floor_for_r3(b), S.floor_for_r3(c)])}

def portal_hit(b: D.Floor, c: D.Floor, +id: D.TransitionId, +from: P.TileId, +to: P.TileId) ->
    {S.select(catalog(b, c, D.AuthoredPortal{id, from, to}), D.Transition{id}) ==
      Some{portal_row(D.AuthoredPortal{id, from, to})} : Maybe<&2, D.Selected>}:
  Equal.cong(Bool, Maybe<&2, D.Selected>, hit => S.portal_if(hit, id, from, to),
    S.same_transition(id, id), True{}, Q.transition_self(id))

def portal_miss(b: D.Floor, c: D.Floor, +stored: D.TransitionId, +from: P.TileId,
    +to: P.TileId, +asked: D.TransitionId, no: {asked == stored : D.TransitionId} -> Empty) ->
    {S.select(catalog(b, c, D.AuthoredPortal{stored, from, to}), D.Transition{asked}) ==
      None{} : Maybe<&2, D.Selected>}:
  Equal.cong(Bool, Maybe<&2, D.Selected>,
    hit => S.portal_if(hit, stored, from, to), S.same_transition(stored, asked), False{},
    Q.transition_absent(stored, asked, no))

def walk_hit(+b: D.Floor, +c: D.Floor, p: D.PortalRecord,
    ids: {P.same_tile(D.tile(b), D.tile(c)) == False{} : Bool},
    units: {Nat.is_eq(A.cell_distance(D.site(b), D.site(c)), 1n) == True{} : Bool}) ->
    {S.select(catalog(b, c, p), D.Neighbor{D.tile(b), D.tile(c)}) ==
      Some{walk_row(D.tile(b), D.tile(c))} : Maybe<&2, D.Selected>}:
  D.Floor{+u, +x, _} = b
  D.Floor{+v, +y, _} = c
  Equal.cong(Maybe<&2, P.Entry>, Maybe<&2, D.Selected>, row => S.walk_readback(row),
    W.find_link(W.compile(E.floor_pair(u, x, v, y)), P.Neighbor{u, v}),
    Some{E.walk_row(u, v)}, E.walk_lookup(u, x, v, y, ids, units))

def follow_landed(+cat: S.Catalog, +key: D.Key, +current: P.TileId, +row: D.Selected,
    choice: {S.select(cat, key) == Some{row} : Maybe<&2, D.Selected>},
    origin: {P.same_tile(D.source(row), current) == True{} : Bool}) ->
    {S.follow(cat, key, D.At{current}) == landed(row) : D.Step}:
  +state = {D.At{current} : D.State}
  +chosen = {Some{row} : Maybe<&2, D.Selected>}
  Equal.trans(D.Step, S.follow(cat, key, state), S.settle(chosen, key, state), landed(row),
    Equal.cong(Maybe<&2, D.Selected>, D.Step, h => S.settle(h, key, state),
      S.select(cat, key), chosen, choice),
    Equal.cong(Bool, D.Step, h => S.settle_selected(h, row, current),
      P.same_tile(D.source(row), current), True{}, origin))

def append_step(cat: S.Catalog, key: D.Key, +first: D.Step) -> D.Trace:
  D.TwoSteps{first, S.follow(cat, key, D.state_after(first))}

def actual_two(+cat: S.Catalog, +a: P.TileId, +pkey: D.Key, +wkey: D.Key,
    +p: D.Selected, +w: D.Selected,
    first: {S.follow(cat, pkey, D.At{a}) == landed(p) : D.Step},
    second: {S.follow(cat, wkey, D.At{D.destination(p)}) == landed(w) : D.Step}) ->
    {S.follow_two(cat, D.At{a}, pkey, wkey) == two_landings(p, w) : D.Trace}:
  +actual_p = S.follow(cat, pkey, D.At{a})
  +land_p = landed(p)
  +actual_w = S.follow(cat, wkey, D.At{D.destination(p)})
  +land_w = landed(w)
  +middle = {D.TwoSteps{land_p, actual_w} : D.Trace}
  Equal.trans(D.Trace, S.follow_two(cat, D.At{a}, pkey, wkey), middle, two_landings(p, w),
    Equal.cong(D.Step, D.Trace, pstep => append_step(cat, wkey, pstep), actual_p, land_p, first),
    Equal.cong(D.Step, D.Trace, wstep => D.TwoSteps{land_p, wstep}, actual_w, land_w, second))

def expected_landed(+b: D.Floor, +c: D.Floor, +p: D.PortalRecord, +edge: D.SharedEdge,
    ordinary: {R.ordinary_pair(b, c, edge) == True{} : Bool}) ->
    {R.expected_if(R.ordinary_pair(b, c, edge), b, c, p) ==
      Some{two_landings(portal_row(p), walk_row(D.tile(b), D.tile(c)))} : Maybe<&2, D.Trace>}:
  D.AuthoredPortal{+id, +from, +to} = p
  +jump = {D.AuthoredPortal{id, from, to} : D.PortalRecord}
  Equal.cong(Bool, Maybe<&2, D.Trace>, h => R.expected_if(h, b, c, jump),
    R.ordinary_pair(b, c, edge), True{}, ordinary)

def HandoffResult(-m: D.Snapshot) -> Type:
  {Some{S.run(m, R.start_state(m), R.portal_request(m), R.walk_request(m))} ==
    R.expected_route(m) : Maybe<&2, D.Trace>}

def final_trace(+a: D.Floor, +b: D.Floor, +c: D.Floor, +id: D.TransitionId,
    +from: P.TileId, +to: P.TileId,
    ids: {P.same_tile(D.tile(b), D.tile(c)) == False{} : Bool},
    units: {Nat.is_eq(A.cell_distance(D.site(b), D.site(c)), 1n) == True{} : Bool},
    origin: {P.same_tile(from, D.tile(a)) == True{} : Bool},
    entry: {P.same_tile(to, D.tile(b)) == True{} : Bool}) ->
    {S.follow_two(catalog(b, c, D.AuthoredPortal{id, from, to}), D.At{D.tile(a)},
      D.Transition{id}, D.Neighbor{D.tile(b), D.tile(c)}) ==
      two_landings(portal_row(D.AuthoredPortal{id, from, to}), walk_row(D.tile(b), D.tile(c))) : D.Trace}:
  +jump = {D.AuthoredPortal{id, from, to} : D.PortalRecord}
  +cat = catalog(b, c, jump)
  +pkey = {D.Transition{id} : D.Key}
  +wkey = {D.Neighbor{D.tile(b), D.tile(c)} : D.Key}
  +prow = portal_row(jump)
  +wrow = walk_row(D.tile(b), D.tile(c))
  reverse_entry = I.tile_complete(D.tile(b), to,
    Equal.sym(P.TileId, to, D.tile(b), I.tile_sound(to, D.tile(b), entry)))
  actual_two(cat, D.tile(a), pkey, wkey, prow, wrow,
    follow_landed(cat, pkey, D.tile(a), prow, portal_hit(b, c, id, from, to), origin),
    follow_landed(cat, wkey, to, wrow, walk_hit(b, c, jump, ids, units), reverse_entry))

def handoff_with_parts(+a: D.Floor, +b: D.Floor, +c: D.Floor, +id: D.TransitionId,
    +from: P.TileId, +to: P.TileId, +edge: D.SharedEdge,
    parts: E.RouteFacts(a, b, c, from, to, edge)) ->
    HandoffResult(D.AuthoredMap{a, b, c, D.AuthoredPortal{id, from, to}, edge}):
  (ids, (ordinary, (units, (origin, entry)))) = parts
  +jump = {D.AuthoredPortal{id, from, to} : D.PortalRecord}
  +snapshot = {D.AuthoredMap{a, b, c, jump, edge} : D.Snapshot}
  +actual = S.run(snapshot, R.start_state(snapshot), R.portal_request(snapshot), R.walk_request(snapshot))
  +wanted = two_landings(portal_row(jump), walk_row(D.tile(b), D.tile(c)))
  Equal.trans(Maybe<&2, D.Trace>, Some{actual}, Some{wanted}, R.expected_route(snapshot),
    Equal.cong(D.Trace, Maybe<&2, D.Trace>, t => Some{t}, actual, wanted,
      final_trace(a, b, c, id, from, to, ids, units, origin, entry)),
    Equal.sym(Maybe<&2, D.Trace>, R.expected_route(snapshot), Some{wanted},
      expected_landed(b, c, jump, edge, ordinary)))

def handoff(+m: D.Snapshot, ready: {R.admitted(m) == True{} : Bool}) -> HandoffResult(m):
  D.AuthoredMap{+a, +b, +c, D.AuthoredPortal{+id, +from, +to}, +edge} = m
  handoff_with_parts(a, b, c, id, from, to, edge, E.extract(a, b, c, id, from, to, edge, ready))

def missing(+m: D.Snapshot, +id: D.TransitionId, absent: R.PortalAbsent(m, id)) ->
    {S.run_one(m, R.start_state(m), D.Transition{id}) == R.expected_missing(m, id) : D.Step}:
  D.AuthoredMap{+a, +b, +c, D.AuthoredPortal{+stored, +from, +to}, _} = m
  +cat = catalog(b, c, D.AuthoredPortal{stored, from, to})
  +key = {D.Transition{id} : D.Key}
  +origin = {D.At{D.tile(a)} : D.State}
  Equal.cong(Maybe<&2, D.Selected>, D.Step, h => S.settle(h, key, origin),
    S.select(cat, key), None{}, portal_miss(b, c, stored, from, to, id, absent))
