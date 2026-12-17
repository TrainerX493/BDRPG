import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/bound_cursor_candidate.bend as C
import ./approved/sources/ordered_cursor_prefix.bend as Q
import ./approved/sources/tape_subject.bend as T
import ./proof_numbers.bend as N
import ./proof_seed.bend as S
import ./proof_views.bend as V
import ./proof_edit.bend as E
import ./proof_shape.bend as H

type RoutedEdit is Data:
  Routed{selected: V.LogicalMap, effect: E.Effect, next_rows: List<&2, V.LogicalMap>}

def selected(r: RoutedEdit) -> V.LogicalMap:
  Routed{m, _, _} = r
  m

def effect(r: RoutedEdit) -> E.Effect:
  Routed{_, e, _} = r
  e

def changed_rows(r: RoutedEdit) -> List<&2, V.LogicalMap>:
  Routed{_, _, rows} = r
  rows

def expect_roster(r: RoutedEdit) -> Maybe<&2, Q.RosterEffect>:
  Routed{_, e, rows} = r
  Some{Q.ChangedRoster{E.ref_status(E.status_of(e)), V.cursors(rows)}}

def Quiet(+s: T.Status, -before: List<&2, V.LogicalMap>, -after: List<&2, V.LogicalMap>) -> Type:
  match s:
    case T.HeightRecorded{}:
      Unit
    case T.UndoRestored{}:
      Unit
    case T.RedoRestored{}:
      Unit
    case _:
      {after == before : List<&2, V.LogicalMap>}

def KeyedEvidence(-rows: List<&2, V.LogicalMap>, -seeds: List<&2, K.SeedMap>, -k: Nat,
    -op: T.Edit, -serial: Nat, -r: RoutedEdit) -> Type:
  {T.find_map(V.tapes(rows), k) == Some{V.physical_map(selected(r))} : Maybe<&2, T.MapTape>} &
  {T.replace_map(V.tapes(rows), k, V.physical_map(E.after(effect(r)))) == V.tapes(changed_rows(r)) : List<&2, T.MapTape>} &
  {Q.reference_visit(V.cursors(rows), k, E.ref_op(op, serial)) == expect_roster(r) : Maybe<&2, Q.RosterEffect>} &
  {T.edit_map(V.physical_map(selected(r)), op, serial) == E.actual(effect(r)) : T.MapEffect} &
  {E.key_of(selected(r)) == k : Nat} &
  {H.shape(changed_rows(r), seeds) == True{} : Bool} &
  {H.caps(changed_rows(r)) == True{} : Bool} &
  Quiet(E.status_of(effect(r)), rows, changed_rows(r)) &
  {E.key_of(E.after(effect(r))) == k : Nat}

def Witness(-rows: List<&2, V.LogicalMap>, -seeds: List<&2, K.SeedMap>, -k: Nat,
    -op: T.Edit, -serial: Nat) -> Type:
  &r: RoutedEdit -> KeyedEvidence(rows, seeds, k, op, serial, r)

def prepend_quiet(s: T.Status, -m: V.LogicalMap, -before: List<&2, V.LogicalMap>, -after: List<&2, V.LogicalMap>,
    quiet: Quiet(s, before, after)) -> Quiet(s, m <> before, m <> after):
  match s:
    case T.HeightRecorded{}:
      Unit{}
    case T.UndoRestored{}:
      Unit{}
    case T.RedoRestored{}:
      Unit{}
    case T.SameHeight{}:
      Equal.cong(List<&2, V.LogicalMap>, List<&2, V.LogicalMap>, xs => m <> xs, after, before, quiet)
    case T.InvalidHeight{}:
      Equal.cong(List<&2, V.LogicalMap>, List<&2, V.LogicalMap>, xs => m <> xs, after, before, quiet)
    case T.UndoUnavailable{}:
      Equal.cong(List<&2, V.LogicalMap>, List<&2, V.LogicalMap>, xs => m <> xs, after, before, quiet)
    case T.RedoUnavailable{}:
      Equal.cong(List<&2, V.LogicalMap>, List<&2, V.LogicalMap>, xs => m <> xs, after, before, quiet)

def head_quiet(+e: E.Effect, -m: V.LogicalMap, -tail: List<&2, V.LogicalMap>, stay: E.Stays(m, e)) ->
    Quiet(E.status_of(e), m <> tail, E.after(e) <> tail):
  match e:
    case E.ResultAt{_, T.HeightRecorded{}}:
      Unit{}
    case E.ResultAt{_, T.UndoRestored{}}:
      Unit{}
    case E.ResultAt{_, T.RedoRestored{}}:
      Unit{}
    case E.ResultAt{head, T.SameHeight{}}:
      Equal.cong(V.LogicalMap, List<&2, V.LogicalMap>, row => row <> tail, head, m, stay)
    case E.ResultAt{head, T.InvalidHeight{}}:
      Equal.cong(V.LogicalMap, List<&2, V.LogicalMap>, row => row <> tail, head, m, stay)
    case E.ResultAt{head, T.UndoUnavailable{}}:
      Equal.cong(V.LogicalMap, List<&2, V.LogicalMap>, row => row <> tail, head, m, stay)
    case E.ResultAt{head, T.RedoUnavailable{}}:
      Equal.cong(V.LogicalMap, List<&2, V.LogicalMap>, row => row <> tail, head, m, stay)

def Hit(-m: V.LogicalMap, -k: Nat) -> Type:
  {Nat.is_eq(T.tape_key(V.physical_map(m)), k) == True{} : Bool} &
  {Nat.is_eq(k, C.map_key(V.logical_map(m))) == True{} : Bool} &
  {E.key_of(m) == k : Nat}

def self_hit(+m: V.LogicalMap) -> Hit(m, E.key_of(m)):
  match m:
    case V.AtFrame{+key, _, _, _, _}:
      (N.eq_self(key), (N.eq_self(key), {==}))

def select_hit(+m: V.LogicalMap, -k: Nat, exact: {E.key_of(m) == k : Nat}) -> Hit(m, k):
  %exact : Hit(m, _)
  self_hit(m)

def MissAt(-m: V.LogicalMap, -k: Nat, -b: Bool) -> Type:
  {Nat.is_eq(T.tape_key(V.physical_map(m)), k) == b : Bool} &
  {Nat.is_eq(k, C.map_key(V.logical_map(m))) == b : Bool}

def miss_flags(+m: V.LogicalMap, +sm: K.SeedMap, +k: Nat,
    shape: {Nat.is_eq(E.key_of(m), H.seed_key(sm)) == True{} : Bool},
    no: {Nat.is_eq(H.seed_key(sm), k) == False{} : Bool}) ->
    {Nat.is_eq(T.tape_key(V.physical_map(m)), k) == False{} : Bool} &
    {Nat.is_eq(k, C.map_key(V.logical_map(m))) == False{} : Bool}:
  -a = Nat.is_eq(T.tape_key(V.physical_map(m)), k)
  -b = Nat.is_eq(k, C.map_key(V.logical_map(m)))
  -c = Nat.is_eq(E.key_of(m), k)
  -d = Nat.is_eq(H.seed_key(sm), k)
  key_no = Equal.trans(Bool, c, d, False{}, H.transfer_hit(m, sm, k, shape), no)
  %key_no : MissAt(m, k, _)
  (H.tape_hit(m, k), H.ref_hit(m, k))

def active_roster(+e: E.Effect, -m: V.LogicalMap, -rest: List<&2, V.LogicalMap>) ->
    {Q.plug_target(E.expected(e), V.cursors(rest)) ==
      expect_roster(Routed{m, e, E.after(e) <> rest}) : Maybe<&2, Q.RosterEffect>}:
  match e:
    case E.ResultAt{V.AtFrame{_, _, _, _, _}, _}:
      {==}

def move_shape(+old: V.LogicalMap, +next: V.LogicalMap, +seed: K.SeedMap,
    same: {E.key_of(next) == E.key_of(old) : Nat}, before: {Nat.is_eq(E.key_of(old), H.seed_key(seed)) == True{} : Bool}) ->
    {Nat.is_eq(E.key_of(next), H.seed_key(seed)) == True{} : Bool}:
  Equal.trans(Bool, Nat.is_eq(E.key_of(next), H.seed_key(seed)), Nat.is_eq(E.key_of(old), H.seed_key(seed)), True{},
    Equal.cong(Nat, Bool, n => Nat.is_eq(n, H.seed_key(seed)), E.key_of(next), E.key_of(old), same), before)

def front_find(-h: T.MapTape, -rest: List<&2, T.MapTape>, -k: Nat,
    hit: {Nat.is_eq(T.tape_key(h), k) == True{} : Bool}) ->
    {T.find_map(h <> rest, k) == Some{h} : Maybe<&2, T.MapTape>}:
  Equal.cong(Bool, Maybe<&2, T.MapTape>, b => T.prefer_map(b, h, T.find_map(rest, k)),
    Nat.is_eq(T.tape_key(h), k), True{}, hit)

def front_replace(-h: T.MapTape, -rest: List<&2, T.MapTape>, -k: Nat, -repl: T.MapTape,
    hit: {Nat.is_eq(T.tape_key(h), k) == True{} : Bool},
    miss: {T.replace_map(rest, k, repl) == rest : List<&2, T.MapTape>}) ->
    {T.replace_map(h <> rest, k, repl) == repl <> rest : List<&2, T.MapTape>}:
  V.cons_equal(T.MapTape, T.choose_map(Nat.is_eq(T.tape_key(h), k), repl, h), repl,
    T.replace_map(rest, k, repl), rest,
    Equal.cong(Bool, T.MapTape, b => T.choose_map(b, repl, h), Nat.is_eq(T.tape_key(h), k), True{}, hit), miss)

def front_ref(-head: C.CursorMap, -rest: List<&2, C.CursorMap>, -key: Nat, -op: C.BoundCursorAction,
    -reply: C.TargetEffect, hit: {Nat.is_eq(key, C.map_key(head)) == True{} : Bool},
    observed: {C.expected_target(head, op) == reply : C.TargetEffect}) ->
    {Q.reference_visit(head <> rest, key, op) == Q.plug_target(reply, rest) : Maybe<&2, Q.RosterEffect>}:
  -a = Q.plug_target(C.expected_target(head, op), rest)
  Equal.trans(Maybe<&2, Q.RosterEffect>, Q.reference_visit(head <> rest, key, op), a, Q.plug_target(reply, rest),
    Equal.cong(Bool, Maybe<&2, Q.RosterEffect>,
      b => Q.visit_branch(b, head, op, rest, Q.reference_visit(rest, key, op)),
      Nat.is_eq(key, C.map_key(head)), True{}, hit),
    Equal.cong(C.TargetEffect, Maybe<&2, Q.RosterEffect>, effect0 => Q.plug_target(effect0, rest),
      C.expected_target(head, op), reply, observed))

def NatPair(-a: Nat, -b: Nat) -> Type:
  {a == b : Nat} & {a == b : Nat}

def twice_nat(-a: Nat, -b: Nat, e: {a == b : Nat}) -> NatPair(a, b):
  %e : NatPair(a, _)
  ({==}, {==})

def BothKeys(-old: Nat, -next: Nat, -target: Nat) -> Type:
  {old == target : Nat} & {next == target : Nat}

def both_keys(-old: Nat, -next: Nat, -target: Nat, same: {next == old : Nat},
    exact: {old == target : Nat}) -> BothKeys(old, next, target):
  %exact : BothKeys(old, next, _)
  ({==}, same)

def at_front(+m: V.LogicalMap, +rest: List<&2, V.LogicalMap>, +seed: K.SeedMap,
    +tail: List<&2, K.SeedMap>, +k: Nat, +op: T.Edit, +n: Nat,
    +e: E.Effect, head_proof: E.agrees(m, op, n, e),
    tfind: {Nat.is_eq(T.tape_key(V.physical_map(m)), k) == True{} : Bool},
    trepl: {Nat.is_eq(T.tape_key(V.physical_map(m)), k) == True{} : Bool},
    rhit: {Nat.is_eq(k, C.map_key(V.logical_map(m))) == True{} : Bool},
    key_eq: {E.key_of(m) == k : Nat},
    shape_head: {Nat.is_eq(E.key_of(m), H.seed_key(seed)) == True{} : Bool},
    shape_tail: {H.shape(rest, tail) == True{} : Bool},
    cap_tail: {H.caps(rest) == True{} : Bool},
    tail_same: {T.replace_map(V.tapes(rest), k, V.physical_map(E.after(e))) == V.tapes(rest) : List<&2, T.MapTape>}) ->
    Witness(m <> rest, seed <> tail, k, op, n):
  (th, (rh, (same_key, (new_cap, stay)))) = head_proof
  +next = {E.after(e) : V.LogicalMap}
  +r = {Routed{m, e, next <> rest} : RoutedEdit}
  candidate_head = Equal.trans(T.MapEffect, T.edit_map(V.physical_map(m), op, n),
    T.at_head(Some{E.current_of(m)}, V.physical_map(m), op, n), E.actual(e),
    E.lift_head(m, op, n), th)
  -ko = E.key_of(m)
  +kn = {E.key_of(next) : Nat}
  -goal = Witness(m <> rest, seed <> tail, k, op, n)
  S.unpack({kn == ko : Nat}, {kn == ko : Nat}, goal, twice_nat(kn, ko, same_key),
    for_shape => for_key =>
    S.unpack({ko == k : Nat}, {kn == k : Nat}, goal, both_keys(ko, kn, k, for_key, key_eq),
      selected_key => replaced_key =>
      (r, (front_find(V.physical_map(m), V.tapes(rest), k, tfind),
        (front_replace(V.physical_map(m), V.tapes(rest), k, V.physical_map(next), trepl, tail_same),
          (Equal.trans(Maybe<&2, Q.RosterEffect>,
            Q.reference_visit(V.cursors(m <> rest), k, E.ref_op(op, n)),
            Q.plug_target(E.expected(e), V.cursors(rest)), expect_roster(r),
            front_ref(V.logical_map(m), V.cursors(rest), k, E.ref_op(op, n), E.expected(e), rhit, rh),
            active_roster(e, m, rest)),
            (candidate_head, (selected_key,
              (S.both(Nat.is_eq(kn, H.seed_key(seed)), H.shape(rest, tail),
                  move_shape(m, next, seed, for_shape, shape_head), shape_tail),
                (S.both(Nat.is_le(E.count(next), 50n), H.caps(rest), new_cap, cap_tail),
                  (head_quiet(e, m, rest, stay), replaced_key)))))))))))

def here_proofs(+m: V.LogicalMap, +rest: List<&2, V.LogicalMap>, +seed: K.SeedMap, +tail: List<&2, K.SeedMap>,
    +k: Nat, +op: T.Edit, +n: Nat, +e: E.Effect, head_proof: E.agrees(m, op, n, e),
    hits: Hit(m, k), shape_head: {Nat.is_eq(E.key_of(m), H.seed_key(seed)) == True{} : Bool},
    shape_tail: {H.shape(rest, tail) == True{} : Bool}, cap_tail: {H.caps(rest) == True{} : Bool},
    absent: {K.known(tail, k) == False{} : Bool}) -> Witness(m <> rest, seed <> tail, k, op, n):
  (th, (rh, key_eq)) = hits
  +hit = {Nat.is_eq(T.tape_key(V.physical_map(m)), k) : Bool}
  +aligned = {H.shape(rest, tail) : Bool}
  -goal = Witness(m <> rest, seed <> tail, k, op, n)
  S.unpack({hit == True{} : Bool}, {hit == True{} : Bool}, goal, H.copy_true(hit, th), tfind => trepl =>
    S.unpack({aligned == True{} : Bool}, {aligned == True{} : Bool}, goal, H.copy_true(aligned, shape_tail), one => two =>
      at_front(m, rest, seed, tail, k, op, n, e, head_proof, tfind, trepl, rh, key_eq, shape_head, one, cap_tail,
        H.replace_miss(rest, tail, k, V.physical_map(E.after(e)), two, absent))))

def here_local(+m: V.LogicalMap, +rest: List<&2, V.LogicalMap>, +seed: K.SeedMap, +tail: List<&2, K.SeedMap>,
    +k: Nat, +op: T.Edit, +n: Nat, local: E.Witness(m, op, n),
    hits: Hit(m, k), shape_head: {Nat.is_eq(E.key_of(m), H.seed_key(seed)) == True{} : Bool},
    shape_tail: {H.shape(rest, tail) == True{} : Bool}, cap_tail: {H.caps(rest) == True{} : Bool},
    absent: {K.known(tail, k) == False{} : Bool}) -> Witness(m <> rest, seed <> tail, k, op, n):
  (e, laws) = local
  here_proofs(m, rest, seed, tail, k, op, n, e, laws, hits, shape_head, shape_tail, cap_tail, absent)

def skip_roster(-h: C.CursorMap, -r: List<&2, C.CursorMap>, -key: Nat, -op: C.BoundCursorAction,
    -answer: Maybe<&2, Q.RosterEffect>, miss: {Nat.is_eq(key, C.map_key(h)) == False{} : Bool},
    tail: {Q.reference_visit(r, key, op) == answer : Maybe<&2, Q.RosterEffect>}) ->
    {Q.reference_visit(h <> r, key, op) == Q.keep_left(answer, h) : Maybe<&2, Q.RosterEffect>}:
  -sub = Q.reference_visit(r, key, op)
  Equal.trans(Maybe<&2, Q.RosterEffect>, Q.reference_visit(h <> r, key, op), Q.keep_left(sub, h), Q.keep_left(answer, h),
    Equal.cong(Bool, Maybe<&2, Q.RosterEffect>, b => Q.visit_branch(b, h, op, r, sub),
      Nat.is_eq(key, C.map_key(h)), False{}, miss),
    Equal.cong(Maybe<&2, Q.RosterEffect>, Maybe<&2, Q.RosterEffect>, sub_result => Q.keep_left(sub_result, h),
      sub, answer, tail))

def roster_prepend(+r: RoutedEdit, -m: V.LogicalMap) ->
    {Q.keep_left(expect_roster(r), V.logical_map(m)) ==
      expect_roster(Routed{selected(r), effect(r), m <> changed_rows(r)}) : Maybe<&2, Q.RosterEffect>}:
  match r:
    case Routed{_, _, _}:
      {==}

def past_front(+m: V.LogicalMap, +rest: List<&2, V.LogicalMap>, +seed: K.SeedMap, +tail: List<&2, K.SeedMap>,
    +k: Nat, +op: T.Edit, +n: Nat, +r: RoutedEdit, sub: KeyedEvidence(rest, tail, k, op, n, r),
    tmiss_find: {Nat.is_eq(T.tape_key(V.physical_map(m)), k) == False{} : Bool},
    tmiss_repl: {Nat.is_eq(T.tape_key(V.physical_map(m)), k) == False{} : Bool},
    rmiss: {Nat.is_eq(k, C.map_key(V.logical_map(m))) == False{} : Bool},
    shape_head: {Nat.is_eq(E.key_of(m), H.seed_key(seed)) == True{} : Bool}, cap_head: E.Bounded(m)) ->
    Witness(m <> rest, seed <> tail, k, op, n):
  (find, (repl, (ref, (edit_eq, (key_eq, (shape_tail, (cap_tail, (quiet, new_key)))))))) = sub
  +next = {Routed{selected(r), effect(r), m <> changed_rows(r)} : RoutedEdit}
  -row = V.physical_map(m)
  -tr = V.tapes(rest)
  -actual_target = {Some{V.physical_map(selected(r))} : Maybe<&2, T.MapTape>}
  -lookup = T.find_map(tr, k)
  -find_eq = {T.find_map(V.tapes(m <> rest), k) == actual_target : Maybe<&2, T.MapTape>}
  found = Equal.trans(Maybe<&2, T.MapTape>, T.find_map(V.tapes(m <> rest), k), lookup, actual_target,
    Equal.cong(Bool, Maybe<&2, T.MapTape>, b => T.prefer_map(b, row, lookup),
      Nat.is_eq(T.tape_key(row), k), False{}, tmiss_find), find)
  -new_tape = V.physical_map(E.after(effect(r)))
  -hit0 = Nat.is_eq(T.tape_key(row), k)
  replaced = V.cons_equal(T.MapTape, T.choose_map(hit0, new_tape, row), row,
    T.replace_map(tr, k, new_tape), V.tapes(changed_rows(r)),
    Equal.cong(Bool, T.MapTape, b => T.choose_map(b, new_tape, row), hit0, False{}, tmiss_repl), repl)
  -ro = E.ref_op(op, n)
  ro_match = Equal.trans(Maybe<&2, Q.RosterEffect>, Q.reference_visit(V.cursors(m <> rest), k, ro),
    Q.keep_left(expect_roster(r), V.logical_map(m)), expect_roster(next),
    skip_roster(V.logical_map(m), V.cursors(rest), k, ro, expect_roster(r), rmiss, ref), roster_prepend(r, m))
  (next, (found, (replaced, (ro_match, (edit_eq, (key_eq,
    (S.both(Nat.is_eq(E.key_of(m), H.seed_key(seed)), H.shape(changed_rows(r), tail), shape_head, shape_tail),
      (S.both(Nat.is_le(E.count(m), 50n), H.caps(changed_rows(r)), cap_head, cap_tail),
        (prepend_quiet(E.status_of(effect(r)), m, rest, changed_rows(r), quiet), new_key)))))))))

def copy_false(+b: Bool, e: {b == False{} : Bool}) -> {b == False{} : Bool} & {b == False{} : Bool}:
  match b:
    case False{}:
      ({==}, {==})
    case True{}:
      N.absurd_rev({True{} == False{} : Bool} & {True{} == False{} : Bool}, e)

def past_witness(+m: V.LogicalMap, +rest: List<&2, V.LogicalMap>, +seed: K.SeedMap, +tail: List<&2, K.SeedMap>,
    +k: Nat, +op: T.Edit, +n: Nat, sub: Witness(rest, tail, k, op, n),
    miss: {Nat.is_eq(T.tape_key(V.physical_map(m)), k) == False{} : Bool} &
      {Nat.is_eq(k, C.map_key(V.logical_map(m))) == False{} : Bool},
    shape_head: {Nat.is_eq(E.key_of(m), H.seed_key(seed)) == True{} : Bool}, cap_head: E.Bounded(m)) ->
    Witness(m <> rest, seed <> tail, k, op, n):
  (+r, evidence) = sub
  (t, q) = miss
  +hit = {Nat.is_eq(T.tape_key(V.physical_map(m)), k) : Bool}
  -goal = Witness(m <> rest, seed <> tail, k, op, n)
  S.unpack({hit == False{} : Bool}, {hit == False{} : Bool}, goal, copy_false(hit, t),
    find_miss => replace_miss =>
    past_front(m, rest, seed, tail, k, op, n, r, evidence, find_miss, replace_miss, q, shape_head, cap_head))

def at_known_head(+m: V.LogicalMap, +rest: List<&2, V.LogicalMap>, +seed: K.SeedMap,
    +tail: List<&2, K.SeedMap>, +k: Nat, +op: T.Edit, +n: Nat,
    head_is: {Nat.is_eq(H.seed_key(seed), k) == True{} : Bool},
    shape_head: {Nat.is_eq(E.key_of(m), H.seed_key(seed)) == True{} : Bool},
    shape_tail: {H.shape(rest, tail) == True{} : Bool}, cap_head: E.Bounded(m),
    cap_tail: {H.caps(rest) == True{} : Bool},
    unique: {Bool.not(K.known(tail, H.seed_key(seed))) == True{} : Bool}) ->
    Witness(m <> rest, seed <> tail, k, op, n):
  +mkey = {E.key_of(m) : Nat}
  +skey = {H.seed_key(seed) : Nat}
  +shape_bit = {Nat.is_eq(mkey, skey) : Bool}
  -goal = Witness(m <> rest, seed <> tail, k, op, n)
  S.unpack({skey == k : Nat}, {skey == k : Nat}, goal,
    twice_nat(skey, k, N.eq_yes(skey, k, head_is)), a => b =>
    S.unpack({shape_bit == True{} : Bool}, {shape_bit == True{} : Bool}, goal,
      H.copy_true(shape_bit, shape_head), for_key => for_shape =>
      (
        actual_key = Equal.trans(Nat, mkey, skey, k, N.eq_yes(mkey, skey, for_key), a)
        tail_no = Equal.trans(Bool, K.known(tail, k), K.known(tail, skey), False{},
          Equal.cong(Nat, Bool, key => K.known(tail, key), k, skey, Equal.sym(Nat, skey, k, b)),
          H.not_true_to_false(K.known(tail, skey), unique))
        here_local(m, rest, seed, tail, k, op, n, E.local(m, op, n, cap_head),
          select_hit(m, k, actual_key), for_shape, shape_tail, cap_tail, tail_no)
      )))

def Continue(-rest: List<&2, V.LogicalMap>, -tail: List<&2, K.SeedMap>, -k: Nat, -op: T.Edit, -n: Nat) -> Type:
  {H.shape(rest, tail) == True{} : Bool} -> {H.caps(rest) == True{} : Bool} ->
  {K.valid_roster(tail) == True{} : Bool} -> {K.known(tail, k) == True{} : Bool} ->
  Witness(rest, tail, k, op, n)

def choose_route(+hit: Bool, +m: V.LogicalMap, +rest: List<&2, V.LogicalMap>, +seed: K.SeedMap,
    +tail: List<&2, K.SeedMap>, +k: Nat, +op: T.Edit, +n: Nat,
    test: {Nat.is_eq(H.seed_key(seed), k) == hit : Bool},
    shape_head: {Nat.is_eq(E.key_of(m), H.seed_key(seed)) == True{} : Bool},
    shape_tail: {H.shape(rest, tail) == True{} : Bool}, cap_head: E.Bounded(m),
    cap_tail: {H.caps(rest) == True{} : Bool},
    unique: {Bool.not(K.known(tail, H.seed_key(seed))) == True{} : Bool},
    valid_tail: {K.valid_roster(tail) == True{} : Bool}, known: {Bool.or(hit, K.known(tail, k)) == True{} : Bool},
    recur: Continue(rest, tail, k, op, n)) -> Witness(m <> rest, seed <> tail, k, op, n):
  match hit:
    case True{}:
      at_known_head(m, rest, seed, tail, k, op, n, test, shape_head, shape_tail, cap_head, cap_tail, unique)
    case False{}:
      +shape_bit = {Nat.is_eq(E.key_of(m), H.seed_key(seed)) : Bool}
      -goal = Witness(m <> rest, seed <> tail, k, op, n)
      S.unpack({shape_bit == True{} : Bool}, {shape_bit == True{} : Bool}, goal,
        H.copy_true(shape_bit, shape_head), for_hit => for_shape =>
        past_witness(m, rest, seed, tail, k, op, n, recur(shape_tail, cap_tail, valid_tail, known),
          miss_flags(m, seed, k, for_hit, test), for_shape, cap_head))

def suffix_validity(+key: Nat, +door: U32, +h: U32, +tail: List<&2, K.SeedMap>,
    e: {K.valid_roster(K.InitMap{key, door, h} <> tail) == True{} : Bool}) ->
    {Bool.not(K.known(tail, key)) == True{} : Bool} & {K.valid_roster(tail) == True{} : Bool}:
  +uniq = {Bool.not(K.known(tail, key)) : Bool}
  +rest = {K.valid_roster(tail) : Bool}
  d_tail = N.and_r(U32.is_lt(0, door), Bool.and(U32.is_lt(door, h), Bool.and(U32.is_le(h, 100000), Bool.and(uniq, rest))), e)
  h_tail = N.and_r(U32.is_lt(door, h), Bool.and(U32.is_le(h, 100000), Bool.and(uniq, rest)), d_tail)
  limit_tail = N.and_r(U32.is_le(h, 100000), Bool.and(uniq, rest), h_tail)
  H.split_true(uniq, rest, limit_tail)

def route(+rows: List<&2, V.LogicalMap>, +seeds: List<&2, K.SeedMap>, +k: Nat, +op: T.Edit, +n: Nat,
    aligned: {H.shape(rows, seeds) == True{} : Bool}, budget: {H.caps(rows) == True{} : Bool},
    valid: {K.valid_roster(seeds) == True{} : Bool}, known: {K.known(seeds, k) == True{} : Bool}) ->
    Witness(rows, seeds, k, op, n):
  match rows seeds:
    case Nil{} Nil{}:
      N.absurd(Witness(rows, seeds, k, op, n), known)
    case Nil{} _ <> _:
      N.absurd(Witness(rows, seeds, k, op, n), aligned)
    case _ <> _ Nil{}:
      N.absurd(Witness(rows, seeds, k, op, n), aligned)
    case +m <> +rest K.InitMap{+sk, +sd, +sh} <> +tail:
      +seed = {K.InitMap{sk, sd, sh} : K.SeedMap}
      +head = {Nat.is_eq(E.key_of(m), sk) : Bool}
      +last = {H.shape(rest, tail) : Bool}
      +c0 = {Nat.is_le(E.count(m), 50n) : Bool}
      +c1 = {H.caps(rest) : Bool}
      +uniq = {Bool.not(K.known(tail, sk)) : Bool}
      +tail_valid = {K.valid_roster(tail) : Bool}
      -goal = Witness(rows, seeds, k, op, n)
      S.unpack({head == True{} : Bool}, {last == True{} : Bool}, goal, H.split_true(head, last, aligned),
        sh0 => sh1 =>
        S.unpack({c0 == True{} : Bool}, {c1 == True{} : Bool}, goal, H.split_true(c0, c1, budget),
          b0 => b1 =>
          S.unpack({uniq == True{} : Bool}, {tail_valid == True{} : Bool}, goal, suffix_validity(sk, sd, sh, tail, valid),
            unique => valid_rest =>
            choose_route(Nat.is_eq(sk, k), m, rest, seed, tail, k, op, n, {==}, sh0, sh1, b0, b1,
              unique, valid_rest, known,
              sh_next => cap_next => valid_next => known_next =>
                route(rest, tail, k, op, n, sh_next, cap_next, valid_next, known_next)))))
