import Base
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/bound_cursor_candidate.bend as C
import ./proof_split.bend as P
import ./proof_numbers.bend as N
import ./proof_views.bend as V
import ./proof_cap.bend as F

def key_of(m: V.LogicalMap) -> Nat:
  V.AtFrame{k, _, _, _, _} = m
  k

def current_of(m: V.LogicalMap) -> T.Frame:
  V.AtFrame{_, _, _, c, _} = m
  c

def count(m: V.LogicalMap) -> Nat:
  V.AtFrame{_, _, p, _, f} = m
  Nat.add(P.depth(p), P.depth(f))

def Bounded(-m: V.LogicalMap) -> Type:
  {Nat.is_le(count(m), 50n) == True{} : Bool}

def le_trans(+a: Nat, +b: Nat, +c: Nat, ab: {Nat.is_le(a, b) == True{} : Bool},
    bc: {Nat.is_le(b, c) == True{} : Bool}) -> {Nat.is_le(a, c) == True{} : Bool}:
  match a b c:
    case 0n _ _:
      N.zero_le(c)
    case 1n+_ 0n _:
      N.absurd({Nat.is_le(a, c) == True{} : Bool}, ab)
    case 1n+_ 1n+_ 0n:
      N.absurd({Nat.is_le(a, c) == True{} : Bool}, bc)
    case 1n+x 1n+y 1n+z:
      le_trans(x, y, z, ab, bc)

def left_add(+a: Nat, +b: Nat) -> {Nat.is_le(a, Nat.add(a, b)) == True{} : Bool}:
  match a:
    case 0n:
      N.zero_le(b)
    case 1n+x:
      left_add(x, b)

def past_depth(m: V.LogicalMap) -> Nat:
  V.AtFrame{_, _, p, _, _} = m
  P.depth(p)

def past_bound(+m: V.LogicalMap, cap: Bounded(m)) ->
    {Nat.is_le(past_depth(m), 50n) == True{} : Bool}:
  match m:
    case V.AtFrame{_, _, +p, _, +f}:
      le_trans(P.depth(p), Nat.add(P.depth(p), P.depth(f)), 50n, left_add(P.depth(p), P.depth(f)), cap)

def move_bound(-old: V.LogicalMap, -fresh: V.LogicalMap, eq: {count(fresh) == count(old) : Nat},
    cap: Bounded(old)) -> Bounded(fresh):
  Equal.trans(Bool, Nat.is_le(count(fresh), 50n), Nat.is_le(count(old), 50n), True{},
    Equal.cong(Nat, Bool, n => Nat.is_le(n, 50n), count(fresh), count(old), eq), cap)

def undo_bound(-k: Nat, -d: U32, +p: List<&2, T.Frame>, -prev: T.Frame, -now: T.Frame,
    +f: List<&2, T.Frame>, cap: Bounded(V.AtFrame{k, d, prev <> p, now, f})) ->
    Bounded(V.AtFrame{k, d, p, prev, now <> f}):
  move_bound(V.AtFrame{k, d, prev <> p, now, f}, V.AtFrame{k, d, p, prev, now <> f},
    N.add_succ(P.depth(p), P.depth(f)), cap)

def redo_bound(-k: Nat, -d: U32, +p: List<&2, T.Frame>, -now: T.Frame, -next: T.Frame,
    +f: List<&2, T.Frame>, cap: Bounded(V.AtFrame{k, d, p, now, next <> f})) ->
    Bounded(V.AtFrame{k, d, now <> p, next, f}):
  -a = Nat.add(P.depth(p), 1n+P.depth(f))
  -b = {1n+Nat.add(P.depth(p), P.depth(f)) : Nat}
  move_bound(V.AtFrame{k, d, p, now, next <> f}, V.AtFrame{k, d, now <> p, next, f},
    Equal.sym(Nat, a, b, N.add_succ(P.depth(p), P.depth(f))), cap)

def branch_map(m: V.LogicalMap, h: U32, serial: Nat) -> V.LogicalMap:
  V.AtFrame{k, d, p, now, _} = m
  V.AtFrame{k, d, F.cut(now <> p, 50n), T.seed_frame(h, serial), Nil{}}

def branch_bound(+m: V.LogicalMap, -h: U32, -serial: Nat) -> Bounded(branch_map(m, h, serial)):
  match m:
    case V.AtFrame{_, _, +p, +now, _}:
      +kept = {F.cut(now <> p, 50n) : List<&2, T.Frame>}
      -len = P.depth(kept)
      Equal.trans(Bool, Nat.is_le(Nat.add(len, 0n), 50n), Nat.is_le(len, 50n), True{},
        Equal.cong(Nat, Bool, x => Nat.is_le(x, 50n), Nat.add(len, 0n), len, N.add_zero(P.depth(kept))),
        F.cut_bound(now <> p, 50n))

def take_maps(+frames: List<&2, T.Frame>, +n: Nat) ->
    {List.take(&2, C.CursorFrame, V.to_frames(frames), n) == V.to_frames(F.cut(frames, n)) : List<&2, C.CursorFrame>}:
  match frames n:
    case Nil{} _:
      {==}
    case _ <> _ 0n:
      {==}
    case +x <> +xs 1n+i:
      Equal.cong(List<&2, C.CursorFrame>, List<&2, C.CursorFrame>, rest => V.to_frame(x) <> rest,
        List.take(&2, C.CursorFrame, V.to_frames(xs), i), V.to_frames(F.cut(xs, i)), take_maps(xs, i))

def ref_op(op: T.Edit, +serial: Nat) -> C.BoundCursorAction:
  match op:
    case T.Height{h}:
      C.BoundHeight{h, serial, serial}
    case T.Undo{}:
      C.BoundUndo{}
    case T.Redo{}:
      C.BoundRedo{}

def ref_status(s: T.Status) -> C.CursorStatus:
  match s:
    case T.HeightRecorded{}:
      C.HeightChanged{}
    case T.SameHeight{}:
      C.SameHeight{}
    case T.InvalidHeight{}:
      C.InvalidHeight{}
    case T.UndoRestored{}:
      C.UndoMoved{}
    case T.RedoRestored{}:
      C.RedoMoved{}
    case T.UndoUnavailable{}:
      C.NoUndoEntry{}
    case T.RedoUnavailable{}:
      C.NoRedoEntry{}

type Effect is Data:
  ResultAt{next: V.LogicalMap, status: T.Status}

def after(effect: Effect) -> V.LogicalMap:
  ResultAt{m, _} = effect
  m

def status_of(effect: Effect) -> T.Status:
  ResultAt{_, s} = effect
  s

def actual(effect: Effect) -> T.MapEffect:
  match effect:
    case ResultAt{m, T.HeightRecorded{}}:
      T.Branched{V.physical_map(m)}
    case ResultAt{m, T.UndoRestored{}}:
      T.Moved{V.physical_map(m), T.UndoRestored{}}
    case ResultAt{m, T.RedoRestored{}}:
      T.Moved{V.physical_map(m), T.RedoRestored{}}
    case ResultAt{_, status}:
      T.Unchanged{status}

def expected(effect: Effect) -> C.TargetEffect:
  ResultAt{m, status} = effect
  C.target_reply(ref_status(status), V.logical_map(m))

def agree_ref_branch(+m: V.LogicalMap, +h: U32, +serial: Nat) ->
    {C.changed_height_reply(V.logical_map(m), h, serial, serial) ==
      expected(ResultAt{branch_map(m, h, serial), T.HeightRecorded{}}) : C.TargetEffect}:
  match m:
    case V.AtFrame{+k, +d, +p, +now, _}:
      -old = V.to_frame(now)
      -fresh = V.to_frame(T.seed_frame(h, serial))
      Equal.cong(List<&2, C.CursorFrame>, C.TargetEffect,
        kept => C.target_reply(C.HeightChanged{}, C.MapCursor{k, d, kept, fresh, Nil{}}),
        List.take(&2, C.CursorFrame, old <> V.to_frames(p), 50n), V.to_frames(F.cut(now <> p, 50n)),
        take_maps(now <> p, 50n))

def Stays(-old: V.LogicalMap, e: Effect) -> Type:
  match e:
    case ResultAt{_, T.HeightRecorded{}}:
      Unit
    case ResultAt{_, T.UndoRestored{}}:
      Unit
    case ResultAt{_, T.RedoRestored{}}:
      Unit
    case ResultAt{m, _}:
      {m == old : V.LogicalMap}

def agrees(-m: V.LogicalMap, -op: T.Edit, -n: Nat, -e: Effect) -> Type:
  {T.at_head(Some{current_of(m)}, V.physical_map(m), op, n) == actual(e) : T.MapEffect} &
  {C.expected_target(V.logical_map(m), ref_op(op, n)) == expected(e) : C.TargetEffect} &
  {key_of(after(e)) == key_of(m) : Nat} & Bounded(after(e)) & Stays(m, e)

def Witness(-m: V.LogicalMap, -op: T.Edit, -n: Nat) -> Type:
  &e: Effect -> agrees(m, op, n, e)

def lift_head(+m: V.LogicalMap, +op: T.Edit, +n: Nat) ->
    {T.edit_map(V.physical_map(m), op, n) == T.at_head(Some{current_of(m)}, V.physical_map(m), op, n) : T.MapEffect}:
  match m:
    case V.AtFrame{+k, +d, +p, +c, +f}:
      -t = P.tape(k, d, p, c, f)
      Equal.cong(Maybe<&2, T.Frame>, T.MapEffect, head => T.at_head(head, t, op, n),
        T.frame_at(P.physical(p, c, f), P.depth(p)), Some{c}, P.current_image(p, c, f))

def head_redo(+c: T.Frame, -t: T.MapTape, -serial: Nat) ->
    {T.at_head(Some{c}, t, T.Redo{}, serial) == T.redo_tape(t) : T.MapEffect}:
  match c:
    case T.AuthoredHeight{_, _, _}:
      {==}

def head_undo(+c: T.Frame, -t: T.MapTape, -serial: Nat) ->
    {T.at_head(Some{c}, t, T.Undo{}, serial) == T.undo_at(T.head_index(t), t) : T.MapEffect}:
  match c:
    case T.AuthoredHeight{_, _, _}:
      {==}

def redo_present(+k: Nat, +d: U32, +p: List<&2, T.Frame>, +c: T.Frame, +f: List<&2, T.Frame>, +n: T.Frame,
    -serial: Nat) ->
    {T.at_head(Some{c}, P.tape(k, d, p, c, n <> f), T.Redo{}, serial) ==
      actual(ResultAt{V.AtFrame{k, d, c <> p, n, f}, T.RedoRestored{}}) : T.MapEffect}:
  -t = P.tape(k, d, p, c, n <> f)
  -idx = {1n+P.depth(p) : Nat}
  -wanted = actual(ResultAt{V.AtFrame{k, d, c <> p, n, f}, T.RedoRestored{}})
  Equal.trans(T.MapEffect, T.at_head(Some{c}, t, T.Redo{}, serial), T.redo_tape(t), wanted,
    head_redo(c, t, serial),
    Equal.cong(Maybe<&2, T.Frame>, T.MapEffect, found => T.redo_at(found, idx, t),
      T.frame_at(P.physical(p, c, n <> f), idx), Some{n}, P.ahead_image(p, c, n <> f)))

def redo_absent(+k: Nat, +d: U32, +p: List<&2, T.Frame>, +c: T.Frame, -serial: Nat) ->
    {T.at_head(Some{c}, P.tape(k, d, p, c, Nil{}), T.Redo{}, serial) == T.Unchanged{T.RedoUnavailable{}} : T.MapEffect}:
  -t = P.tape(k, d, p, c, Nil{})
  -idx = {1n+P.depth(p) : Nat}
  Equal.trans(T.MapEffect, T.at_head(Some{c}, t, T.Redo{}, serial), T.redo_tape(t), T.Unchanged{T.RedoUnavailable{}},
    head_redo(c, t, serial),
    Equal.cong(Maybe<&2, T.Frame>, T.MapEffect, found => T.redo_at(found, idx, t),
      T.frame_at(P.physical(p, c, Nil{}), idx), None{}, P.ahead_image(p, c, Nil{})))

def undo_witness(+m: V.LogicalMap, -serial: Nat, cap: Bounded(m)) -> Witness(m, T.Undo{}, serial):
  match m:
    case V.AtFrame{k, d, Nil{}, +c, f}:
      (ResultAt{m, T.UndoUnavailable{}}, (head_undo(c, V.physical_map(m), serial), ({==}, ({==}, (cap, {==})))))
    case V.AtFrame{+k, +d, +prev <> +p, +c, +f}:
      (ResultAt{V.AtFrame{k, d, p, prev, c <> f}, T.UndoRestored{}},
        (head_undo(c, V.physical_map(m), serial), ({==}, ({==}, (undo_bound(k, d, p, prev, c, f, cap), Unit{})))))

def redo_witness(+m: V.LogicalMap, -serial: Nat, cap: Bounded(m)) -> Witness(m, T.Redo{}, serial):
  match m:
    case V.AtFrame{+k, +d, +p, +c, Nil{}}:
      (ResultAt{m, T.RedoUnavailable{}}, (redo_absent(k, d, p, c, serial), ({==}, ({==}, (cap, {==})))))
    case V.AtFrame{+k, +d, +p, +c, +n <> +f}:
      (ResultAt{V.AtFrame{k, d, c <> p, n, f}, T.RedoRestored{}},
        (redo_present(k, d, p, c, f, n, serial), ({==}, ({==}, (redo_bound(k, d, p, c, n, f, cap), Unit{})))))

def tape_wall(frame: T.Frame) -> U32:
  T.AuthoredHeight{_, _, h} = frame
  h

def ref_wall(+frame: T.Frame) -> {C.frame_height(V.to_frame(frame)) == tape_wall(frame) : U32}:
  match frame:
    case T.AuthoredHeight{T.FrameToken{_}, T.RevisionTag{_}, _}:
      {==}

def HeightCase(-m: V.LogicalMap, -h: U32, -n: Nat, -valid: Bool, -same: Bool, -e: Effect) -> Type:
  {T.offer_height(valid, same, V.physical_map(m), h, n) == actual(e) : T.MapEffect} &
  {C.height_decision(V.logical_map(m), h, n, n, valid, same) == expected(e) : C.TargetEffect} &
  {key_of(after(e)) == key_of(m) : Nat} & Bounded(after(e)) & Stays(m, e)

def lift_height(-k: Nat, +d: U32, -p: List<&2, T.Frame>, +id: T.FrameId, +label: T.Revision,
    +old: U32, -f: List<&2, T.Frame>, +h: U32, -serial: Nat, -valid: Bool, -same: Bool, -e: Effect,
    ev: {T.accepts_height(d, h) == valid : Bool}, es: {U32.is_eq(old, h) == same : Bool},
    checked: HeightCase(V.AtFrame{k, d, p, T.AuthoredHeight{id, label, old}, f}, h, serial, valid, same, e)) ->
    agrees(V.AtFrame{k, d, p, T.AuthoredHeight{id, label, old}, f}, T.Height{h}, serial, e):
  +now = {T.AuthoredHeight{id, label, old} : T.Frame}
  -m = {V.AtFrame{k, d, p, now, f} : V.LogicalMap}
  -t = V.physical_map(m)
  -r = V.logical_map(m)
  -t_valid = T.accepts_height(d, h)
  -c_valid = C.height_v1(d, h)
  -t_same = U32.is_eq(old, h)
  -c_same = U32.is_eq(C.frame_height(V.to_frame(now)), h)
  -common = {key_of(after(e)) == key_of(m) : Nat} & Bounded(after(e)) & Stays(m, e)
  same_agrees = Equal.cong(U32, Bool, w => U32.is_eq(w, h), C.frame_height(V.to_frame(now)), old, ref_wall(now))
  %N.authored_agrees(d, h) :
    {T.offer_height(t_valid, t_same, t, h, serial) == actual(e) : T.MapEffect} &
    {C.height_decision(r, h, serial, serial, _, c_same) == expected(e) : C.TargetEffect} & common
  %Equal.sym(Bool, c_same, t_same, same_agrees) :
    {T.offer_height(t_valid, t_same, t, h, serial) == actual(e) : T.MapEffect} &
    {C.height_decision(r, h, serial, serial, t_valid, _) == expected(e) : C.TargetEffect} & common
  %Equal.sym(Bool, t_valid, valid, ev) : HeightCase(m, h, serial, _, t_same, e)
  %Equal.sym(Bool, t_same, same, es) : HeightCase(m, h, serial, valid, _, e)
  checked

def height_choice(+valid: Bool, +same: Bool, +k: Nat, +d: U32, +p: List<&2, T.Frame>,
    +id: T.FrameId, +label: T.Revision, +old: U32, +f: List<&2, T.Frame>, +h: U32, +serial: Nat,
    ev: {T.accepts_height(d, h) == valid : Bool}, es: {U32.is_eq(old, h) == same : Bool},
    cap: Bounded(V.AtFrame{k, d, p, T.AuthoredHeight{id, label, old}, f})) ->
    Witness(V.AtFrame{k, d, p, T.AuthoredHeight{id, label, old}, f}, T.Height{h}, serial):
  match valid same:
    case False{} _:
      +out = {ResultAt{V.AtFrame{k, d, p, T.AuthoredHeight{id, label, old}, f}, T.InvalidHeight{}} : Effect}
      (out, lift_height(k, d, p, id, label, old, f, h, serial, False{}, same, out, ev, es,
        ({==}, ({==}, ({==}, (cap, {==}))))))
    case True{} True{}:
      +out = {ResultAt{V.AtFrame{k, d, p, T.AuthoredHeight{id, label, old}, f}, T.SameHeight{}} : Effect}
      (out, lift_height(k, d, p, id, label, old, f, h, serial, True{}, True{}, out, ev, es,
        ({==}, ({==}, ({==}, (cap, {==}))))))
    case True{} False{}:
      +now = {T.AuthoredHeight{id, label, old} : T.Frame}
      +m = {V.AtFrame{k, d, p, now, f} : V.LogicalMap}
      +out = {ResultAt{branch_map(m, h, serial), T.HeightRecorded{}} : Effect}
      (out, lift_height(k, d, p, id, label, old, f, h, serial, True{}, False{}, out, ev, es,
        (F.append_exact(k, d, p, now, f, h, serial, past_bound(m, cap)),
          (agree_ref_branch(m, h, serial), ({==}, (branch_bound(m, h, serial), Unit{}))))))

def local(+m: V.LogicalMap, op: T.Edit, +serial: Nat, cap: Bounded(m)) -> Witness(m, op, serial):
  match m op:
    case V.AtFrame{+k, +d, p, T.AuthoredHeight{id, label, +old}, f} T.Height{+h}:
      height_choice(T.accepts_height(d, h), U32.is_eq(old, h), k, d, p, id, label, old, f, h, serial, {==}, {==}, cap)
    case _ T.Undo{}:
      undo_witness(m, serial, cap)
    case _ T.Redo{}:
      redo_witness(m, serial, cap)
