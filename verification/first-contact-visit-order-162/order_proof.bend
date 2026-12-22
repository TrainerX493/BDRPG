import Base
import ./subject.bend as S
import ./statements.bend as L

# Only proof lemmas; declaration bytes are not modified.
def false_motive(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def false_not_true(p: {False{} == True{} : Bool}) -> Empty:
  %p : false_motive(_)
  Unit{}

def zero_le(n: Nat) -> {Nat.is_le(0n, n) == True{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+_:
      {==}

def nat_refl(n: Nat) -> {Nat.is_le(n, n) == True{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      nat_refl(p)

def nat_trans(a: Nat, b: Nat, c: Nat, ab: {Nat.is_le(a, b) == True{} : Bool},
    bc: {Nat.is_le(b, c) == True{} : Bool}) -> {Nat.is_le(a, c) == True{} : Bool}:
  match a b c:
    case 0n _ z:
      zero_le(z)
    case 1n+p 0n z:
      Empty.absurd({Nat.is_le(1n+p, z) == True{} : Bool}, false_not_true(ab))
    case 1n+p 1n+_ 0n:
      Empty.absurd({Nat.is_le(1n+p, 0n) == True{} : Bool}, false_not_true(bc))
    case 1n+p 1n+q 1n+r:
      nat_trans(p, q, r, ab, bc)

def nat_antisym(a: Nat, b: Nat, ab: {Nat.is_le(a, b) == True{} : Bool},
    ba: {Nat.is_le(b, a) == True{} : Bool}) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, false_not_true(ba))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, false_not_true(ab))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, p, q, nat_antisym(p, q, ab, ba))

def not_lt_le(a: Nat, b: Nat) ->
    {Bool.not(Nat.is_lt(b, a)) == Nat.is_le(a, b) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      not_lt_le(p, q)

def lt_le(a: Nat, b: Nat, lt: {Nat.is_lt(a, b) == True{} : Bool}) ->
    {Nat.is_le(a, b) == True{} : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+p 0n:
      Empty.absurd({Nat.is_le(1n+p, 0n) == True{} : Bool}, false_not_true(lt))
    case 1n+p 1n+q:
      lt_le(p, q, lt)

# Independent key order: induction on the distances, then the slots
# in the all-zero distance case. No numeric fixture expansion.
def key_refl(d: Nat, j: Nat) -> {L.key_le(d, d, j, j) == True{} : Bool}:
  match d:
    case 0n:
      nat_refl(j)
    case 1n+p:
      key_refl(p, j)

def key_trans(d: Nat, e: Nat, f: Nat, j: Nat, i: Nat, k: Nat,
    ab: {L.key_le(d, e, j, i) == True{} : Bool},
    bc: {L.key_le(e, f, i, k) == True{} : Bool}) ->
    {L.key_le(d, f, j, k) == True{} : Bool}:
  match d e f:
    case 0n 0n 0n:
      nat_trans(j, i, k, ab, bc)
    case 0n 0n 1n+_:
      {==}
    case 0n 1n+_ 0n:
      Empty.absurd({L.key_le(0n, 0n, j, k) == True{} : Bool}, false_not_true(bc))
    case 0n 1n+_ 1n+_:
      {==}
    case 1n+p 0n z:
      Empty.absurd({L.key_le(1n+p, z, j, k) == True{} : Bool}, false_not_true(ab))
    case 1n+p 1n+_ 0n:
      Empty.absurd({L.key_le(1n+p, 0n, j, k) == True{} : Bool}, false_not_true(bc))
    case 1n+p 1n+q 1n+r:
      key_trans(p, q, r, j, i, k, ab, bc)

def bump_key(a: S.Key) -> S.Key:
  S.ContactKey{d, j} = a
  S.ContactKey{1n+d, j}

def key_antisym(d: Nat, e: Nat, j: Nat, i: Nat,
    ab: {L.key_le(d, e, j, i) == True{} : Bool},
    ba: {L.key_le(e, d, i, j) == True{} : Bool}) ->
    {S.ContactKey{d, j} == S.ContactKey{e, i} : S.Key}:
  match d e:
    case 0n 0n:
      Equal.cong(Nat, S.Key, n => S.ContactKey{0n, n}, j, i, nat_antisym(j, i, ab, ba))
    case 0n 1n+q:
      Empty.absurd({S.ContactKey{0n, j} == S.ContactKey{1n+q, i} : S.Key}, false_not_true(ba))
    case 1n+p 0n:
      Empty.absurd({S.ContactKey{1n+p, j} == S.ContactKey{0n, i} : S.Key}, false_not_true(ab))
    case 1n+p 1n+q:
      Equal.cong(S.Key, S.Key, bump_key, S.ContactKey{p, j}, S.ContactKey{q, i},
        key_antisym(p, q, j, i, ab, ba))

def refl(a: S.Observation) -> {L.at_most(a, a) == True{} : Bool}:
  match a:
    case S.Miss{}:
      {==}
    case S.Hit{S.ContactKey{d, j}}:
      key_refl(d, j)

# Expose the sole Key constructor before reducing the nested Hit order.
def hit_at_most_miss(k: S.Key) -> {L.at_most(S.Hit{k}, S.Miss{}) == True{} : Bool}:
  match k:
    case S.ContactKey{_, _}:
      {==}

def trans(a: S.Observation, b: S.Observation, c: S.Observation,
    ab: {L.at_most(a, b) == True{} : Bool}, bc: {L.at_most(b, c) == True{} : Bool}) ->
    {L.at_most(a, c) == True{} : Bool}:
  match a b c:
    case S.Miss{} S.Miss{} S.Miss{}:
      {==}
    case S.Miss{} S.Miss{} S.Hit{k}:
      Empty.absurd({L.at_most(S.Miss{}, S.Hit{k}) == True{} : Bool}, false_not_true(bc))
    case S.Miss{} S.Hit{_} z:
      Empty.absurd({L.at_most(S.Miss{}, z) == True{} : Bool}, false_not_true(ab))
    case S.Hit{k} S.Miss{} S.Miss{}:
      hit_at_most_miss(k)
    case S.Hit{a} S.Miss{} S.Hit{c}:
      Empty.absurd({L.at_most(S.Hit{a}, S.Hit{c}) == True{} : Bool}, false_not_true(bc))
    case S.Hit{k} S.Hit{_} S.Miss{}:
      hit_at_most_miss(k)
    case S.Hit{S.ContactKey{d, j}} S.Hit{S.ContactKey{e, i}} S.Hit{S.ContactKey{f, k}}:
      key_trans(d, e, f, j, i, k, ab, bc)

def antisym(a: S.Observation, b: S.Observation,
    ab: {L.at_most(a, b) == True{} : Bool}, ba: {L.at_most(b, a) == True{} : Bool}) ->
    {a == b : S.Observation}:
  match a b:
    case S.Miss{} S.Miss{}:
      {==}
    case S.Miss{} S.Hit{k}:
      Empty.absurd({S.Miss{} == S.Hit{k} : S.Observation}, false_not_true(ab))
    case S.Hit{k} S.Miss{}:
      Empty.absurd({S.Hit{k} == S.Miss{} : S.Observation}, false_not_true(ba))
    case S.Hit{S.ContactKey{d, j}} S.Hit{S.ContactKey{e, i}}:
      Equal.cong(S.Key, S.Observation, k => S.Hit{k}, S.ContactKey{d, j}, S.ContactKey{e, i},
        key_antisym(d, e, j, i, ab, ba))

# Relate the subject's Boolean strict-improvement comparator to the
# independent recursive non-strict order.
def not_better_key(d: Nat, e: Nat, j: Nat, i: Nat) ->
    {Bool.not(S.better(S.ContactKey{e, i}, S.ContactKey{d, j})) == L.key_le(d, e, j, i) : Bool}:
  match d e:
    case 0n 0n:
      not_lt_le(j, i)
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      not_better_key(p, q, j, i)

def better_key_le(d: Nat, e: Nat, j: Nat, i: Nat,
    yes: {S.better(S.ContactKey{d, j}, S.ContactKey{e, i}) == True{} : Bool}) ->
    {L.key_le(d, e, j, i) == True{} : Bool}:
  match d e:
    case 0n 0n:
      lt_le(j, i, yes)
    case 0n 1n+_:
      {==}
    case 1n+p 0n:
      Empty.absurd({L.key_le(1n+p, 0n, j, i) == True{} : Bool}, false_not_true(yes))
    case 1n+p 1n+q:
      better_key_le(p, q, j, i, yes)

def keep_key_le(d: Nat, e: Nat, j: Nat, i: Nat,
    no: {S.better(S.ContactKey{e, i}, S.ContactKey{d, j}) == False{} : Bool}) ->
    {L.key_le(d, e, j, i) == True{} : Bool}:
  Equal.trans(Bool, L.key_le(d, e, j, i),
    Bool.not(S.better(S.ContactKey{e, i}, S.ContactKey{d, j})), True{},
    Equal.sym(Bool, Bool.not(S.better(S.ContactKey{e, i}, S.ContactKey{d, j})),
      L.key_le(d, e, j, i), not_better_key(d, e, j, i)),
    Equal.cong(Bool, Bool, b => Bool.not(b),
      S.better(S.ContactKey{e, i}, S.ContactKey{d, j}), False{}, no))

def Origin(-picked: S.Observation, -a: S.Observation, -b: S.Observation) -> Type:
  Or({picked == a : S.Observation}, {picked == b : S.Observation})

def Bounds(-picked: S.Observation, -a: S.Observation, -b: S.Observation) -> Type:
  Pair({L.at_most(picked, a) == True{} : Bool}, {L.at_most(picked, b) == True{} : Bool})

def OfferFacts(-picked: S.Observation, -a: S.Observation, -b: S.Observation) -> Type:
  Pair(Origin(picked, a, b), Bounds(picked, a, b))

# Explicit Bool argument preserves the scrutinee's equality to the
# actual subject comparator; we do not assume arbitrary picked values.
def hit_choice(a: S.Key, b: S.Key, wins: Bool,
    checked: {S.better(b, a) == wins : Bool}) ->
    OfferFacts(Bool.pick(S.Observation, wins, S.Hit{b}, S.Hit{a}), S.Hit{a}, S.Hit{b}):
  match a b wins:
    case S.ContactKey{+d, +j} S.ContactKey{e, i} False{}:
      (Inl{{==}}, (key_refl(d, j), keep_key_le(d, e, j, i, checked)))
    case S.ContactKey{d, j} S.ContactKey{+e, +i} True{}:
      (Inr{{==}}, (better_key_le(e, d, i, j, checked), key_refl(e, i)))

def offer_facts(a: S.Observation, b: S.Observation) -> OfferFacts(S.offer(a, b), a, b):
  match a b:
    case S.Miss{} S.Miss{}:
      (Inl{{==}}, ({==}, {==}))
    case S.Miss{} S.Hit{+k}:
      (Inr{{==}}, (hit_at_most_miss(k), refl(S.Hit{k})))
    case S.Hit{+k} S.Miss{}:
      (Inl{{==}}, (refl(S.Hit{k}), hit_at_most_miss(k)))
    case S.Hit{+x} S.Hit{+y}:
      hit_choice(x, y, S.better(y, x), {==})
