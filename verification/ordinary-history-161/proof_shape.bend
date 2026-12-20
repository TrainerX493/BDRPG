import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/bound_cursor_candidate.bend as C
import ./proof_numbers.bend as N
import ./proof_views.bend as V
import ./proof_seed.bend as S
import ./proof_edit.bend as E

def seed_key(x: K.SeedMap) -> Nat:
  K.InitMap{k, _, _} = x
  k

def shape(rows: List<&2, V.LogicalMap>, seeds: List<&2, K.SeedMap>) -> Bool:
  match rows seeds:
    case Nil{} Nil{}:
      True{}
    case r <> rest s <> tail:
      Bool.and(Nat.is_eq(E.key_of(r), seed_key(s)), shape(rest, tail))
    case _ _:
      False{}

def caps(rows: List<&2, V.LogicalMap>) -> Bool:
  match rows:
    case Nil{}:
      True{}
    case x <> rest:
      Bool.and(Nat.is_le(E.count(x), 50n), caps(rest))

def copy_true(+b: Bool, e: {b == True{} : Bool}) -> {b == True{} : Bool} & {b == True{} : Bool}:
  match b:
    case True{}:
      ({==}, {==})
    case False{}:
      N.absurd({False{} == True{} : Bool} & {False{} == True{} : Bool}, e)

def split_true(+a: Bool, +b: Bool, e: {Bool.and(a, b) == True{} : Bool}) ->
    {a == True{} : Bool} & {b == True{} : Bool}:
  S.roster_and(a, b, e)

def split_false(+a: Bool, +b: Bool, e: {Bool.or(a, b) == False{} : Bool}) ->
    {a == False{} : Bool} & {b == False{} : Bool}:
  match a:
    case False{}:
      ({==}, e)
    case True{}:
      N.absurd_rev({True{} == False{} : Bool} & {b == False{} : Bool}, e)

def true_or_tail(+a: Bool, +b: Bool, head: {a == False{} : Bool}, e: {Bool.or(a, b) == True{} : Bool}) ->
    {b == True{} : Bool}:
  match a:
    case False{}:
      e
    case True{}:
      N.absurd_rev({b == True{} : Bool}, head)

def false_to_not_true(+a: Bool, e: {a == False{} : Bool}) -> {Bool.not(a) == True{} : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      N.absurd_rev({False{} == True{} : Bool}, e)

def not_true_to_false(+a: Bool, e: {Bool.not(a) == True{} : Bool}) -> {a == False{} : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      N.absurd({True{} == False{} : Bool}, e)

def start_shape(+seeds: List<&2, K.SeedMap>) -> {shape(S.start_rows(seeds), seeds) == True{} : Bool}:
  match seeds:
    case Nil{}:
      {==}
    case K.InitMap{+k, d, h} <> +rest:
      S.both(Nat.is_eq(k, k), shape(S.start_rows(rest), rest), N.eq_self(k), start_shape(rest))

def start_caps(+seeds: List<&2, K.SeedMap>) -> {caps(S.start_rows(seeds)) == True{} : Bool}:
  match seeds:
    case Nil{}:
      {==}
    case K.InitMap{_, _, _} <> rest:
      start_caps(rest)

def t_key(+m: V.LogicalMap) -> {T.tape_key(V.physical_map(m)) == E.key_of(m) : Nat}:
  match m:
    case V.AtFrame{_, _, _, _, _}:
      {==}

def q_key(+m: V.LogicalMap) -> {C.map_key(V.logical_map(m)) == E.key_of(m) : Nat}:
  match m:
    case V.AtFrame{_, _, _, _, _}:
      {==}

def tape_hit(+m: V.LogicalMap, +target: Nat) ->
    {Nat.is_eq(T.tape_key(V.physical_map(m)), target) == Nat.is_eq(E.key_of(m), target) : Bool}:
  Equal.cong(Nat, Bool, n => Nat.is_eq(n, target), T.tape_key(V.physical_map(m)), E.key_of(m), t_key(m))

def ref_hit(+m: V.LogicalMap, +target: Nat) ->
    {Nat.is_eq(target, C.map_key(V.logical_map(m))) == Nat.is_eq(E.key_of(m), target) : Bool}:
  Equal.trans(Bool, Nat.is_eq(target, C.map_key(V.logical_map(m))), Nat.is_eq(target, E.key_of(m)),
    Nat.is_eq(E.key_of(m), target),
    Equal.cong(Nat, Bool, k => Nat.is_eq(target, k), C.map_key(V.logical_map(m)), E.key_of(m), q_key(m)),
    N.eq_order(target, E.key_of(m)))

def transfer_hit(+m: V.LogicalMap, +sm: K.SeedMap, +k: Nat,
    same: {Nat.is_eq(E.key_of(m), seed_key(sm)) == True{} : Bool}) ->
    {Nat.is_eq(E.key_of(m), k) == Nat.is_eq(seed_key(sm), k) : Bool}:
  Equal.cong(Nat, Bool, n => Nat.is_eq(n, k), E.key_of(m), seed_key(sm), N.eq_yes(E.key_of(m), seed_key(sm), same))

def known_gate(+m: V.LogicalMap, +sm: K.SeedMap, +rest: List<&2, V.LogicalMap>, +tail: List<&2, K.SeedMap>, +k: Nat,
    hm: {Nat.is_eq(E.key_of(m), seed_key(sm)) == True{} : Bool},
    rt: {Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(rest), k)) == K.known(tail, k) : Bool}) ->
    {Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(m <> rest), k)) == K.known(sm <> tail, k) : Bool}:
  match sm:
    case K.InitMap{_, _, _}:
      +here = {V.physical_map(m) : T.MapTape}
      +there = {T.find_map(V.tapes(rest), k) : Maybe<&2, T.MapTape>}
      +a = {Nat.is_eq(T.tape_key(here), k) : Bool}
      -b = Nat.is_eq(seed_key(sm), k)
      -old = Maybe.is_some(&2, T.MapTape, there)
      -new = K.known(tail, k)
      key_match = Equal.trans(Bool, a, Nat.is_eq(E.key_of(m), k), b, tape_hit(m, k), transfer_hit(m, sm, k, hm))
      Equal.trans(Bool, Maybe.is_some(&2, T.MapTape, T.prefer_map(a, here, there)), Bool.or(a, old),
        K.known(sm <> tail, k), S.prefer_seen(a, here, there),
        Equal.trans(Bool, Bool.or(a, old), Bool.or(b, old), Bool.or(b, new),
          Equal.cong(Bool, Bool, h => Bool.or(h, old), a, b, key_match),
          Equal.cong(Bool, Bool, t => Bool.or(b, t), old, new, rt)))

def known_matches(+rows: List<&2, V.LogicalMap>, +seeds: List<&2, K.SeedMap>, +k: Nat,
    aligned: {shape(rows, seeds) == True{} : Bool}) ->
    {Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(rows), k)) == K.known(seeds, k) : Bool}:
  match rows seeds:
    case Nil{} Nil{}:
      {==}
    case +m <> +rest +sm <> +tail:
      +first = {Nat.is_eq(E.key_of(m), seed_key(sm)) : Bool}
      +last = {shape(rest, tail) : Bool}
      -goal = {Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(rows), k)) == K.known(seeds, k) : Bool}
      S.unpack({first == True{} : Bool}, {last == True{} : Bool}, goal, split_true(first, last, aligned),
        x => proof => known_gate(m, sm, rest, tail, k, x, known_matches(rest, tail, k, proof)))
    case Nil{} _ <> _:
      N.absurd({Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(rows), k)) == K.known(seeds, k) : Bool}, aligned)
    case _ <> _ Nil{}:
      N.absurd({Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(rows), k)) == K.known(seeds, k) : Bool}, aligned)

def miss_choice(+m: V.LogicalMap, +sm: K.SeedMap, +k: Nat, -repl: T.MapTape,
    same: {Nat.is_eq(E.key_of(m), seed_key(sm)) == True{} : Bool},
    miss: {Nat.is_eq(seed_key(sm), k) == False{} : Bool}) ->
    {T.choose_map(Nat.is_eq(T.tape_key(V.physical_map(m)), k), repl, V.physical_map(m)) ==
      V.physical_map(m) : T.MapTape}:
  -tape = V.physical_map(m)
  -a = Nat.is_eq(T.tape_key(tape), k)
  -b = Nat.is_eq(E.key_of(m), k)
  -c = Nat.is_eq(seed_key(sm), k)
  goal = Equal.trans(Bool, a, b, False{}, tape_hit(m, k),
    Equal.trans(Bool, b, c, False{}, transfer_hit(m, sm, k, same), miss))
  Equal.cong(Bool, T.MapTape, hit => T.choose_map(hit, repl, tape), a, False{}, goal)

def replace_miss(+rows: List<&2, V.LogicalMap>, +seeds: List<&2, K.SeedMap>, +k: Nat, +repl: T.MapTape,
    aligned: {shape(rows, seeds) == True{} : Bool}, missing: {K.known(seeds, k) == False{} : Bool}) ->
    {T.replace_map(V.tapes(rows), k, repl) == V.tapes(rows) : List<&2, T.MapTape>}:
  match rows seeds:
    case Nil{} Nil{}:
      {==}
    case +m <> +rest K.InitMap{+sk, sd, sh} <> +tail:
      +sm = {K.InitMap{sk, sd, sh} : K.SeedMap}
      +head = {Nat.is_eq(E.key_of(m), seed_key(sm)) : Bool}
      +last = {shape(rest, tail) : Bool}
      +ask = {Nat.is_eq(seed_key(sm), k) : Bool}
      +later = {K.known(tail, k) : Bool}
      -goal = {T.replace_map(V.tapes(rows), k, repl) == V.tapes(rows) : List<&2, T.MapTape>}
      S.unpack({head == True{} : Bool}, {last == True{} : Bool}, goal, split_true(head, last, aligned),
        key_equal => shape_rest =>
        S.unpack({ask == False{} : Bool}, {later == False{} : Bool}, goal, split_false(ask, later, missing),
          nohead => notail =>
          V.cons_equal(T.MapTape, T.choose_map(Nat.is_eq(T.tape_key(V.physical_map(m)), k), repl, V.physical_map(m)),
            V.physical_map(m), T.replace_map(V.tapes(rest), k, repl), V.tapes(rest),
            miss_choice(m, sm, k, repl, key_equal, nohead),
            replace_miss(rest, tail, k, repl, shape_rest, notail))))
    case Nil{} _ <> _:
      N.absurd({T.replace_map(V.tapes(rows), k, repl) == V.tapes(rows) : List<&2, T.MapTape>}, aligned)
    case _ <> _ Nil{}:
      N.absurd({T.replace_map(V.tapes(rows), k, repl) == V.tapes(rows) : List<&2, T.MapTape>}, aligned)

