import Base
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/tape_observe.bend as A

# Proof-only representation: reconstitute the physical oldest-first tape
# from a logical next-first past, a current frame, and a next-first future.
def physical(past: List<&2, T.Frame>, now: T.Frame,
    future: List<&2, T.Frame>) -> List<&2, T.Frame>:
  List.reverse.go(&2, T.Frame, past, now <> future)

def depth(past: List<&2, T.Frame>) -> Nat:
  List.length(&2, T.Frame, past)

def tape(k: Nat, d: U32, +past: List<&2, T.Frame>, now: T.Frame,
    future: List<&2, T.Frame>) -> T.MapTape:
  T.StoredTape{k, d, physical(past, now, future), depth(past)}

def advance(parts: Maybe<&2, A.Parts>) -> Maybe<&2, A.Parts>:
  match parts:
    case Some{A.SplitTape{past, now, n <> future}}:
      Some{A.SplitTape{now <> past, n, future}}
    case _:
      None{}

def split_advance(+fs: List<&2, T.Frame>, +i: Nat, +past: List<&2, T.Frame>) ->
    {A.split_tape(fs, 1n+i, past) == advance(A.split_tape(fs, i, past)) : Maybe<&2, A.Parts>}:
  match fs i:
    case Nil{} _:
      {==}
    case _ <> Nil{} 0n:
      {==}
    case _ <> _ <> _ 0n:
      {==}
    case f <> rest 1n+k:
      split_advance(rest, k, f <> past)

def split_image(+past: List<&2, T.Frame>, +now: T.Frame, +future: List<&2, T.Frame>,
    +acc: List<&2, T.Frame>) ->
    {A.split_tape(physical(past, now, future), depth(past), acc) ==
      Some{A.SplitTape{List.append(&2, T.Frame, past, acc), now, future}} : Maybe<&2, A.Parts>}:
  match past:
    case Nil{}:
      {==}
    case +f <> +rest:
      +fs = physical(rest, f, now <> future)
      +i = depth(rest)
      -before = A.split_tape(fs, i, acc)
      -witness = {Some{A.SplitTape{List.append(&2, T.Frame, rest, acc), f, now <> future}} : Maybe<&2, A.Parts>}
      Equal.trans(Maybe<&2, A.Parts>, A.split_tape(fs, 1n+i, acc), advance(before), advance(witness),
        split_advance(fs, i, acc),
        Equal.cong(Maybe<&2, A.Parts>, Maybe<&2, A.Parts>, advance, before, witness,
          split_image(rest, f, now <> future, acc)))

def here(parts: Maybe<&2, A.Parts>) -> Maybe<&2, T.Frame>:
  match parts:
    case Some{A.SplitTape{_, now, _}}:
      Some{now}
    case None{}:
      None{}

def frame_agrees(+fs: List<&2, T.Frame>, +i: Nat, past: List<&2, T.Frame>) ->
    {T.frame_at(fs, i) == here(A.split_tape(fs, i, past)) : Maybe<&2, T.Frame>}:
  match fs i:
    case Nil{} _:
      {==}
    case _ <> _ 0n:
      {==}
    case f <> rest 1n+k:
      frame_agrees(rest, k, f <> past)

def current_image(+past: List<&2, T.Frame>, +now: T.Frame, +future: List<&2, T.Frame>) ->
    {T.frame_at(physical(past, now, future), depth(past)) == Some{now} : Maybe<&2, T.Frame>}:
  +fs = physical(past, now, future)
  +i = depth(past)
  -parts = A.split_tape(fs, i, Nil{})
  -witness = {Some{A.SplitTape{List.append(&2, T.Frame, past, Nil{}), now, future}} : Maybe<&2, A.Parts>}
  Equal.trans(Maybe<&2, T.Frame>, T.frame_at(fs, i), here(parts), Some{now},
    frame_agrees(fs, i, Nil{}),
    Equal.cong(Maybe<&2, A.Parts>, Maybe<&2, T.Frame>, here, parts, witness,
      split_image(past, now, future, Nil{})))

def next_of(parts: Maybe<&2, A.Parts>) -> Maybe<&2, T.Frame>:
  match parts:
    case Some{A.SplitTape{_, _, ahead}}:
      List.head(&2, T.Frame, ahead)
    case None{}:
      None{}

def frame_ahead(+fs: List<&2, T.Frame>, +i: Nat, past: List<&2, T.Frame>) ->
    {T.frame_at(fs, 1n+i) == next_of(A.split_tape(fs, i, past)) : Maybe<&2, T.Frame>}:
  match fs i:
    case Nil{} _:
      {==}
    case _ <> Nil{} 0n:
      {==}
    case _ <> _ <> _ 0n:
      {==}
    case f <> rest 1n+k:
      frame_ahead(rest, k, f <> past)

def ahead_image(+past: List<&2, T.Frame>, +now: T.Frame, +future: List<&2, T.Frame>) ->
    {T.frame_at(physical(past, now, future), 1n+depth(past)) ==
      List.head(&2, T.Frame, future) : Maybe<&2, T.Frame>}:
  +fs = physical(past, now, future)
  +i = depth(past)
  -parts = A.split_tape(fs, i, Nil{})
  -witness = {Some{A.SplitTape{List.append(&2, T.Frame, past, Nil{}), now, future}} : Maybe<&2, A.Parts>}
  Equal.trans(Maybe<&2, T.Frame>, T.frame_at(fs, 1n+i), next_of(parts), List.head(&2, T.Frame, future),
    frame_ahead(fs, i, Nil{}),
    Equal.cong(Maybe<&2, A.Parts>, Maybe<&2, T.Frame>, next_of, parts, witness,
      split_image(past, now, future, Nil{})))

def bool_undo(+past: List<&2, T.Frame>) ->
    {Nat.is_gt(depth(past), 0n) == Bool.not(List.is_empty(&2, T.Frame, past)) : Bool}:
  match past:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def bool_redo(+future: List<&2, T.Frame>) ->
    {Maybe.is_some(&2, T.Frame, List.head(&2, T.Frame, future)) ==
      Bool.not(List.is_empty(&2, T.Frame, future)) : Bool}:
  match future:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def append_end(-A0: Data, +items: List<&2, A0>) ->
    {List.append(&2, A0, items, Nil{}) == items : List<&2, A0>}:
  match items:
    case Nil{}:
      {==}
    case +x <> +rest:
      Equal.cong(List<&2, A0>, List<&2, A0>, xs => x <> xs,
        List.append(&2, A0, rest, Nil{}), rest, append_end(A0, rest))

def expected_map(k: Nat, d: U32, +past: List<&2, T.Frame>, now: T.Frame,
    +future: List<&2, T.Frame>) -> A.MapView:
  A.ViewMap{k, d, A.SplitTape{past, now, future},
    Bool.not(List.is_empty(&2, T.Frame, past)), Bool.not(List.is_empty(&2, T.Frame, future))}

def attach_flags(parts: Maybe<&2, A.Parts>, k: Nat, d: U32, u: Bool, r: Bool) -> Maybe<&2, A.MapView>:
  do Maybe<&2, A.MapView>:
    ps : A.Parts <- parts
    return A.ViewMap{k, d, ps, u, r}

def map_image(+k: Nat, +d: U32, +past: List<&2, T.Frame>, +now: T.Frame, +future: List<&2, T.Frame>) ->
    {A.read_map(tape(k, d, past, now, future)) == Some{expected_map(k, d, past, now, future)} : Maybe<&2, A.MapView>}:
  -t = tape(k, d, past, now, future)
  -u = T.can_undo(t)
  -r = T.can_redo(t)
  -uu = Bool.not(List.is_empty(&2, T.Frame, past))
  -rr = Bool.not(List.is_empty(&2, T.Frame, future))
  -ps = A.split_tape(physical(past, now, future), depth(past), Nil{})
  -past_all = List.append(&2, T.Frame, past, Nil{})
  -actual_prefix = {Some{A.SplitTape{past_all, now, future}} : Maybe<&2, A.Parts>}
  -direct_parts = {Some{A.SplitTape{past, now, future}} : Maybe<&2, A.Parts>}
  -a = attach_flags(actual_prefix, k, d, u, r)
  -b = attach_flags(direct_parts, k, d, u, r)
  -c = attach_flags(direct_parts, k, d, uu, r)
  -z = {Some{expected_map(k, d, past, now, future)} : Maybe<&2, A.MapView>}
  one = Equal.cong(Maybe<&2, A.Parts>, Maybe<&2, A.MapView>, parts => attach_flags(parts, k, d, u, r),
    ps, actual_prefix, split_image(past, now, future, Nil{}))
  two = Equal.cong(List<&2, T.Frame>, Maybe<&2, A.MapView>,
    prefix => Some{A.ViewMap{k, d, A.SplitTape{prefix, now, future}, u, r}},
    past_all, past, append_end(T.Frame, past))
  three = Equal.cong(Bool, Maybe<&2, A.MapView>, flag => attach_flags(direct_parts, k, d, flag, r),
    u, uu, bool_undo(past))
  -ahead = List.head(&2, T.Frame, future)
  -ahead_flag = Maybe.is_some(&2, T.Frame, ahead)
  redo_lookup = Equal.cong(Maybe<&2, T.Frame>, Bool, f => Maybe.is_some(&2, T.Frame, f),
    T.frame_at(physical(past, now, future), 1n+depth(past)), ahead, ahead_image(past, now, future))
  redo_flag = Equal.trans(Bool, r, ahead_flag, rr, redo_lookup, bool_redo(future))
  four = Equal.cong(Bool, Maybe<&2, A.MapView>, flag => attach_flags(direct_parts, k, d, uu, flag),
    r, rr, redo_flag)
  Equal.trans(Maybe<&2, A.MapView>, A.read_map(t), a, z, one,
    Equal.trans(Maybe<&2, A.MapView>, a, b, z, two,
      Equal.trans(Maybe<&2, A.MapView>, b, c, z, three, four)))
