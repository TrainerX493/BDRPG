import Base
import ./source/port.bend as K
import ./source/subject.bend as S
import ./source/reference.bend as R
import ./proof_logic.bend as L

# Proof-only representation. Reversing the nearest-first past into an
# accumulator makes movement of the cursor definitionally preserve the row.
def depth(xs: List<&2, K.Frame>) -> Nat:
  List.length(&2, K.Frame, xs)

def join(xs: List<&2, K.Frame>, ys: List<&2, K.Frame>) -> List<&2, K.Frame>:
  List.append(&2, K.Frame, xs, ys)

def reverse(xs: List<&2, K.Frame>) -> List<&2, K.Frame>:
  List.reverse(&2, K.Frame, xs)

def go(xs: List<&2, K.Frame>, acc: List<&2, K.Frame>) -> List<&2, K.Frame>:
  List.reverse.go(&2, K.Frame, xs, acc)

def take(xs: List<&2, K.Frame>, n: Nat) -> List<&2, K.Frame>:
  List.take(&2, K.Frame, xs, n)

def drop(xs: List<&2, K.Frame>, n: Nat) -> List<&2, K.Frame>:
  List.drop(&2, K.Frame, xs, n)

def head(xs: List<&2, K.Frame>) -> Maybe<&2, K.Frame>:
  List.head(&2, K.Frame, xs)

def has(xs: List<&2, K.Frame>) -> Bool:
  Bool.not(List.is_empty(&2, K.Frame, xs))

def frames(past: List<&2, K.Frame>, current: K.Frame,
    future: List<&2, K.Frame>) -> List<&2, K.Frame>:
  go(past, current <> future)

def line(history: S.History) -> R.Timeline:
  S.Stacks{+past, current, future} = history
  R.Indexed{frames(past, current, future), depth(past)}

def world(state: S.World) -> R.World:
  S.Live{open, a, b} = state
  R.ExpectedWorld{open, line(a), line(b)}

def rev_go_append(+past: List<&2, K.Frame>, +acc: List<&2, K.Frame>,
    +more: List<&2, K.Frame>) ->
    {join(go(past, acc), more) == go(past, join(acc, more)) : List<&2, K.Frame>}:
  match past:
    case Nil{}:
      {==}
    case x <> rest:
      rev_go_append(rest, x <> acc, more)

def frames_flat(+past: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {frames(past, current, future) == join(reverse(past), current <> future) : List<&2, K.Frame>}:
  Equal.sym(List<&2, K.Frame>, join(reverse(past), current <> future),
    frames(past, current, future), rev_go_append(past, Nil{}, current <> future))

def rev_go_length(+past: List<&2, K.Frame>, +acc: List<&2, K.Frame>) ->
    {depth(go(past, acc)) == Nat.add(depth(past), depth(acc)) : Nat}:
  match past:
    case Nil{}:
      {==}
    case +x <> +rest:
      Equal.trans(Nat, depth(go(rest, x <> acc)), Nat.add(depth(rest), 1n+depth(acc)),
        1n+Nat.add(depth(rest), depth(acc)), rev_go_length(rest, x <> acc),
        L.add_succ(depth(rest), depth(acc)))

def reverse_length(+past: List<&2, K.Frame>) -> {depth(reverse(past)) == depth(past) : Nat}:
  Equal.trans(Nat, depth(reverse(past)), Nat.add(depth(past), 0n), depth(past),
    rev_go_length(past, Nil{}), L.add_zero(depth(past)))

def flatten_at(-A: Type, -f: List<&2, K.Frame> -> Nat -> A,
    +past: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {f(frames(past, current, future), depth(past)) ==
      f(join(reverse(past), current <> future), depth(reverse(past))) : A}:
  -old = frames(past, current, future)
  -new = join(reverse(past), current <> future)
  -i = depth(past)
  -j = depth(reverse(past))
  Equal.trans(A, f(old, i), f(new, i), f(new, j),
    Equal.cong(List<&2, K.Frame>, A, row => f(row, i), old, new,
      frames_flat(past, current, future)),
    Equal.cong(Nat, A, k => f(new, k), i, j, Equal.sym(Nat, j, i, reverse_length(past))))

def at_tail(+prefix: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {R.at(join(prefix, current <> future), depth(prefix)) == Some{current} : Maybe<&2, K.Frame>}:
  match prefix:
    case Nil{}:
      {==}
    case _ <> rest:
      at_tail(rest, current, future)

def at_zero(+future: List<&2, K.Frame>) ->
    {R.at(future, 0n) == head(future) : Maybe<&2, K.Frame>}:
  match future:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def ahead_tail(+prefix: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {R.at(join(prefix, current <> future), 1n+depth(prefix)) == head(future) : Maybe<&2, K.Frame>}:
  match prefix:
    case Nil{}:
      at_zero(future)
    case _ <> rest:
      ahead_tail(rest, current, future)

def take_before(+prefix: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {take(join(prefix, current <> future), depth(prefix)) == prefix : List<&2, K.Frame>}:
  match prefix:
    case Nil{}:
      {==}
    case +x <> +rest:
      Equal.cong(List<&2, K.Frame>, List<&2, K.Frame>, xs => x <> xs,
        take(join(rest, current <> future), depth(rest)), rest,
        take_before(rest, current, future))

def take_zero(+xs: List<&2, K.Frame>) -> {take(xs, 0n) == Nil{} : List<&2, K.Frame>}:
  match xs:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def take_through(+prefix: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {take(join(prefix, current <> future), 1n+depth(prefix)) ==
      join(prefix, current <> Nil{}) : List<&2, K.Frame>}:
  match prefix:
    case Nil{}:
      Equal.cong(List<&2, K.Frame>, List<&2, K.Frame>, xs => current <> xs,
        take(future, 0n), Nil{}, take_zero(future))
    case +x <> +rest:
      Equal.cong(List<&2, K.Frame>, List<&2, K.Frame>, xs => x <> xs,
        take(join(rest, current <> future), 1n+depth(rest)), join(rest, current <> Nil{}),
        take_through(rest, current, future))

def drop_zero(+xs: List<&2, K.Frame>) -> {drop(xs, 0n) == xs : List<&2, K.Frame>}:
  match xs:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def drop_through(+prefix: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {drop(join(prefix, current <> future), 1n+depth(prefix)) == future : List<&2, K.Frame>}:
  match prefix:
    case Nil{}:
      drop_zero(future)
    case _ <> rest:
      drop_through(rest, current, future)

def actual_current(+past: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {R.at(frames(past, current, future), depth(past)) == Some{current} : Maybe<&2, K.Frame>}:
  Equal.trans(Maybe<&2, K.Frame>, R.at(frames(past, current, future), depth(past)),
    R.at(join(reverse(past), current <> future), depth(reverse(past))), Some{current},
    flatten_at(Maybe<&2, K.Frame>, R.at, past, current, future),
    at_tail(reverse(past), current, future))

def actual_ahead(+past: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {R.at(frames(past, current, future), 1n+depth(past)) == head(future) : Maybe<&2, K.Frame>}:
  Equal.trans(Maybe<&2, K.Frame>, R.at(frames(past, current, future), 1n+depth(past)),
    R.at(join(reverse(past), current <> future), 1n+depth(reverse(past))), head(future),
    flatten_at(Maybe<&2, K.Frame>, xs => i => R.at(xs, 1n+i), past, current, future),
    ahead_tail(reverse(past), current, future))

def actual_past(+past: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {take(frames(past, current, future), depth(past)) == reverse(past) : List<&2, K.Frame>}:
  Equal.trans(List<&2, K.Frame>, take(frames(past, current, future), depth(past)),
    take(join(reverse(past), current <> future), depth(reverse(past))), reverse(past),
    flatten_at(List<&2, K.Frame>, take, past, current, future),
    take_before(reverse(past), current, future))

def actual_future(+past: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {drop(frames(past, current, future), 1n+depth(past)) == future : List<&2, K.Frame>}:
  Equal.trans(List<&2, K.Frame>, drop(frames(past, current, future), 1n+depth(past)),
    drop(join(reverse(past), current <> future), 1n+depth(reverse(past))), future,
    flatten_at(List<&2, K.Frame>, xs => i => drop(xs, 1n+i), past, current, future),
    drop_through(reverse(past), current, future))

def actual_prefix(+past: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>) ->
    {take(frames(past, current, future), 1n+depth(past)) ==
      join(reverse(past), current <> Nil{}) : List<&2, K.Frame>}:
  Equal.trans(List<&2, K.Frame>, take(frames(past, current, future), 1n+depth(past)),
    take(join(reverse(past), current <> future), 1n+depth(reverse(past))),
    join(reverse(past), current <> Nil{}),
    flatten_at(List<&2, K.Frame>, xs => i => take(xs, 1n+i), past, current, future),
    take_through(reverse(past), current, future))

def append_assoc(+a: List<&2, K.Frame>, +b: List<&2, K.Frame>, +c: List<&2, K.Frame>) ->
    {join(join(a, b), c) == join(a, join(b, c)) : List<&2, K.Frame>}:
  match a:
    case Nil{}:
      {==}
    case +x <> +rest:
      Equal.cong(List<&2, K.Frame>, List<&2, K.Frame>, xs => x <> xs,
        join(join(rest, b), c), join(rest, join(b, c)), append_assoc(rest, b, c))

def branch_frames(+past: List<&2, K.Frame>, +current: K.Frame, +future: List<&2, K.Frame>,
    +fresh: K.Frame) ->
    {join(take(frames(past, current, future), 1n+depth(past)), fresh <> Nil{}) ==
      frames(current <> past, fresh, Nil{}) : List<&2, K.Frame>}:
  -prefix = take(frames(past, current, future), 1n+depth(past))
  -prior = join(reverse(past), current <> Nil{})
  -new = frames(current <> past, fresh, Nil{})
  -normalized = join(reverse(past), current <> fresh <> Nil{})
  Equal.trans(List<&2, K.Frame>, join(prefix, fresh <> Nil{}), join(prior, fresh <> Nil{}), new,
    Equal.cong(List<&2, K.Frame>, List<&2, K.Frame>, xs => join(xs, fresh <> Nil{}),
      prefix, prior, actual_prefix(past, current, future)),
    Equal.trans(List<&2, K.Frame>, join(prior, fresh <> Nil{}), normalized, new,
      append_assoc(reverse(past), current <> Nil{}, fresh <> Nil{}),
      Equal.sym(List<&2, K.Frame>, new, normalized, frames_flat(past, current, fresh <> Nil{}))))

def undo_available(+past: List<&2, K.Frame>) -> {Nat.is_gt(depth(past), 0n) == has(past) : Bool}:
  match past:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def pack_view(p: List<&2, K.Frame>, c: K.Frame, +f: List<&2, K.Frame>, u: Bool) ->
    Maybe<&2, K.MapView>:
  Some{K.MapReadback{p, c, f, u, has(f)}}

def scan_matches(+history: S.History) ->
    {R.observe_line(line(history)) == Some{S.read_map(history)} : Maybe<&2, K.MapView>}:
  match history:
    case S.Stacks{+past, +current, +future}:
      -row = frames(past, current, future)
      -i = depth(past)
      -view = {Some{S.read_map(history)} : Maybe<&2, K.MapView>}
      -p = take(row, i)
      -f = drop(row, 1n+i)
      -u = Nat.is_gt(i, 0n)
      %Equal.sym(Maybe<&2, K.Frame>, R.at(row, i), Some{current},
        actual_current(past, current, future)) :
        {R.map_readback(_, row, i) == view : Maybe<&2, K.MapView>}
      %Equal.sym(List<&2, K.Frame>, p, reverse(past), actual_past(past, current, future)) :
        {pack_view(_, current, f, u) == view : Maybe<&2, K.MapView>}
      %Equal.sym(List<&2, K.Frame>, f, future, actual_future(past, current, future)) :
        {pack_view(reverse(past), current, _, u) == view : Maybe<&2, K.MapView>}
      %Equal.sym(Bool, u, has(past), undo_available(past)) :
        {pack_view(reverse(past), current, future, _) == view : Maybe<&2, K.MapView>}
      {==}

def pack_world(open: K.MapKey, a: Maybe<&2, K.MapView>, b: Maybe<&2, K.MapView>) ->
    Maybe<&2, K.Snapshot>:
  do Maybe<&2, K.Snapshot>:
    va : K.MapView <- a
    vb : K.MapView <- b
    return K.Readback{open, va, vb}

def snapshot_matches(+live: S.World) ->
    {R.snapshot(world(live)) == Some{S.snapshot(live)} : Maybe<&2, K.Snapshot>}:
  match live:
    case S.Live{+open, +a, +b}:
      -first = R.observe_line(line(a))
      -second = R.observe_line(line(b))
      -sa = {Some{S.read_map(a)} : Maybe<&2, K.MapView>}
      -sb = {Some{S.read_map(b)} : Maybe<&2, K.MapView>}
      -goal = {Some{S.snapshot(live)} : Maybe<&2, K.Snapshot>}
      Equal.trans(Maybe<&2, K.Snapshot>, pack_world(open, first, second),
        pack_world(open, sa, second), goal,
        Equal.cong(Maybe<&2, K.MapView>, Maybe<&2, K.Snapshot>,
          x => pack_world(open, x, second), first, sa, scan_matches(a)),
        Equal.cong(Maybe<&2, K.MapView>, Maybe<&2, K.Snapshot>,
          x => pack_world(open, sa, x), second, sb, scan_matches(b)))
