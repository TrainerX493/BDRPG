import Base
import ../connections.bend as C
import ../ordinary-default-162/policy.bend as G
import ../ordinary-default-162/checks.bend as F
import ../ordinary-four-way-162/port.bend as P
import ../ordinary-four-way-162/witnesses.bend as W
import ./subject.bend as S
import ./statements.bend as L

# These are the exact ordered right-hand sides of the existing checked
# #297 graph equalities. They are theorem witnesses, not another subject,
# and they are never supplied in place of the actual compiler result
# by S.run.
def checked03() -> Maybe<&2, List<&2, C.Connection>>:
  Some{[C.Connection{11n, 37n, C.OnFoot{}}, C.Connection{37n, 11n, C.OnFoot{}},
    C.Connection{37n, 92n, C.OnFoot{}}, C.Connection{92n, 37n, C.OnFoot{}}]}

def checked07() -> Maybe<&2, List<&2, C.Connection>>:
  Some{[C.Connection{211n, 237n, C.OnFoot{}}, C.Connection{237n, 211n, C.OnFoot{}},
    C.Connection{237n, 292n, C.OnFoot{}}, C.Connection{292n, 237n, C.OnFoot{}}]}

# Transport equality of the *entire* Maybe graph through the unchanged
# strict lift and state-threaded typed consumer. The second equality is
# a proved observation of the very same consumer on the checked graph.
# Neither equality is a premise of any exported law.
def transport(+actual: Maybe<&2, List<&2, C.Connection>>,
    +checked: Maybe<&2, List<&2, C.Connection>>,
    +start: P.TileId, +one: P.Key, +two: P.Key,
    +expected: Maybe<&2, List<&2, P.Step>>,
    graph_eq: {actual == checked : Maybe<&2, List<&2, C.Connection>>},
    trace_eq: {S.run_compiled(checked, start, one, two) == expected :
      Maybe<&2, List<&2, P.Step>>}) ->
    {S.run_compiled(actual, start, one, two) == expected :
      Maybe<&2, List<&2, P.Step>>}:
  Equal.trans(Maybe<&2, List<&2, P.Step>>,
    S.run_compiled(actual, start, one, two),
    S.run_compiled(checked, start, one, two), expected,
    Equal.cong(Maybe<&2, List<&2, C.Connection>>, Maybe<&2, List<&2, P.Step>>,
      graph => S.run_compiled(graph, start, one, two),
      actual, checked, graph_eq),
    trace_eq)

def observe03(start: Nat, one: P.Key, two: P.Key,
    expected: Maybe<&2, List<&2, P.Step>>,
    trace: {S.run_compiled(checked03(), W.small_id(start), one, two) == expected :
      Maybe<&2, List<&2, P.Step>>}) ->
    {S.run(F.steps03(), start, one, two) == expected :
      Maybe<&2, List<&2, P.Step>>}:
  transport(G.ordinary_default(F.steps03(), Nil{}), checked03(),
    W.small_id(start), one, two, expected, F.ord_chain03(), trace)

def observe07(start: Nat, one: P.Key, two: P.Key,
    expected: Maybe<&2, List<&2, P.Step>>,
    trace: {S.run_compiled(checked07(), W.small_id(start), one, two) == expected :
      Maybe<&2, List<&2, P.Step>>}) ->
    {S.run(F.steps07(), start, one, two) == expected :
      Maybe<&2, List<&2, P.Step>>}:
  transport(G.ordinary_default(F.steps07(), Nil{}), checked07(),
    W.small_id(start), one, two, expected, F.ord_chain07(), trace)

# Each final reflexivity witness must check the actual typed consumer
# (strict lift, W.twice, S.follow and P.current_after) on the entire
# checked graph. The ordered results are the fixed literal statements.
def L.chain03_progress():
  (observe03(11n, S.request(11n, 37n), S.request(37n, 92n),
      Some{[P.Landed{W.small_id(37n)}, P.Landed{W.small_id(92n)}]}, {==}),
   observe03(92n, S.request(92n, 37n), S.request(37n, 11n),
      Some{[P.Landed{W.small_id(37n)}, P.Landed{W.small_id(11n)}]}, {==}))

def L.chain07_progress():
  (observe07(211n, S.request(211n, 237n), S.request(237n, 292n),
      Some{[P.Landed{W.small_id(237n)}, P.Landed{W.small_id(292n)}]}, {==}),
   observe07(292n, S.request(292n, 237n), S.request(237n, 211n),
      Some{[P.Landed{W.small_id(237n)}, P.Landed{W.small_id(211n)}]}, {==}))

def L.chain03_skip_then_step():
  (observe03(11n, S.request(11n, 92n), S.request(11n, 37n),
      Some{[P.MissingLink{P.Neighbor{W.small_id(11n), W.small_id(92n)}, W.small_id(11n)},
        P.Landed{W.small_id(37n)}]}, {==}),
   observe03(92n, S.request(92n, 11n), S.request(92n, 37n),
      Some{[P.MissingLink{P.Neighbor{W.small_id(92n), W.small_id(11n)}, W.small_id(92n)},
        P.Landed{W.small_id(37n)}]}, {==}))

def L.chain07_skip_then_step():
  (observe07(211n, S.request(211n, 292n), S.request(211n, 237n),
      Some{[P.MissingLink{P.Neighbor{W.small_id(211n), W.small_id(292n)}, W.small_id(211n)},
        P.Landed{W.small_id(237n)}]}, {==}),
   observe07(292n, S.request(292n, 211n), S.request(292n, 237n),
      Some{[P.MissingLink{P.Neighbor{W.small_id(292n), W.small_id(211n)}, W.small_id(292n)},
        P.Landed{W.small_id(237n)}]}, {==}))
