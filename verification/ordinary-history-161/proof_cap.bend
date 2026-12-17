import Base
import ./approved/sources/tape_subject.bend as T
import ./proof_split.bend as P
import ./proof_numbers.bend as N

def reverse_into(past: List<&2, T.Frame>, tail: List<&2, T.Frame>) -> List<&2, T.Frame>:
  List.reverse.go(&2, T.Frame, past, tail)

def cut(frames: List<&2, T.Frame>, n: Nat) -> List<&2, T.Frame>:
  List.take(&2, T.Frame, frames, n)

def append(xs: List<&2, T.Frame>, ys: List<&2, T.Frame>) -> List<&2, T.Frame>:
  List.append(&2, T.Frame, xs, ys)

def reverse_take(+past: List<&2, T.Frame>, +tail: List<&2, T.Frame>, +n: Nat) ->
    {cut(reverse_into(past, tail), Nat.add(P.depth(past), n)) == reverse_into(past, cut(tail, n)) : List<&2, T.Frame>}:
  match past:
    case Nil{}:
      {==}
    case +f <> +rest:
      -fs = reverse_into(rest, f <> tail)
      -i = P.depth(rest)
      -a = Nat.add(i, 1n+n)
      -b = {1n+Nat.add(i, n) : Nat}
      Equal.trans(List<&2, T.Frame>, cut(fs, b), cut(fs, a),
        reverse_into(rest, cut(f <> tail, 1n+n)),
        Equal.cong(Nat, List<&2, T.Frame>, x => cut(fs, x), b, a,
          Equal.sym(Nat, a, b, N.add_succ(P.depth(rest), n))),
        reverse_take(rest, f <> tail, 1n+n))

def cut_zero(+xs: List<&2, T.Frame>) -> {cut(xs, 0n) == Nil{} : List<&2, T.Frame>}:
  match xs:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def drop_zero(+xs: List<&2, T.Frame>) -> {List.drop(&2, T.Frame, xs, 0n) == xs : List<&2, T.Frame>}:
  match xs:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def prefix_through(+past: List<&2, T.Frame>, +now: T.Frame, +future: List<&2, T.Frame>) ->
    {cut(P.physical(past, now, future), 1n+P.depth(past)) == reverse_into(past, now <> Nil{}) : List<&2, T.Frame>}:
  -fs = P.physical(past, now, future)
  -a = Nat.add(P.depth(past), 1n)
  -b = {1n+P.depth(past) : Nat}
  Equal.trans(List<&2, T.Frame>, cut(fs, b), cut(fs, a), reverse_into(past, now <> Nil{}),
    Equal.cong(Nat, List<&2, T.Frame>, x => cut(fs, x), b, a,
      Equal.sym(Nat, a, b, N.add_one(P.depth(past)))),
    Equal.trans(List<&2, T.Frame>, cut(fs, a), reverse_into(past, now <> cut(future, 0n)),
      reverse_into(past, now <> Nil{}), reverse_take(past, now <> future, 1n),
      Equal.cong(List<&2, T.Frame>, List<&2, T.Frame>, xs => reverse_into(past, now <> xs),
        cut(future, 0n), Nil{}, cut_zero(future))))

def reverse_append(+past: List<&2, T.Frame>, +xs: List<&2, T.Frame>, +ys: List<&2, T.Frame>) ->
    {append(reverse_into(past, xs), ys) == reverse_into(past, append(xs, ys)) : List<&2, T.Frame>}:
  match past:
    case Nil{}:
      {==}
    case f <> rest:
      reverse_append(rest, f <> xs, ys)

def new_frames(+past: List<&2, T.Frame>, +now: T.Frame, +future: List<&2, T.Frame>,
    +fresh: T.Frame) ->
    {append(cut(P.physical(past, now, future), 1n+P.depth(past)), fresh <> Nil{}) ==
      P.physical(now <> past, fresh, Nil{}) : List<&2, T.Frame>}:
  -prefix = reverse_into(past, now <> Nil{})
  -built = P.physical(now <> past, fresh, Nil{})
  Equal.trans(List<&2, T.Frame>, append(cut(P.physical(past, now, future), 1n+P.depth(past)), fresh <> Nil{}),
    append(prefix, fresh <> Nil{}), built,
    Equal.cong(List<&2, T.Frame>, List<&2, T.Frame>, xs => append(xs, fresh <> Nil{}),
      cut(P.physical(past, now, future), 1n+P.depth(past)), prefix, prefix_through(past, now, future)),
    reverse_append(past, now <> Nil{}, fresh <> Nil{}))

def cut_all(+xs: List<&2, T.Frame>, +n: Nat, bound: {Nat.is_le(P.depth(xs), n) == True{} : Bool}) ->
    {cut(xs, n) == xs : List<&2, T.Frame>}:
  match xs n:
    case Nil{} _:
      {==}
    case _ <> _ 0n:
      N.absurd({cut(xs, n) == xs : List<&2, T.Frame>}, bound)
    case +x <> +tail 1n+m:
      Equal.cong(List<&2, T.Frame>, List<&2, T.Frame>, ys => x <> ys, cut(tail, m), tail, cut_all(tail, m, bound))

def cut_bound(+xs: List<&2, T.Frame>, +n: Nat) ->
    {Nat.is_le(P.depth(cut(xs, n)), n) == True{} : Bool}:
  match xs n:
    case Nil{} _:
      N.zero_le(n)
    case _ <> _ 0n:
      {==}
    case _ <> tail 1n+m:
      cut_bound(tail, m)

# At a full past, the physical oldest frame is the last logical past
# frame. Trimming that one after appending is exactly taking the logical
# prefix of the prior depth. This identity does not inspect heights or IDs.
def trim_oldest(+past: List<&2, T.Frame>, +now: T.Frame, +tail: List<&2, T.Frame>) ->
    {List.drop(&2, T.Frame, reverse_into(now <> past, tail), 1n) ==
      reverse_into(cut(now <> past, P.depth(past)), tail) : List<&2, T.Frame>}:
  match past:
    case Nil{}:
      drop_zero(tail)
    case x <> rest:
      trim_oldest(rest, x, now <> tail)

def trim_depth(+past: List<&2, T.Frame>, +now: T.Frame) ->
    {P.depth(cut(now <> past, P.depth(past))) == P.depth(past) : Nat}:
  match past:
    case Nil{}:
      {==}
    case +x <> +rest:
      Equal.cong(Nat, Nat, n => 1n+n, P.depth(cut(x <> rest, P.depth(rest))), P.depth(rest), trim_depth(rest, x))

def branch_full(+past: List<&2, T.Frame>, +now: T.Frame, +fresh: T.Frame, +k: Nat, +d: U32,
    -cap: Nat, same: {P.depth(past) == cap : Nat}) ->
    {T.finish_branch(True{}, P.depth(past), P.physical(now <> past, fresh, Nil{}), k, d) ==
      T.Branched{P.tape(k, d, cut(now <> past, cap), fresh, Nil{})} : T.MapEffect}:
  -short = cut(now <> past, P.depth(past))
  -r0 = List.drop(&2, T.Frame, P.physical(now <> past, fresh, Nil{}), 1n)
  -r1 = P.physical(short, fresh, Nil{})
  -i = P.depth(past)
  -a = {T.Branched{T.StoredTape{k, d, r0, i}} : T.MapEffect}
  -b = {T.Branched{T.StoredTape{k, d, r1, i}} : T.MapEffect}
  -c = {T.Branched{P.tape(k, d, short, fresh, Nil{})} : T.MapEffect}
  -end = {T.Branched{P.tape(k, d, cut(now <> past, cap), fresh, Nil{})} : T.MapEffect}
  Equal.trans(T.MapEffect, a, b, end,
    Equal.cong(List<&2, T.Frame>, T.MapEffect, xs => T.Branched{T.StoredTape{k, d, xs, i}},
      r0, r1, trim_oldest(past, now, fresh <> Nil{})),
    Equal.trans(T.MapEffect, b, c, end,
      Equal.cong(Nat, T.MapEffect, cursor => T.Branched{T.StoredTape{k, d, r1, cursor}}, i, P.depth(short),
        Equal.sym(Nat, P.depth(short), i, trim_depth(past, now))),
      Equal.cong(Nat, T.MapEffect, cap0 => T.Branched{P.tape(k, d, cut(now <> past, cap0), fresh, Nil{})},
        i, cap, same)))

def branch_under(+past: List<&2, T.Frame>, +now: T.Frame, +fresh: T.Frame, +k: Nat, +d: U32,
    +cap: Nat, fits: {Nat.is_le(1n+P.depth(past), cap) == True{} : Bool}) ->
    {T.finish_branch(False{}, P.depth(past), P.physical(now <> past, fresh, Nil{}), k, d) ==
      T.Branched{P.tape(k, d, cut(now <> past, cap), fresh, Nil{})} : T.MapEffect}:
  Equal.cong(List<&2, T.Frame>, T.MapEffect, xs => T.Branched{P.tape(k, d, xs, fresh, Nil{})},
    now <> past, cut(now <> past, cap),
    Equal.sym(List<&2, T.Frame>, cut(now <> past, cap), now <> past, cut_all(now <> past, cap, fits)))

def branch_cap(full: Bool, +past: List<&2, T.Frame>, +now: T.Frame, +fresh: T.Frame,
    +k: Nat, +d: U32, +cap: Nat, same: {Nat.is_eq(P.depth(past), cap) == full : Bool},
    bound: {Nat.is_le(P.depth(past), cap) == True{} : Bool}) ->
    {T.finish_branch(full, P.depth(past), P.physical(now <> past, fresh, Nil{}), k, d) ==
      T.Branched{P.tape(k, d, cut(now <> past, cap), fresh, Nil{})} : T.MapEffect}:
  match full:
    case True{}:
      branch_full(past, now, fresh, k, d, cap, N.eq_yes(P.depth(past), cap, same))
    case False{}:
      branch_under(past, now, fresh, k, d, cap, N.below_if_not_equal(P.depth(past), cap, same, bound))

def append_exact(+k: Nat, +d: U32, +past: List<&2, T.Frame>, +now: T.Frame,
    +future: List<&2, T.Frame>, +h: U32, +n: Nat, bound: {Nat.is_le(P.depth(past), 50n) == True{} : Bool}) ->
    {T.append_height(P.tape(k, d, past, now, future), h, n) ==
      T.Branched{P.tape(k, d, cut(now <> past, 50n), T.seed_frame(h, n), Nil{})} : T.MapEffect}:
  +fresh = {T.seed_frame(h, n) : T.Frame}
  +full = {Nat.is_eq(P.depth(past), 50n) : Bool}
  -a = append(cut(P.physical(past, now, future), 1n+P.depth(past)), fresh <> Nil{})
  -b = P.physical(now <> past, fresh, Nil{})
  Equal.trans(T.MapEffect, T.finish_branch(full, P.depth(past), a, k, d),
    T.finish_branch(full, P.depth(past), b, k, d),
    T.Branched{P.tape(k, d, cut(now <> past, 50n), fresh, Nil{})},
    Equal.cong(List<&2, T.Frame>, T.MapEffect, frames => T.finish_branch(full, P.depth(past), frames, k, d),
      a, b, new_frames(past, now, future, fresh)),
    branch_cap(full, past, now, fresh, k, d, 50n, {==}, bound))
