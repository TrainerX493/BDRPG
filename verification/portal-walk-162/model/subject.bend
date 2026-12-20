import Base
import ./prior_r3/port.bend as P
import ./prior_r3/subject.bend as W
import ./domain.bend as D

type Catalog is Data:
  Catalog{portal: D.PortalRecord, walks: List<&2, P.Entry>}

def floor_for_r3(f: D.Floor) -> P.Floor:
  D.Floor{id, site, _} = f
  P.Floor{id, site}

def compile(m: D.Snapshot) -> Catalog:
  D.AuthoredMap{_, b, c, portal, _} = m
  # Admission requires a shared NoBoundary or Opening. For either,
  # this same-level R3 projection preserves B/C ID words and signed axes.
  # It asserts nothing about projections of excluded or unrelated edges.
  Catalog{portal, W.compile([floor_for_r3(b), floor_for_r3(c)])}

def same_transition(a: D.TransitionId, b: D.TransitionId) -> Bool:
  D.TransitionId{x} = a
  D.TransitionId{y} = b
  Cmp.is_eq(Word.cmp(64n, x, y))

def portal_if(matched: Bool, stored: D.TransitionId, from: P.TileId,
    to: P.TileId) -> Maybe<&2, D.Selected>:
  match matched:
    case False{}:
      None{}
    case True{}:
      Some{D.Link{D.Transition{stored}, from, to, D.ViaPortal{}}}

def portal_at(p: D.PortalRecord, id: D.TransitionId) -> Maybe<&2, D.Selected>:
  D.AuthoredPortal{+stored, from, to} = p
  portal_if(same_transition(stored, id), stored, from, to)

def walk_readback(row: Maybe<&2, P.Entry>) -> Maybe<&2, D.Selected>:
  match row:
    case None{}:
      None{}
    case Some{P.Entry{P.Neighbor{ks, kd}, from, to, P.Walk{}}}:
      Some{D.Link{D.Neighbor{ks, kd}, from, to, D.Walk{}}}

def select(cat: Catalog, key: D.Key) -> Maybe<&2, D.Selected>:
  match cat key:
    case Catalog{p, _} D.Transition{id}:
      portal_at(p, id)
    case Catalog{_, walks} D.Neighbor{u, v}:
      walk_readback(W.find_link(walks, P.Neighbor{u, v}))

def settle_selected(here: Bool, +row: D.Selected, current: P.TileId) -> D.Step:
  match here:
    case False{}:
      D.WrongOrigin{row, D.At{current}}
    case True{}:
      D.Landed{row, D.At{D.destination(row)}}

def settle(hit: Maybe<&2, D.Selected>, key: D.Key, state: D.State) -> D.Step:
  match hit:
    case None{}:
      D.MissingLink{key, state}
    case Some{+row}:
      D.At{+current} = state
      settle_selected(P.same_tile(D.source(row), current), row, current)

def follow(cat: Catalog, +key: D.Key, state: D.State) -> D.Step:
  settle(select(cat, key), key, state)

def follow_two(+cat: Catalog, start: D.State, first: D.Key, second: D.Key) -> D.Trace:
  +actual = follow(cat, first, start)
  D.TwoSteps{actual, follow(cat, second, D.state_after(actual))}

def run(m: D.Snapshot, start: D.State, first: D.Key, second: D.Key) -> D.Trace:
  follow_two(compile(m), start, first, second)

def run_one(m: D.Snapshot, start: D.State, key: D.Key) -> D.Step:
  follow(compile(m), key, start)
