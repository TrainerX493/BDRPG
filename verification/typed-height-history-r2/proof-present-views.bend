import Base
import ../wall-height-160/approved/apply_port.bend as P
import ./common.bend as O
import ./books.bend as B
import ./proof-ledger.bend as L
import ./proof-step-invariants.bend as S
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-map-relation.bend as M

# A constructive present result, not an equation allowing None on both sides.
def Present(-T: Data, -out: Maybe<&2, T>) -> Type:
  &value: T -> {out == Some{value} : Maybe<&2, T>}

def present_value(-T: Data, value: T) -> Present(T, Some{value}):
  (value, {==})

def carry_present(-T: Data, -whole: Maybe<&2, T>, -part: Maybe<&2, T>,
    same: {whole == part : Maybe<&2, T>}, p: Present(T, part)) -> Present(T, whole):
  (+v, seen) = p
  (v, Equal.trans(Maybe<&2, T>, whole, part, Some{v}, same, seen))

def bind_present(-U: Data, -V: Data, -part: Maybe<&2, U>, -then: U -> Maybe<&2, V>,
    h: Present(U, part), next: @v: U -> Present(V, then(v))) ->
    Present(V, Maybe.bind(&2, U, V, part, then)):
  (+v, seen) = h
  carry_present(V, Maybe.bind(&2, U, V, part, then), then(v),
    Equal.cong(Maybe<&2, U>, Maybe<&2, V>, obs => Maybe.bind(&2, U, V, obs, then),
      part, Some{v}, seen), next(v))

def left_label_present(+issued: List<&2, A.IssuedPair>, +key: Nat, +left: Nat, -right: Nat,
    aligned: A.NamesSameIssuance(left, right, issued)) ->
    Present(O.Label, O.label(A.raw_ledgers(issued, True{}), key, left)):
  match issued:
    case Nil{}:
      Empty.absurd(Present(O.Label, O.label(A.raw_ledgers(issued, True{}), key, left)), aligned)
    case A.SameIssuance{+l, _} <> +tail:
      match aligned:
        case Inl{(left_hit, _)}:
          (O.AtCommit{key, List.length(&2, A.IssuedPair, tail)},
            A.first_pair_label(tail, key, l, left, True{}, left_hit))
        case Inr{((left_miss, _), earlier)}:
          carry_present(O.Label, O.label(l <> A.raw_ledgers(tail, True{}), key, left),
            O.label(A.raw_ledgers(tail, True{}), key, left),
            L.older_label_stable(A.raw_ledgers(tail, True{}), key, left, l, left_miss),
            left_label_present(tail, key, left, right, earlier))

def book_point_present(+key: Nat, +frame: H.FramePair, +issued: List<&2, A.IssuedPair>,
    aligned: H.FrameNames(frame, issued)) -> Present(O.Point, H.book_point(key, frame, issued)):
  H.AlignedFrame{+h, +l, r, _} = frame
  bind_present(O.Label, O.Point, O.label(A.raw_ledgers(issued, True{}), key, l),
    revision => Some{O.AtHeight{U32.to_nat(h), revision}}, left_label_present(issued, key, l, r, aligned),
    revision => present_value(O.Point, O.AtHeight{U32.to_nat(h), revision}))

def edge_from_present(-old: Maybe<&2, O.Point>, -new: Maybe<&2, O.Point>,
    a: Present(O.Point, old), b: Present(O.Point, new)) -> Present(O.Edge, H.observe_edge(old, new)):
  bind_present(O.Point, O.Edge, old,
    before => Maybe.bind(&2, O.Point, O.Edge, new, after => Some{O.FromTo{before, after}}),
    a, +before => bind_present(O.Point, O.Edge, new, after => Some{O.FromTo{before, after}}, b,
      after => present_value(O.Edge, O.FromTo{before, after})))

def book_edge_present(+old: H.FramePair, +new: H.FramePair, +key: Nat, +issued: List<&2, A.IssuedPair>,
    a: H.FrameNames(old, issued), b: H.FrameNames(new, issued)) ->
    Present(O.Edge, B.named_edge(H.book_delta(old, new), key, A.raw_ledgers(issued, True{}))):
  match old new:
    case H.AlignedFrame{oh, ol, orr, oi} H.AlignedFrame{nh, nl, nrr, ni}:
      +older = {H.AlignedFrame{oh, ol, orr, oi} : H.FramePair}
      +newer = {H.AlignedFrame{nh, nl, nrr, ni} : H.FramePair}
      edge_from_present(H.book_point(key, older, issued), H.book_point(key, newer, issued),
        book_point_present(key, older, issued, a), book_point_present(key, newer, issued, b))

def list_from_present(-head: Maybe<&2, O.Edge>, -tail: Maybe<&2, List<&2, O.Edge>>,
    h: Present(O.Edge, head), t: Present(List<&2, O.Edge>, tail)) ->
    Present(List<&2, O.Edge>, H.cons_observed(head, tail)):
  bind_present(O.Edge, List<&2, O.Edge>, head,
    edge => Maybe.bind(&2, List<&2, O.Edge>, List<&2, O.Edge>, tail, es => Some{edge <> es}),
    h, +edge => bind_present(List<&2, O.Edge>, List<&2, O.Edge>, tail, es => Some{edge <> es}, t,
      es => present_value(List<&2, O.Edge>, edge <> es)))

def PastPresent(-frames: List<&2, H.FramePair>, -now: H.FramePair, -key: Nat,
    -issued: List<&2, A.IssuedPair>) -> Type:
  Present(List<&2, O.Edge>, B.named_edges(H.past_deltas(frames, now), key, A.raw_ledgers(issued, True{})))

def FuturePresent(-frames: List<&2, H.FramePair>, -now: H.FramePair, -key: Nat,
    -issued: List<&2, A.IssuedPair>) -> Type:
  Present(List<&2, O.Edge>, B.named_edges(H.future_deltas(frames, now), key, A.raw_ledgers(issued, True{})))

def book_past_present(+frames: List<&2, H.FramePair>, +now: H.FramePair, +key: Nat,
    +issued: List<&2, A.IssuedPair>, current: H.FrameNames(now, issued), every: H.ListNames(frames, issued)) ->
    PastPresent(frames, now, key, issued):
  match frames:
    case Nil{}:
      present_value(List<&2, O.Edge>, Nil{})
    case +head <> +tail:
      (head_name, tail_names) = every
      H.use_repeat(H.FrameNames(head, issued), PastPresent(frames, now, key, issued),
        endpoint => next_endpoint => list_from_present(
          B.named_edge(H.book_delta(head, now), key, A.raw_ledgers(issued, True{})),
          B.named_edges(H.past_deltas(tail, head), key, A.raw_ledgers(issued, True{})),
          book_edge_present(head, now, key, issued, endpoint, current),
          book_past_present(tail, head, key, issued, next_endpoint, tail_names)),
        H.repeat_frame_names(head, issued, head_name))

def book_future_present(+frames: List<&2, H.FramePair>, +now: H.FramePair, +key: Nat,
    +issued: List<&2, A.IssuedPair>, current: H.FrameNames(now, issued), every: H.ListNames(frames, issued)) ->
    FuturePresent(frames, now, key, issued):
  match frames:
    case Nil{}:
      present_value(List<&2, O.Edge>, Nil{})
    case +head <> +tail:
      (head_name, tail_names) = every
      H.use_repeat(H.FrameNames(head, issued), FuturePresent(frames, now, key, issued),
        endpoint => next_endpoint => list_from_present(
          B.named_edge(H.book_delta(now, head), key, A.raw_ledgers(issued, True{})),
          B.named_edges(H.future_deltas(tail, head), key, A.raw_ledgers(issued, True{})),
          book_edge_present(now, head, key, issued, current, endpoint),
          book_future_present(tail, head, key, issued, next_endpoint, tail_names)),
        H.repeat_frame_names(head, issued, head_name))

def present_map_parts(+key: Nat, -current: Maybe<&2, O.Point>, -past: Maybe<&2, List<&2, O.Edge>>,
    -future: Maybe<&2, List<&2, O.Edge>>, +u: Bool, +r: Bool, +issued: List<&2, O.Label>,
    current_found: Present(O.Point, current), past_found: Present(List<&2, O.Edge>, past),
    future_found: Present(List<&2, O.Edge>, future)) ->
    Present(O.MapView, M.parts(key, current, past, future, u, r, issued)):
  bind_present(O.Point, O.MapView, current,
    now => Maybe.bind(&2, List<&2, O.Edge>, O.MapView, past,
      back => Maybe.bind(&2, List<&2, O.Edge>, O.MapView, future,
        ahead => Some{O.ObservedMap{key, now, back, ahead, u, r, issued}})),
    current_found, +now => bind_present(List<&2, O.Edge>, O.MapView, past,
      back => Maybe.bind(&2, List<&2, O.Edge>, O.MapView, future,
        ahead => Some{O.ObservedMap{key, now, back, ahead, u, r, issued}}),
      past_found, +back => bind_present(List<&2, O.Edge>, O.MapView, future,
        ahead => Some{O.ObservedMap{key, now, back, ahead, u, r, issued}},
        future_found, ahead => present_value(O.MapView, O.ObservedMap{key, now, back, ahead, u, r, issued}))))

def BookViewPresent(-key: Nat, -now: H.FramePair, -past: List<&2, H.FramePair>,
    -future: List<&2, H.FramePair>, -issued: List<&2, A.IssuedPair>, -flag: Bool, -other: P.Remainder) -> Type:
  Present(O.MapView, B.view_book(key, M.embedded_book(now, past, future, issued, flag, other)))

def present_map_with_three(+key: Nat, +now: H.FramePair, +past: List<&2, H.FramePair>,
    +future: List<&2, H.FramePair>, +issued: List<&2, A.IssuedPair>, -flag: Bool, -other: P.Remainder,
    point_name: H.FrameNames(now, issued), past_name: H.FrameNames(now, issued),
    future_name: H.FrameNames(now, issued), past_names: H.ListNames(past, issued),
    future_names: H.ListNames(future, issued)) -> BookViewPresent(key, now, past, future, issued, flag, other):
  match now:
    case H.AlignedFrame{h, l, r, id}:
      +current = {H.AlignedFrame{h, l, r, id} : H.FramePair}
      present_map_parts(key, H.book_point(key, current, issued),
        B.named_edges(H.past_deltas(past, current), key, A.raw_ledgers(issued, True{})),
        B.named_edges(H.future_deltas(future, current), key, A.raw_ledgers(issued, True{})),
        M.book_has_past(past, current), M.book_has_future(future, current),
        O.tags(A.raw_ledgers(issued, True{}), key), book_point_present(key, current, issued, point_name),
        book_past_present(past, current, key, issued, past_name, past_names),
        book_future_present(future, current, key, issued, future_name, future_names))

def presented_map(+key: Nat, +now: H.FramePair, +past: List<&2, H.FramePair>,
    +future: List<&2, H.FramePair>, +issued: List<&2, A.IssuedPair>, -flag: Bool, -other: P.Remainder,
    current: H.FrameNames(now, issued), past_names: H.ListNames(past, issued),
    future_names: H.ListNames(future, issued)) -> BookViewPresent(key, now, past, future, issued, flag, other):
  H.use_repeat(H.FrameNames(now, issued), BookViewPresent(key, now, past, future, issued, flag, other),
    point_name => remaining => H.use_repeat(H.FrameNames(now, issued),
      BookViewPresent(key, now, past, future, issued, flag, other),
      past_name => future_name => present_map_with_three(key, now, past, future, issued, flag, other,
        point_name, past_name, future_name, past_names, future_names),
      H.repeat_frame_names(now, issued, remaining)),
    H.repeat_frame_names(now, issued, current))
