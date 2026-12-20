import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../wall-height-160/approved/apply_port.bend as P
import ./common.bend as O
import ./books.bend as B
import ./reference.bend as R
import ./proof-step-invariants.bend as S
import ./proof-paired-ledger.bend as A

# A relational frame; its projections are only used in proofs about the real states.
type FramePair is Data:
  AlignedFrame{height: U32, b3_raw: Nat, reference_raw: Nat, reference_frame: Nat}

def ReferenceFrame(frame: FramePair) -> K.Frame:
  AlignedFrame{h, _, ref, serial} = frame
  K.HeightFrame{K.LogicalFrame{serial}, K.DisplayedRevision{ref}, h}

def reference_frames(frames: List<&2, FramePair>) -> List<&2, K.Frame>:
  match frames:
    case Nil{}:
      Nil{}
    case head <> tail:
      ReferenceFrame(head) <> reference_frames(tail)

def book_delta(older: FramePair, newer: FramePair) -> P.UndoEntry:
  AlignedFrame{oh, old_raw, _, _} = older
  AlignedFrame{nh, new_raw, _, _} = newer
  P.HeightEntry{U32.to_nat(oh), U32.to_nat(nh), old_raw, new_raw}

def past_deltas(frames: List<&2, FramePair>, current: FramePair) -> List<&2, P.UndoEntry>:
  match frames:
    case Nil{}:
      Nil{}
    case +head <> tail:
      book_delta(head, current) <> past_deltas(tail, head)

def future_deltas(frames: List<&2, FramePair>, current: FramePair) -> List<&2, P.UndoEntry>:
  match frames:
    case Nil{}:
      Nil{}
    case +head <> tail:
      book_delta(current, head) <> future_deltas(tail, head)

def FrameNames(frame: FramePair, issued: List<&2, A.IssuedPair>) -> Type:
  AlignedFrame{_, l, r, _} = frame
  A.NamesSameIssuance(l, r, issued)

def ListNames(frames: List<&2, FramePair>, +issued: List<&2, A.IssuedPair>) -> Type:
  match frames:
    case Nil{}:
      Unit
    case head <> tail:
      Pair(FrameNames(head, issued), ListNames(tail, issued))

def duplicate_bit_equality(-a: Bool, -b: Bool, same: {a == b : Bool}) ->
    Pair({a == b : Bool}, {a == b : Bool}):
  %same : Pair({a == _ : Bool}, {a == _ : Bool})
  ({==}, {==})

def duplicated_hits(-l: Nat, -r: Nat, -left: Nat, -right: Nat, -tail: List<&2, A.IssuedPair>,
    hits_l: Pair({Nat.is_eq(l, left) == True{} : Bool}, {Nat.is_eq(l, left) == True{} : Bool}),
    hits_r: Pair({Nat.is_eq(r, right) == True{} : Bool}, {Nat.is_eq(r, right) == True{} : Bool})) ->
    Pair(A.NamesSameIssuance(left, right, A.SameIssuance{l, r} <> tail),
      A.NamesSameIssuance(left, right, A.SameIssuance{l, r} <> tail)):
  (a, b) = hits_l
  (c, d) = hits_r
  (Inl{(a, c)}, Inl{(b, d)})

def duplicated_misses(-l: Nat, -r: Nat, -left: Nat, -right: Nat, -tail: List<&2, A.IssuedPair>,
    misses_l: Pair({Nat.is_eq(l, left) == False{} : Bool}, {Nat.is_eq(l, left) == False{} : Bool}),
    misses_r: Pair({Nat.is_eq(r, right) == False{} : Bool}, {Nat.is_eq(r, right) == False{} : Bool}),
    retained: Pair(A.NamesSameIssuance(left, right, tail), A.NamesSameIssuance(left, right, tail))) ->
    Pair(A.NamesSameIssuance(left, right, A.SameIssuance{l, r} <> tail),
      A.NamesSameIssuance(left, right, A.SameIssuance{l, r} <> tail)):
  (a, b) = misses_l
  (c, d) = misses_r
  (p1, p2) = retained
  (Inr{((a, c), p1)}, Inr{((b, d), p2)})

def duplicate_names(+issued: List<&2, A.IssuedPair>, -left: Nat, -right: Nat,
    p: A.NamesSameIssuance(left, right, issued)) ->
    Pair(A.NamesSameIssuance(left, right, issued), A.NamesSameIssuance(left, right, issued)):
  match issued:
    case Nil{}:
      Empty.absurd(Pair(A.NamesSameIssuance(left, right, issued), A.NamesSameIssuance(left, right, issued)), p)
    case A.SameIssuance{l, r} <> tail:
      match p:
        case Inl{(ok_l, ok_r)}:
          duplicated_hits(l, r, left, right, tail,
            duplicate_bit_equality(Nat.is_eq(l, left), True{}, ok_l),
            duplicate_bit_equality(Nat.is_eq(r, right), True{}, ok_r))
        case Inr{((miss_l, miss_r), rest)}:
          duplicated_misses(l, r, left, right, tail,
            duplicate_bit_equality(Nat.is_eq(l, left), False{}, miss_l),
            duplicate_bit_equality(Nat.is_eq(r, right), False{}, miss_r),
            duplicate_names(tail, left, right, rest))

def repeat_frame_names(frame: FramePair, issued: List<&2, A.IssuedPair>, p: FrameNames(frame, issued)) ->
    Pair(FrameNames(frame, issued), FrameNames(frame, issued)):
  AlignedFrame{_, l, r, _} = frame
  duplicate_names(issued, l, r, p)

def book_point(+key: Nat, frame: FramePair, issued: List<&2, A.IssuedPair>) -> Maybe<&2, O.Point>:
  AlignedFrame{h, l, _, _} = frame
  O.point(U32.to_nat(h), key, l, A.raw_ledgers(issued, True{}))

def reference_point(key: Nat, frame: FramePair, issued: List<&2, A.IssuedPair>) -> Maybe<&2, O.Point>:
  R.frame(key, ReferenceFrame(frame), A.raw_ledgers(issued, False{}))

def points_agree(+frame: FramePair, +key: Nat, +issued: List<&2, A.IssuedPair>,
    aligned: FrameNames(frame, issued)) ->
    {book_point(key, frame, issued) == reference_point(key, frame, issued) : Maybe<&2, O.Point>}:
  AlignedFrame{+h, +l, +r, _} = frame
  Equal.cong(Maybe<&2, O.Label>, Maybe<&2, O.Point>, name => S.point_from_label(U32.to_nat(h), name),
    O.label(A.raw_ledgers(issued, True{}), key, l), O.label(A.raw_ledgers(issued, False{}), key, r),
    A.labels_align(issued, key, l, r, aligned))

def observe_edge(older: Maybe<&2, O.Point>, newer: Maybe<&2, O.Point>) -> Maybe<&2, O.Edge>:
  do Maybe<&2, O.Edge>:
    left : O.Point <- older
    right : O.Point <- newer
    return O.FromTo{left, right}

def edges_agree(+older: FramePair, +newer: FramePair, +key: Nat, +issued: List<&2, A.IssuedPair>,
    old_name: FrameNames(older, issued), new_name: FrameNames(newer, issued)) ->
    {B.named_edge(book_delta(older, newer), key, A.raw_ledgers(issued, True{})) ==
      R.edge(key, ReferenceFrame(older), ReferenceFrame(newer), A.raw_ledgers(issued, False{})) :
      Maybe<&2, O.Edge>}:
  match older newer:
    case AlignedFrame{+oh, +ol, +orr, +oi} AlignedFrame{+nh, +nl, +nrr, +ni}:
      +older_pair = {AlignedFrame{oh, ol, orr, oi} : FramePair}
      +newer_pair = {AlignedFrame{nh, nl, nrr, ni} : FramePair}
      -a0 = book_point(key, older_pair, issued)
      -a1 = reference_point(key, older_pair, issued)
      -b0 = book_point(key, newer_pair, issued)
      -b1 = reference_point(key, newer_pair, issued)
      Equal.trans(Maybe<&2, O.Edge>, observe_edge(a0, b0), observe_edge(a1, b0), observe_edge(a1, b1),
        Equal.cong(Maybe<&2, O.Point>, Maybe<&2, O.Edge>, end => observe_edge(end, b0), a0, a1,
          points_agree(older_pair, key, issued, old_name)),
        Equal.cong(Maybe<&2, O.Point>, Maybe<&2, O.Edge>, end => observe_edge(a1, end), b0, b1,
          points_agree(newer_pair, key, issued, new_name)))

def cons_observed(edge: Maybe<&2, O.Edge>, tail: Maybe<&2, List<&2, O.Edge>>) ->
    Maybe<&2, List<&2, O.Edge>>:
  do Maybe<&2, List<&2, O.Edge>>:
    e : O.Edge <- edge
    es : List<&2, O.Edge> <- tail
    return e <> es

def cons_agrees(-a: Maybe<&2, O.Edge>, -b: Maybe<&2, O.Edge>,
    -as_tail: Maybe<&2, List<&2, O.Edge>>, -bs_tail: Maybe<&2, List<&2, O.Edge>>,
    head: {a == b : Maybe<&2, O.Edge>}, tail: {as_tail == bs_tail : Maybe<&2, List<&2, O.Edge>>}) ->
    {cons_observed(a, as_tail) == cons_observed(b, bs_tail) : Maybe<&2, List<&2, O.Edge>>}:
  Equal.trans(Maybe<&2, List<&2, O.Edge>>, cons_observed(a, as_tail), cons_observed(b, as_tail),
    cons_observed(b, bs_tail),
    Equal.cong(Maybe<&2, O.Edge>, Maybe<&2, List<&2, O.Edge>>, e => cons_observed(e, as_tail), a, b, head),
    Equal.cong(Maybe<&2, List<&2, O.Edge>>, Maybe<&2, List<&2, O.Edge>>,
      rest => cons_observed(b, rest), as_tail, bs_tail, tail))

def use_repeat(-T: Type, -Z: Type, f: T -> T -> Z, copies: Pair(T, T)) -> Z:
  (first, next) = copies
  f(first, next)

def PastViewSame(-frames: List<&2, FramePair>, -now: FramePair, -key: Nat,
    -issued: List<&2, A.IssuedPair>) -> Type:
  {B.named_edges(past_deltas(frames, now), key, A.raw_ledgers(issued, True{})) ==
    R.past_edges(reference_frames(frames), ReferenceFrame(now), key, A.raw_ledgers(issued, False{})) :
    Maybe<&2, List<&2, O.Edge>>}

def FutureViewSame(-frames: List<&2, FramePair>, -now: FramePair, -key: Nat,
    -issued: List<&2, A.IssuedPair>) -> Type:
  {B.named_edges(future_deltas(frames, now), key, A.raw_ledgers(issued, True{})) ==
    R.future_edges(reference_frames(frames), ReferenceFrame(now), key, A.raw_ledgers(issued, False{})) :
    Maybe<&2, List<&2, O.Edge>>}

def past_projection_agrees(+frames: List<&2, FramePair>, +now: FramePair, +key: Nat,
    +issued: List<&2, A.IssuedPair>, here: FrameNames(now, issued), each: ListNames(frames, issued)) ->
    PastViewSame(frames, now, key, issued):
  match frames:
    case Nil{}:
      {==}
    case +head <> +tail:
      (first, rest) = each
      use_repeat(FrameNames(head, issued), PastViewSame(frames, now, key, issued),
        edge_name => next_name => cons_agrees(
          B.named_edge(book_delta(head, now), key, A.raw_ledgers(issued, True{})),
          R.edge(key, ReferenceFrame(head), ReferenceFrame(now), A.raw_ledgers(issued, False{})),
          B.named_edges(past_deltas(tail, head), key, A.raw_ledgers(issued, True{})),
          R.past_edges(reference_frames(tail), ReferenceFrame(head), key, A.raw_ledgers(issued, False{})),
          edges_agree(head, now, key, issued, edge_name, here),
          past_projection_agrees(tail, head, key, issued, next_name, rest)),
        repeat_frame_names(head, issued, first))

def future_projection_agrees(+frames: List<&2, FramePair>, +now: FramePair, +key: Nat,
    +issued: List<&2, A.IssuedPair>, here: FrameNames(now, issued), each: ListNames(frames, issued)) ->
    FutureViewSame(frames, now, key, issued):
  match frames:
    case Nil{}:
      {==}
    case +head <> +tail:
      (first, rest) = each
      use_repeat(FrameNames(head, issued), FutureViewSame(frames, now, key, issued),
        edge_name => next_name => cons_agrees(
          B.named_edge(book_delta(now, head), key, A.raw_ledgers(issued, True{})),
          R.edge(key, ReferenceFrame(now), ReferenceFrame(head), A.raw_ledgers(issued, False{})),
          B.named_edges(future_deltas(tail, head), key, A.raw_ledgers(issued, True{})),
          R.future_edges(reference_frames(tail), ReferenceFrame(head), key, A.raw_ledgers(issued, False{})),
          edges_agree(now, head, key, issued, here, edge_name),
          future_projection_agrees(tail, head, key, issued, next_name, rest)),
        repeat_frame_names(head, issued, first))

# The existing 50 budget can be instantiated here; no Redo cap is added.
def past_prefix_commutes(+cap: Nat, +frames: List<&2, FramePair>, +now: FramePair) ->
    {past_deltas(List.take(&2, FramePair, frames, cap), now) ==
      List.take(&2, P.UndoEntry, past_deltas(frames, now), cap) : List<&2, P.UndoEntry>}:
  match cap frames:
    case 0n Nil{}:
      {==}
    case 0n _ <> _:
      {==}
    case 1n+n Nil{}:
      {==}
    case 1n+n +head <> +tail:
      Equal.cong(List<&2, P.UndoEntry>, List<&2, P.UndoEntry>, more => book_delta(head, now) <> more,
        past_deltas(List.take(&2, FramePair, tail, n), head),
        List.take(&2, P.UndoEntry, past_deltas(tail, head), n),
        past_prefix_commutes(n, tail, head))
