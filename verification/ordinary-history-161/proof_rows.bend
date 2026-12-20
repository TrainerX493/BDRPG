import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/tape_observe.bend as A
import ./approved/sources/tape_boundary.bend as B
import ./approved/sources/ordered_cursor_prefix.bend as Q
import ./approved/sources/reference_boundary.bend as R
import ./proof_views.bend as V
import ./proof_step.bend as W

def tape_row(a: Nat, rows: List<&2, V.LogicalMap>, i: K.Input, +next: W.AfterStep) -> A.Row:
  A.TapeObservation{B.input(i), A.ViewSession{a, V.views(rows)}, W.tape_reply(next),
    A.ViewSession{W.active(next), V.views(W.history(next))}}

def ref_row(a: Nat, j: Nat, n: Nat, rows: List<&2, V.LogicalMap>, i: K.Input, +next: W.AfterStep) -> Q.OrderedObservation:
  Q.ObserveStep{R.input(i), Q.snapshot(V.ref_world(a, j, n, rows)), W.ref_reply(next),
    Q.snapshot(W.ref_state(next))}

def tape_row_bind(i: T.Input, b0: Maybe<&2, A.Snapshot>, got: T.Feedback,
    a0: Maybe<&2, A.Snapshot>) -> Maybe<&2, A.Row>:
  do Maybe<&2, A.Row>:
    b : A.Snapshot <- b0
    a : A.Snapshot <- a0
    return A.TapeObservation{i, b, got, a}

def tape_row_exact(+a: Nat, -n: Nat, +rows: List<&2, V.LogicalMap>, -i: K.Input, +next: W.AfterStep) ->
    {A.read_row(B.input(i), V.tape_world(a, n, rows), W.tape_step(next)) ==
      Some{tape_row(a, rows, i, next)} : Maybe<&2, A.Row>}:
  match next:
    case W.Advanced{+to, _, n1, +r1, reply, _}:
      -before = A.read_state(V.tape_world(a, n, rows))
      -after = A.read_state(V.tape_world(to, n1, r1))
      -before_some = {Some{A.ViewSession{a, V.views(rows)}} : Maybe<&2, A.Snapshot>}
      -after_some = {Some{A.ViewSession{to, V.views(r1)}} : Maybe<&2, A.Snapshot>}
      -middle = tape_row_bind(B.input(i), before_some, reply, after)
      -goal = {Some{tape_row(a, rows, i, next)} : Maybe<&2, A.Row>}
      Equal.trans(Maybe<&2, A.Row>, A.read_row(B.input(i), V.tape_world(a, n, rows), W.tape_step(next)),
        middle, goal,
        Equal.cong(Maybe<&2, A.Snapshot>, Maybe<&2, A.Row>, b => tape_row_bind(B.input(i), b, reply, after),
          before, before_some, V.observe_state(a, n, rows)),
        Equal.cong(Maybe<&2, A.Snapshot>, Maybe<&2, A.Row>, c => tape_row_bind(B.input(i), before_some, reply, c),
          after, after_some, V.observe_state(to, n1, r1)))

def ref_row_exact(-a: Nat, -j: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>, -i: K.Input, +next: W.AfterStep) ->
    {Q.ordered_record(W.ref_step(next), V.ref_world(a, j, n, rows), R.input(i)) ==
      Some{ref_row(a, j, n, rows, i, next)} : Maybe<&2, Q.OrderedObservation>}:
  match next:
    case W.Advanced{_, _, _, _, _, _}:
      {==}

def input_matches(+i: K.Input) ->
    {R.observed_input(R.input(i)) == Some{B.actual_input(B.input(i))} : Maybe<&2, K.Input>}:
  match i:
    case K.SettledOpen{_}:
      {==}
    case K.AlreadyActive{_, K.TypedHeight{_}}:
      {==}
    case K.AlreadyActive{_, K.TypedUndo{}}:
      {==}
    case K.AlreadyActive{_, K.TypedRedo{}}:
      {==}

def row_bind(request: Maybe<&2, K.Input>, before: K.Snapshot, result: Maybe<&2, K.Decision>,
    after: K.Snapshot) -> Maybe<&2, K.Row>:
  do Maybe<&2, K.Row>:
    i : K.Input <- request
    r : K.Decision <- result
    return K.OrderedRow{i, before, r, after}

def projected_row(+a: Nat, -j: Nat, -n: Nat, +rows: List<&2, V.LogicalMap>, +i: K.Input, +next: W.AfterStep,
    result: {Some{B.feedback(W.tape_reply(next))} == R.feedback(W.ref_reply(next)) : Maybe<&2, K.Decision>}) ->
    {R.row(ref_row(a, j, n, rows, i, next)) == Some{B.row(tape_row(a, rows, i, next))} : Maybe<&2, K.Row>}:
  match next:
    case W.Advanced{_, _, _, _, _, _}:
      +to = {W.active(next) : Nat}
      +r1 = {W.history(next) : List<&2, V.LogicalMap>}
      -rq = R.observed_input(R.input(i))
      -ri = {Some{B.actual_input(B.input(i))} : Maybe<&2, K.Input>}
      -bq = R.snapshot(Q.snapshot(V.ref_world(a, j, n, rows)))
      -bi = B.snapshot(A.ViewSession{a, V.views(rows)})
      -dq = R.feedback(W.ref_reply(next))
      -di = {Some{B.feedback(W.tape_reply(next))} : Maybe<&2, K.Decision>}
      -aq = R.snapshot(Q.snapshot(W.ref_state(next)))
      -ai = B.snapshot(A.ViewSession{to, V.views(r1)})
      -x = row_bind(ri, bq, dq, aq)
      -y = row_bind(ri, bi, dq, aq)
      -z = row_bind(ri, bi, di, aq)
      -goal = {Some{B.row(tape_row(a, rows, i, next))} : Maybe<&2, K.Row>}
      p1 = Equal.cong(Maybe<&2, K.Input>, Maybe<&2, K.Row>, v => row_bind(v, bq, dq, aq), rq, ri, input_matches(i))
      p2 = Equal.cong(K.Snapshot, Maybe<&2, K.Row>, v => row_bind(ri, v, dq, aq), bq, bi,
        Equal.sym(K.Snapshot, bi, bq, V.snapshots(a, j, n, rows)))
      p3 = Equal.cong(Maybe<&2, K.Decision>, Maybe<&2, K.Row>, v => row_bind(ri, bi, v, aq), dq, di,
        Equal.sym(Maybe<&2, K.Decision>, di, dq, result))
      p4 = Equal.cong(K.Snapshot, Maybe<&2, K.Row>, v => row_bind(ri, bi, di, v), aq, ai,
        Equal.sym(K.Snapshot, ai, aq, V.snapshots(to, W.inspected(next), W.serial(next), r1)))
      Equal.trans(Maybe<&2, K.Row>, R.row(ref_row(a, j, n, rows, i, next)), x, goal, p1,
        Equal.trans(Maybe<&2, K.Row>, x, y, goal, p2, Equal.trans(Maybe<&2, K.Row>, y, z, goal, p3, p4)))

def normalize_tape(raw: Maybe<&2, List<&2, A.Row>>) -> Maybe<&2, List<&2, K.Row>>:
  match raw:
    case None{}:
      None{}
    case Some{rows}:
      Some{K.map_data(A.Row, K.Row, B.row, rows)}

def normalize_ref(raw: Maybe<&2, List<&2, Q.OrderedObservation>>) -> Maybe<&2, List<&2, K.Row>>:
  match raw:
    case None{}:
      None{}
    case Some{rows}:
      K.traverse(Q.OrderedObservation, K.Row, R.row, rows)

def join(head: Maybe<&2, K.Row>, tail: Maybe<&2, List<&2, K.Row>>) -> Maybe<&2, List<&2, K.Row>>:
  do Maybe<&2, List<&2, K.Row>>:
    a : K.Row <- head
    b : List<&2, K.Row> <- tail
    return a <> b

def join_none(+head: Maybe<&2, K.Row>) -> {join(head, None{}) == None{} : Maybe<&2, List<&2, K.Row>>}:
  match head:
    case Some{_}:
      {==}
    case None{}:
      {==}

def normalize_tape_cons(-row: A.Row, +tail: Maybe<&2, List<&2, A.Row>>) ->
    {normalize_tape(A.prepend(Some{row}, tail)) ==
      join(Some{B.row(row)}, normalize_tape(tail)) : Maybe<&2, List<&2, K.Row>>}:
  match tail:
    case None{}:
      {==}
    case Some{_}:
      {==}

def normalize_ref_cons(+row: Q.OrderedObservation, +tail: Maybe<&2, List<&2, Q.OrderedObservation>>) ->
    {normalize_ref(Q.push_observation(Some{row}, tail)) ==
      join(R.row(row), normalize_ref(tail)) : Maybe<&2, List<&2, K.Row>>}:
  match tail:
    case None{}:
      Equal.sym(Maybe<&2, List<&2, K.Row>>, join(R.row(row), None{}), None{}, join_none(R.row(row)))
    case Some{_}:
      {==}
