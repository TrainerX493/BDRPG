import Base
import ./identity.bend as M
import ./identity_spec.bend as S
import ./memory.bend as A

def branches(yes: Bool, -left: Maybe<&2, M.Identity>, -right: Maybe<&2, M.Identity>,
    keep_left: {A.durable(left) == left : Maybe<&2, M.Identity>},
    keep_right: {A.durable(right) == right : Maybe<&2, M.Identity>}) ->
    {A.durable(A.choose(yes, left, right)) == A.choose(yes, left, right) : Maybe<&2, M.Identity>}:
  match yes:
    case False{}:
      keep_right
    case True{}:
      keep_left

def selected(live: Bool, rev: Bool, target: Bool, k: M.Identity) -> Maybe<&2, M.Identity>:
  A.choose(Bool.and(Bool.and(live, rev), target), Some{k}, None{})

def survives(live: Bool, rev: Bool, target: Bool, -k: M.Identity,
    checked: {A.durable(Some{k}) == A.choose(live, Some{k}, None{}) : Maybe<&2, M.Identity>}) ->
    {A.durable(selected(live, rev, target, k)) == selected(live, rev, target, k) : Maybe<&2, M.Identity>}:
  match live:
    case False{}:
      {==}
    case True{}:
      branches(Bool.and(rev, target), Some{k}, None{}, checked, {==})

# A Rejected row can be displayed, but never comes back from a prefix search.
def durable(past: List<&2, S.Fact>, +m: Nat, +r: Nat, +who: List<&2, Nat>) ->
    {A.durable(S.preference(past, m, r, who)) == S.preference(past, m, r, who) : Maybe<&2, M.Identity>}:
  match past:
    case Nil{}:
      {==}
    case Con{S.Refusal{_}, rest}:
      durable(rest, m, r, who)
    case Con{S.Listing{M.Page{a, b, t, _, _}}, rest}:
      changed = Nat.is_ne(r, b) || Bool.not(S.equal(who, S.object(t)))
      branches(Bool.and(Nat.is_eq(m, a), changed), None{}, S.preference(rest, m, r, who),
        {==}, durable(rest, m, r, who))
    case Con{S.Picked{a, b, t, M.Identity{+p, s, d}}, rest}:
      -k = {M.Identity{p, s, d} : M.Identity}
      +live = Nat.is_ne(S.kind(p), 0n)
      +rev = Nat.is_eq(r, b)
      +target = S.equal(who, S.object(t))
      branches(Nat.is_eq(m, a), selected(live, rev, target, k), S.preference(rest, m, r, who),
        survives(live, rev, target, k, {==}), durable(rest, m, r, who))

def both(a: Bool, -b: Bool, -P: Type, ok: {Bool.and(a, b) == True{} : Bool},
    use: {a == True{} : Bool} -> {b == True{} : Bool} -> P) -> P:
  match a:
    case False{}:
      A.absurd(P, ok)
    case True{}:
      use({==}, ok)

def same_code(xs: List<&2, Nat>, ys: List<&2, Nat>, ok: {S.equal(xs, ys) == True{} : Bool}) ->
    {xs == ys : List<&2, Nat>}:
  match xs ys:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{_, _}:
      A.absurd({xs == ys : List<&2, Nat>}, ok)
    case Con{_, _} Nil{}:
      A.absurd({xs == ys : List<&2, Nat>}, ok)
    case Con{+x, xt} Con{+y, yt}:
      both(Nat.is_eq(x, y), S.equal(xt, yt), {xs == ys : List<&2, Nat>}, ok, head => tail =>
        %A.number(x, y, head) : {xs == _ <> yt : List<&2, Nat>}
        %same_code(xt, yt, tail) : {xs == x <> _ : List<&2, Nat>}
        {==})

def unchanged(past: List<&2, S.Fact>, +m: Nat, +r: Nat, +who: List<&2, Nat>, a: Nat, b: Nat, z: List<&2, Nat>,
    owner: {Nat.is_eq(m, a) == True{} : Bool}, rev: {Nat.is_eq(r, b) == True{} : Bool},
    target: {S.equal(who, z) == True{} : Bool}) ->
    {A.durable(S.preference(past, a, b, z)) == S.preference(past, m, r, who) : Maybe<&2, M.Identity>}:
  -rhs = S.preference(past, m, r, who)
  %A.number(m, a, owner) : {A.durable(S.preference(past, _, b, z)) == rhs : Maybe<&2, M.Identity>}
  %A.number(r, b, rev) : {A.durable(S.preference(past, m, _, z)) == rhs : Maybe<&2, M.Identity>}
  %same_code(who, z, target) : {A.durable(S.preference(past, m, r, _)) == rhs : Maybe<&2, M.Identity>}
  durable(past, m, r, who)

def listed(same: Bool, rev: Bool, target: Bool, -prior: Maybe<&2, M.Identity>, -old: Maybe<&2, M.Identity>,
    stable: {same == True{} : Bool} -> {rev == True{} : Bool} -> {target == True{} : Bool} ->
      {A.durable(prior) == old : Maybe<&2, M.Identity>}) ->
    {A.scoped(same, rev, target, A.durable(prior), old) ==
      A.choose(Bool.and(same, Bool.or(Bool.not(rev), Bool.not(target))), None{}, old) : Maybe<&2, M.Identity>}:
  match same rev target:
    case False{} _ _:
      {==}
    case True{} False{} _:
      {==}
    case True{} True{} False{}:
      {==}
    case True{} True{} True{}:
      stable({==}, {==}, {==})

def picked(live: Bool, rev: Bool, target: Bool, -same: Bool, -k: M.Identity, -old: Maybe<&2, M.Identity>) ->
    {A.scoped(same, rev, target, A.choose(live, Some{k}, None{}), old) ==
      A.choose(same, selected(live, rev, target, k), old) : Maybe<&2, M.Identity>}:
  match live rev target:
    case True{} _ _:
      {==}
    case False{} False{} _:
      {==}
    case False{} True{} False{}:
      {==}
    case False{} True{} True{}:
      {==}

# Reconstruct one ledger from newest-first facts. A listing saves the old preference,
# not its visible fallback, so a later filter change can restore the explicit choice.
def tabs(past: List<&2, S.Fact>) -> List<&2, M.Slot>:
  match past:
    case Nil{}:
      Nil{}
    case Con{S.Refusal{_}, rest}:
      tabs(rest)
    case Con{S.Picked{a, b, z, k}, rest}:
      M.save(Some{k}, a, b, z, tabs(rest))
    case Con{S.Listing{M.Page{+a, +b, +z, _, _}}, +rest}:
      M.save(S.preference(rest, a, b, S.object(z)), a, b, z, tabs(rest))

def recall(past: List<&2, S.Fact>, +m: Nat, +r: Nat, +t: Maybe<&2, M.Target>) ->
    {M.recall(tabs(past), m, r, t) == S.preference(past, m, r, S.object(t)) : Maybe<&2, M.Identity>}:
  match past:
    case Nil{}:
      {==}
    case Con{S.Refusal{_}, rest}:
      recall(rest, m, r, t)
    case Con{S.Picked{+a, +b, +z, M.Identity{+p, +s, +d}}, +rest}:
      -lhs = M.recall(tabs(past), m, r, t)
      +k = {M.Identity{p, s, d} : M.Identity}
      +rev = Nat.is_eq(r, b)
      +target = S.equal(S.object(t), S.object(z))
      %picked(Nat.is_ne(S.kind(p), 0n), rev, target, Nat.is_eq(m, a), k,
        S.preference(rest, m, r, S.object(t))) : {lhs == _ : Maybe<&2, M.Identity>}
      %recall(rest, m, r, t) :
        {lhs == A.scoped(Nat.is_eq(m, a), rev, target, A.durable(Some{k}), _) : Maybe<&2, M.Identity>}
      A.save(Some{k}, a, b, z, tabs(rest), m, r, t)
    case Con{S.Listing{M.Page{+a, +b, +z, _, _}}, +rest}:
      -lhs = M.recall(tabs(past), m, r, t)
      +prior = S.preference(rest, a, b, S.object(z))
      +rev = Nat.is_eq(r, b)
      +target = S.equal(S.object(t), S.object(z))
      %listed(Nat.is_eq(m, a), rev, target, prior, S.preference(rest, m, r, S.object(t)),
        unchanged(rest, m, r, S.object(t), a, b, S.object(z))) : {lhs == _ : Maybe<&2, M.Identity>}
      %recall(rest, m, r, t) :
        {lhs == A.scoped(Nat.is_eq(m, a), rev, target, A.durable(prior), _) : Maybe<&2, M.Identity>}
      A.save(prior, a, b, z, tabs(rest), m, r, t)
