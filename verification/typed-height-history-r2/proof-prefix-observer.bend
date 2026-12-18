import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ./common.bend as O
import ./reference.bend as R

# Normalize only the actual raw #183 rows. Neither traversal nor ghost
# projection takes a row or a state from the composed side.
def convert_rows(raw: List<&2, Q.OrderedObservation>) -> Maybe<&2, List<&2, K.Row>>:
  K.traverse(Q.OrderedObservation, K.Row, R183.row, raw)

def normalize_projected(raw: Maybe<&2, List<&2, K.Row>>, ghost: Maybe<&2, List<&2, R.Ghost>>) ->
    Maybe<&2, List<&2, O.Row>>:
  Maybe.bind(&2, List<&2, K.Row>, List<&2, O.Row>, raw, rows => R.project_rows(rows, ghost))

def normalize_ref(raw: Maybe<&2, List<&2, Q.OrderedObservation>>, ghost: Maybe<&2, List<&2, R.Ghost>>) ->
    Maybe<&2, List<&2, O.Row>>:
  Maybe.bind(&2, List<&2, Q.OrderedObservation>, List<&2, O.Row>, raw,
    rows => normalize_projected(convert_rows(rows), ghost))

def prepend_converted(head: Maybe<&2, K.Row>, tail: Maybe<&2, List<&2, K.Row>>) ->
    Maybe<&2, List<&2, K.Row>>:
  do Maybe<&2, List<&2, K.Row>>:
    row : K.Row <- head
    rest : List<&2, K.Row> <- tail
    return row <> rest

def after_converted_head(head: Maybe<&2, K.Row>, rest: Maybe<&2, List<&2, K.Row>>, prior: List<&2, R.Ghost>) ->
    Maybe<&2, List<&2, O.Row>>:
  normalize_projected(prepend_converted(head, rest), Some{prior})

def row_join_without_tail(+row: Maybe<&2, O.Row>) ->
    {R.join_row(row, None{}) == None{} : Maybe<&2, List<&2, O.Row>>}:
  match row:
    case None{}:
      {==}
    case Some{_}:
      {==}

# Only the proof-local expression for the actual cons branch. Both
# components use the native projectors with the identical supplied ledger.
def projected_cons(row: K.Row, prior: List<&2, R.Ghost>, rest: List<&2, K.Row>,
    +ledger: Maybe<&2, List<&2, R.Ghost>>) -> Maybe<&2, List<&2, O.Row>>:
  R.join_row(R.project_row(row, prior, ledger), R.project_rows(rest, ledger))

def ConvertedHeadStep(-rest: Maybe<&2, List<&2, K.Row>>, -row: K.Row, -prior: List<&2, R.Ghost>,
    -next: List<&2, R.Ghost>) -> Type:
  {after_converted_head(Some{row}, rest, prior) ==
    R.join_row(R.project_row(row, prior, Some{next}), normalize_projected(rest, Some{next})) :
    Maybe<&2, List<&2, O.Row>>}

def after_converted_head_step(+rest: Maybe<&2, List<&2, K.Row>>, +row: K.Row, +prior: List<&2, R.Ghost>,
    +next: List<&2, R.Ghost>, ghost_ok: {R.after_ghost(row, prior) == Some{next} :
      Maybe<&2, List<&2, R.Ghost>>}) -> ConvertedHeadStep(rest, row, prior, next):
  match rest:
    case None{}:
      Equal.sym(Maybe<&2, List<&2, O.Row>>,
        R.join_row(R.project_row(row, prior, Some{next}), None{}), None{},
        row_join_without_tail(R.project_row(row, prior, Some{next})))
    case Some{+tail}:
      Equal.cong(Maybe<&2, List<&2, R.Ghost>>, Maybe<&2, List<&2, O.Row>>,
        actual_next => projected_cons(row, prior, tail, actual_next),
        R.after_ghost(row, prior), Some{next}, ghost_ok)

def NormalizeRefPush(-qrow: Q.OrderedObservation, -raw_tail: Maybe<&2, List<&2, Q.OrderedObservation>>,
    -krow: K.Row, -prior: List<&2, R.Ghost>, -next: List<&2, R.Ghost>) -> Type:
  {normalize_ref(Q.push_observation(Some{qrow}, raw_tail), Some{prior}) ==
    R.join_row(R.project_row(krow, prior, Some{next}), normalize_ref(raw_tail, Some{next})) :
    Maybe<&2, List<&2, O.Row>>}

def normalize_ref_push(+qrow: Q.OrderedObservation, +raw_tail: Maybe<&2, List<&2, Q.OrderedObservation>>,
    +krow: K.Row, +prior: List<&2, R.Ghost>, +next: List<&2, R.Ghost>,
    row_ok: {R183.row(qrow) == Some{krow} : Maybe<&2, K.Row>},
    ghost_ok: {R.after_ghost(krow, prior) == Some{next} : Maybe<&2, List<&2, R.Ghost>>}) ->
    NormalizeRefPush(qrow, raw_tail, krow, prior, next):
  match raw_tail:
    case None{}:
      Equal.sym(Maybe<&2, List<&2, O.Row>>,
        R.join_row(R.project_row(krow, prior, Some{next}), None{}), None{},
        row_join_without_tail(R.project_row(krow, prior, Some{next})))
    case Some{+tail}:
      Equal.trans(Maybe<&2, List<&2, O.Row>>,
        normalize_ref(Some{qrow <> tail}, Some{prior}),
        after_converted_head(Some{krow}, convert_rows(tail), prior),
        R.join_row(R.project_row(krow, prior, Some{next}), normalize_ref(Some{tail}, Some{next})),
        Equal.cong(Maybe<&2, K.Row>, Maybe<&2, List<&2, O.Row>>,
          converted => after_converted_head(converted, convert_rows(tail), prior),
          R183.row(qrow), Some{krow}, row_ok),
        after_converted_head_step(convert_rows(tail), krow, prior, next, ghost_ok))

def input_roundtrip(+input: K.Input) ->
    {R183.observed_input(R183.input(input)) == Some{input} : Maybe<&2, K.Input>}:
  match input:
    case K.SettledOpen{_}:
      {==}
    case K.AlreadyActive{_, K.TypedHeight{_}}:
      {==}
    case K.AlreadyActive{_, K.TypedUndo{}}:
      {==}
    case K.AlreadyActive{_, K.TypedRedo{}}:
      {==}
