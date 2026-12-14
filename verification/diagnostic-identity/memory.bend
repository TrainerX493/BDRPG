import Base
import ./identity.bend as M
import ./identity_spec.bend as S
import ./codes.bend as C

def contradict(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def absurd(-P: Type, e: {False{} == True{} : Bool}) -> P:
  Empty.absurd(P, %e : contradict(_); Unit{})

def number(x: Nat, y: Nat, e: {Nat.is_eq(x, y) == True{} : Bool}) -> {x == y : Nat}:
  match x y:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      absurd({x == y : Nat}, e)
    case 1n+p 0n:
      absurd({x == y : Nat}, e)
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, n => 1n+n, p, q, number(p, q, e))

def choose(yes: Bool, new: Maybe<&2, M.Identity>, old: Maybe<&2, M.Identity>) -> Maybe<&2, M.Identity>:
  Bool.pick(Maybe<&2, M.Identity>, yes, new, old)

def hit(owner: Bool, rev: Bool, target: Bool, k: M.Identity, rest: Maybe<&2, M.Identity>) -> Maybe<&2, M.Identity>:
  choose(Bool.and(Bool.and(owner, rev), target), Some{k}, rest)

# A matching slot is removed exactly when the queried owner is the one forgotten.
def clear(drop: Bool, same: Bool, own: Bool, -rev: Bool, -target: Bool, -k: M.Identity, -old: Maybe<&2, M.Identity>,
    agree: {own == True{} : Bool} -> {drop == same : Bool}) ->
    {choose(drop, choose(same, None{}, old), hit(own, rev, target, k, choose(same, None{}, old))) ==
      choose(same, None{}, hit(own, rev, target, k, old)) : Maybe<&2, M.Identity>}:
  match drop same own:
    case False{} _ False{}:
      {==}
    case True{} _ False{}:
      {==}
    case False{} _ True{}:
      %agree({==}) : {hit(True{}, rev, target, k, choose(_, None{}, old)) ==
        choose(_, None{}, hit(True{}, rev, target, k, old)) : Maybe<&2, M.Identity>}
      {==}
    case True{} _ True{}:
      %agree({==}) : {choose(_, None{}, old) ==
        choose(_, None{}, hit(True{}, rev, target, k, old)) : Maybe<&2, M.Identity>}
      {==}

def filtered(drop: Bool, -x: Nat, -y: Nat, -z: Maybe<&2, M.Target>, -k: M.Identity,
    -rest: List<&2, M.Slot>, -m: Nat, -r: Nat, -t: Maybe<&2, M.Target>) ->
    {M.recall(List.filter.put(M.Slot, M.Slot{x, y, z, k}, rest, Bool.not(drop)), m, r, t) ==
      choose(drop, M.recall(rest, m, r, t),
        hit(Nat.is_eq(x, m), Nat.is_eq(y, r), M.same_inspection(z, t), k, M.recall(rest, m, r, t))) : Maybe<&2, M.Identity>}:
  match drop:
    case True{}:
      {==}
    case False{}:
      {==}

def no_slot(same: Bool) -> {None{} == choose(same, None{}, None{}) : Maybe<&2, M.Identity>}:
  match same:
    case True{}:
      {==}
    case False{}:
      {==}

def forget(tabs: List<&2, M.Slot>, +a: Nat, +m: Nat, +r: Nat, +t: Maybe<&2, M.Target>) ->
    {M.recall(M.forget(tabs, a), m, r, t) ==
      choose(Nat.is_eq(m, a), None{}, M.recall(tabs, m, r, t)) : Maybe<&2, M.Identity>}:
  match tabs:
    case Nil{}:
      no_slot(Nat.is_eq(m, a))
    case Con{M.Slot{+x, +y, +z, +k}, +rest}:
      -lhs = M.recall(M.forget(tabs, a), m, r, t)
      -old = M.recall(rest, m, r, t)
      -drop = Nat.is_eq(x, a)
      -same = Nat.is_eq(m, a)
      -own = Nat.is_eq(x, m)
      -rev = Nat.is_eq(y, r)
      -target = M.same_inspection(z, t)
      %clear(Nat.is_eq(x, a), Nat.is_eq(m, a), Nat.is_eq(x, m), rev, target, k, old,
        e => Equal.cong(Nat, Bool, n => Nat.is_eq(n, a), x, m, number(x, m, e))) : {lhs == _ : Maybe<&2, M.Identity>}
      %forget(rest, a, m, r, t) : {lhs == choose(drop, _, hit(own, rev, target, k, _)) : Maybe<&2, M.Identity>}
      filtered(Nat.is_eq(x, a), x, y, z, k, M.forget(rest, a), m, r, t)

def reverse(xs: List<&2, Nat>, ys: List<&2, Nat>) -> {S.equal(xs, ys) == S.equal(ys, xs) : Bool}:
  match xs ys:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{_, _}:
      {==}
    case Con{_, _} Nil{}:
      {==}
    case Con{+x, +xt} Con{+y, +yt}:
      %C.symmetric(x, y) : {S.equal(xs, ys) == Bool.and(_, S.equal(yt, xt)) : Bool}
      %reverse(xt, yt) : {S.equal(xs, ys) == Bool.and(Nat.is_eq(x, y), _) : Bool}
      {==}

def durable(choice: Maybe<&2, M.Identity>) -> Maybe<&2, M.Identity>:
  match choice:
    case None{}:
      None{}
    case Some{M.Identity{+p, s, d}}:
      choose(Nat.is_ne(S.kind(p), 0n), Some{M.Identity{p, s, d}}, None{})

def attach(choice: Maybe<&2, M.Identity>, a: Nat, b: Nat, z: Maybe<&2, M.Target>,
    rest: List<&2, M.Slot>) -> List<&2, M.Slot>:
  match choice:
    case None{}:
      rest
    case Some{k}:
      M.Slot{a, b, z, k} <> rest

def save_shape(choice: Maybe<&2, M.Identity>, -a: Nat, -b: Nat, -z: Maybe<&2, M.Target>, -tabs: List<&2, M.Slot>) ->
    {attach(durable(choice), a, b, z, M.forget(tabs, a)) == M.save(choice, a, b, z, tabs) : List<&2, M.Slot>}:
  match choice:
    case None{}:
      {==}
    case Some{M.Identity{M.Rejected{}, _, _}}:
      {==}
    case Some{M.Identity{M.BlockedLink{}, _, _}}:
      {==}
    case Some{M.Identity{M.InvalidStairRun{}, _, _}}:
      {==}
    case Some{M.Identity{M.AbstractStair{}, _, _}}:
      {==}
    case Some{M.Identity{M.ObstructedFloor{}, _, _}}:
      {==}
    case Some{M.Identity{M.StartProblem{}, _, _}}:
      {==}

def from_slot(choice: Maybe<&2, M.Identity>, same: Bool, rev: Bool, target: Bool,
    rest: Maybe<&2, M.Identity>) -> Maybe<&2, M.Identity>:
  match choice:
    case None{}:
      rest
    case Some{k}:
      hit(same, rev, target, k, rest)

def read(choice: Maybe<&2, M.Identity>, -a: Nat, -b: Nat, -z: Maybe<&2, M.Target>, -rest: List<&2, M.Slot>,
    -m: Nat, -r: Nat, -t: Maybe<&2, M.Target>) ->
    {M.recall(attach(choice, a, b, z, rest), m, r, t) ==
      from_slot(choice, Nat.is_eq(a, m), Nat.is_eq(b, r), M.same_inspection(z, t),
        M.recall(rest, m, r, t)) : Maybe<&2, M.Identity>}:
  match choice:
    case None{}:
      {==}
    case Some{_}:
      {==}

def scoped(same: Bool, rev: Bool, target: Bool, choice: Maybe<&2, M.Identity>,
    old: Maybe<&2, M.Identity>) -> Maybe<&2, M.Identity>:
  choose(same, choose(Bool.and(rev, target), choice, None{}), old)

def replace(choice: Maybe<&2, M.Identity>, same: Bool, rev: Bool, target: Bool, -old: Maybe<&2, M.Identity>) ->
    {from_slot(choice, same, rev, target, choose(same, None{}, old)) ==
      scoped(same, rev, target, choice, old) : Maybe<&2, M.Identity>}:
  match choice same rev target:
    case None{} False{} _ _:
      {==}
    case None{} True{} False{} _:
      {==}
    case None{} True{} True{} _:
      no_slot(target)
    case Some{_} False{} _ _:
      {==}
    case Some{_} True{} _ _:
      {==}

# A write masks older slots for this owner only, even when the key isn't durable.
def save(+choice: Maybe<&2, M.Identity>, +a: Nat, +b: Nat, +z: Maybe<&2, M.Target>,
    +tabs: List<&2, M.Slot>, +m: Nat, +r: Nat, +t: Maybe<&2, M.Target>) ->
    {M.recall(M.save(choice, a, b, z, tabs), m, r, t) ==
      scoped(Nat.is_eq(m, a), Nat.is_eq(r, b), S.equal(S.object(t), S.object(z)), durable(choice),
        M.recall(tabs, m, r, t)) : Maybe<&2, M.Identity>}:
  -key = durable(choice)
  -same = Nat.is_eq(m, a)
  -rev = Nat.is_eq(r, b)
  -target = S.equal(S.object(t), S.object(z))
  -lhs = M.recall(attach(key, a, b, z, M.forget(tabs, a)), m, r, t)
  -rest = M.recall(M.forget(tabs, a), m, r, t)
  %save_shape(choice, a, b, z, tabs) :
    {M.recall(_, m, r, t) == scoped(same, rev, target, key, M.recall(tabs, m, r, t)) : Maybe<&2, M.Identity>}
  %replace(durable(choice), Nat.is_eq(m, a), Nat.is_eq(r, b), S.equal(S.object(t), S.object(z)),
    M.recall(tabs, m, r, t)) : {lhs == _ : Maybe<&2, M.Identity>}
  %forget(tabs, a, m, r, t) : {lhs == from_slot(key, same, rev, target, _) : Maybe<&2, M.Identity>}
  %C.symmetric(a, m) : {lhs == from_slot(key, _, rev, target, rest) : Maybe<&2, M.Identity>}
  %C.symmetric(b, r) : {lhs == from_slot(key, Nat.is_eq(a, m), _, target, rest) : Maybe<&2, M.Identity>}
  %reverse(S.object(z), S.object(t)) :
    {lhs == from_slot(key, Nat.is_eq(a, m), Nat.is_eq(b, r), _, rest) : Maybe<&2, M.Identity>}
  %C.inspection(z, t) :
    {lhs == from_slot(key, Nat.is_eq(a, m), Nat.is_eq(b, r), _, rest) : Maybe<&2, M.Identity>}
  read(durable(choice), a, b, z, M.forget(tabs, a), m, r, t)
