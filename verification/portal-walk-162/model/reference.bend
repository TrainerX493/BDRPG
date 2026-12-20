import Base
import ./prior_r3/port.bend as P
import ./prior_r3/reference.bend as A
import ./domain.bend as D

# Reference uses authored positions and the unchanged, independent
# R3 natural-distance definition; it imports no subject module.
def same_level(a: D.Floor, b: D.Floor) -> Bool:
  D.Floor{_, _, D.Level{l}} = a
  D.Floor{_, _, D.Level{h}} = b
  Nat.is_eq(l, h)

def side_pair(+a: D.Floor, +b: D.Floor) -> Bool:
  same_level(a, b) && Nat.is_eq(A.cell_distance(D.site(a), D.site(b)), 1n)

# Eligibility is read from authored boundary data, never inferred from
# clearance, standing, or a subject step.
def ordinary_edge(edge: D.SharedEdge) -> Bool:
  match edge:
    case D.NoBoundary{}:
      True{}
    case D.Opening{}:
      True{}
    case D.Wall{}:
      False{}
    case D.Door{}:
      False{}

def ordinary_pair(a: D.Floor, b: D.Floor, edge: D.SharedEdge) -> Bool:
  side_pair(a, b) && ordinary_edge(edge)

def distinct_tiles(+a: D.Floor, +b: D.Floor, +c: D.Floor) -> Bool:
  Bool.not(P.same_tile(D.tile(a), D.tile(b))) &&
    Bool.not(P.same_tile(D.tile(a), D.tile(c))) &&
    Bool.not(P.same_tile(D.tile(b), D.tile(c)))

def admitted(m: D.Snapshot) -> Bool:
  D.AuthoredMap{+a, +b, +c, D.AuthoredPortal{_, from, to}, edge} = m
  distinct_tiles(a, b, c) &&
    Bool.not(same_level(a, b)) && ordinary_pair(b, c, edge) &&
    Nat.is_gt(A.cell_distance(D.site(a), D.site(b)), 1n) &&
    Nat.is_gt(A.cell_distance(D.site(a), D.site(c)), 1n) &&
    P.same_tile(from, D.tile(a)) && P.same_tile(to, D.tile(b))

def stipulated(g: D.Given) -> Bool:
  D.Conditions{a, b, c, endpoints, clear, ordinary} = g
  a && b && c && endpoints && clear && ordinary

def portal_id(m: D.Snapshot) -> D.TransitionId:
  D.AuthoredMap{_, _, _, D.AuthoredPortal{id, _, _}, _} = m
  id

def portal_request(m: D.Snapshot) -> D.Key:
  D.Transition{portal_id(m)}

def walk_request(m: D.Snapshot) -> D.Key:
  D.AuthoredMap{_, b, c, _, _} = m
  D.Neighbor{D.tile(b), D.tile(c)}

def expected_if(eligible: Bool, b: D.Floor, c: D.Floor,
    jump: D.PortalRecord) -> Maybe<&2, D.Trace>:
  match eligible:
    case False{}:
      None{}
    case True{}:
      D.AuthoredPortal{id, from, +to} = jump
      +u = D.tile(b)
      +v = D.tile(c)
      Some{D.TwoSteps{
        D.Landed{D.Link{D.Transition{id}, from, to, D.ViaPortal{}}, D.At{to}},
        D.Landed{D.Link{D.Neighbor{u, v}, u, v, D.Walk{}}, D.At{v}}}}

def expected_route(m: D.Snapshot) -> Maybe<&2, D.Trace>:
  D.AuthoredMap{_, +b, +c, jump, edge} = m
  expected_if(ordinary_pair(b, c, edge), b, c, jump)

# Absence is structural inequality of the full typed ID, not the
# result of a subject comparator, a missing link, or a fixture ID.
def PortalAbsent(-m: D.Snapshot, -id: D.TransitionId) -> Type:
  {id == portal_id(m) : D.TransitionId} -> Empty

def start_state(m: D.Snapshot) -> D.State:
  D.AuthoredMap{a, _, _, _, _} = m
  D.At{D.tile(a)}

def expected_missing(m: D.Snapshot, id: D.TransitionId) -> D.Step:
  D.MissingLink{D.Transition{id}, start_state(m)}
