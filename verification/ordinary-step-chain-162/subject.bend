import Base
import ../connections.bend as C
import ../ordinary-default-162/policy.bend as G
import ../ordinary-four-way-162/port.bend as P
import ../ordinary-four-way-162/witnesses.bend as W

# The ONLY inputs of interest are the two fixed three-floor #297 graphs.
# Their literal positive IDs are small, distinct, and exactly representable
# as the R3 TileId words. This adapter is not a general Nat-ID conversion.
def entry(+src: Nat, +dst: Nat) -> P.Entry:
  +u = W.small_id(src)
  +v = W.small_id(dst)
  P.Entry{P.Neighbor{u, v}, u, v, P.Walk{}}

# A malformed/nonordinary input is not interpreted as an empty graph.
# Preserve the entire directed row order and multiplicity for OnFoot only;
# any other travel kind fails the projection rather than dropping a row.
def prepend(row: C.Connection, tail: Maybe<&2, List<&2, P.Entry>>) ->
    Maybe<&2, List<&2, P.Entry>>:
  match row tail:
    case C.Connection{src, dst, C.OnFoot{}} Some{rest}:
      Some{entry(src, dst) <> rest}
    case _ _:
      None{}

def lift(rows: List<&2, C.Connection>) -> Maybe<&2, List<&2, P.Entry>>:
  match rows:
    case Nil{}:
      Some{Nil{}}
    case Con{row, rest}:
      prepend(row, lift(rest))

def run_lifted(table: Maybe<&2, List<&2, P.Entry>>,
    start: P.TileId, one: P.Key, two: P.Key) -> Maybe<&2, List<&2, P.Step>>:
  match table:
    case None{}:
      None{}
    case Some{actual}:
      Some{W.twice(actual, start, one, two)}

def run_compiled(graph: Maybe<&2, List<&2, C.Connection>>,
    start: P.TileId, one: P.Key, two: P.Key) -> Maybe<&2, List<&2, P.Step>>:
  match graph:
    case None{}:
      None{}
    case Some{rows}:
      run_lifted(lift(rows), start, one, two)

def request(src: Nat, dst: Nat) -> P.Key:
  P.Neighbor{W.small_id(src), W.small_id(dst)}

def run(fs: List<&2, C.Floor>, start: Nat, one: P.Key, two: P.Key) ->
    Maybe<&2, List<&2, P.Step>>:
  run_compiled(G.ordinary_default(fs, Nil{}), W.small_id(start), one, two)
