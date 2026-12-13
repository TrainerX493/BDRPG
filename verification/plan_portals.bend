import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_arithmetic.bend as A
import ./plan_floors.bend as F

def site(f: Maybe<&2, C.Floor>) -> Maybe<&2, S.Site>:
  Maybe.map(&2, C.Floor, S.Site, S.site, f)

def test(+f: C.Floor, +n: Nat) -> {Nat.is_eq(C.Floor.id(f), n) == Nat.is_eq(n, S.id(f)) : Bool}:
  %F.id(f) : {Nat.is_eq(C.Floor.id(f), n) == Nat.is_eq(n, _) : Bool}
  A.symmetric(C.Floor.id(f), n)

def pick(k: Bool, -f: C.Floor, -tail: Maybe<&2, C.Floor>) ->
    {site(C.floor_at.pick(f, k, tail)) == Bool.pick(Maybe<&2, S.Site>, k, Some{S.site(f)}, site(tail)) :
      Maybe<&2, S.Site>}:
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

def locate(fs: List<&2, C.Floor>, +n: Nat) -> {site(C.floor_at(fs, n)) == S.locate(fs, n) : Maybe<&2, S.Site>}:
  match fs:
    case Nil{}:
      {==}
    case Con{+f, +t}:
      -lhs = site(C.floor_at(f <> t, n))
      %test(f, n) : {lhs == Bool.pick(Maybe<&2, S.Site>, _, Some{S.site(f)}, S.locate(t, n)) : Maybe<&2, S.Site>}
      %locate(t, n) : {lhs == Bool.pick(Maybe<&2, S.Site>, Nat.is_eq(C.Floor.id(f), n),
        Some{S.site(f)}, _) : Maybe<&2, S.Site>}
      pick(Nat.is_eq(C.Floor.id(f), n), f, C.floor_at(t, n))

def found(x: Maybe<&2, S.Site>) -> Bool:
  Maybe.is_some(&2, S.Site, x)

def found_step(k: Bool, -a: S.Site, -tail: Maybe<&2, S.Site>) ->
    {Bool.or(k, found(tail)) == found(Bool.pick(Maybe<&2, S.Site>, k, Some{a}, tail)) : Bool}:
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

def has(fs: List<&2, C.Floor>, +n: Nat) -> {C.has_id(fs, n) == found(S.locate(fs, n)) : Bool}:
  match fs:
    case Nil{}:
      {==}
    case Con{+f, +t}:
      -lhs = C.has_id(f <> t, n)
      %found_step(Nat.is_eq(n, S.id(f)), S.site(f), S.locate(t, n)) : {lhs == _ : Bool}
      %test(f, n) : {lhs == Bool.or(_, found(S.locate(t, n))) : Bool}
      %has(t, n) : {lhs == Bool.or(Nat.is_eq(C.Floor.id(f), n), _) : Bool}
      {==}

def output(ok: Bool, tail: List<&2, C.Connection>) -> Maybe<&2, List<&2, C.Connection>>:
  Bool.pick(Maybe<&2, List<&2, C.Connection>>, ok, Some{tail}, None{})

def step(u: Maybe<&2, S.Site>, v: Maybe<&2, S.Site>, tail: Maybe<&2, List<&2, C.Connection>>, a: Nat, b: Nat) ->
    Maybe<&2, List<&2, C.Connection>>:
  do Maybe<&2, List<&2, C.Connection>>:
    x : S.Site <- u
    y : S.Site <- v
    rest : List<&2, C.Connection> <- tail
    return C.Connection{a, b, C.ViaPortal{}} <> rest

def check(u: Maybe<&2, S.Site>, v: Maybe<&2, S.Site>, ok: Bool,
    -tail: List<&2, C.Connection>, -a: Nat, -b: Nat) ->
    {output(Bool.and(Bool.and(found(u), found(v)), ok), C.Connection{a, b, C.ViaPortal{}} <> tail) ==
      step(u, v, output(ok, tail), a, b) : Maybe<&2, List<&2, C.Connection>>}:
  match u v ok:
    case None{} _ _:
      {==}
    case Some{_} None{} _:
      {==}
    case Some{_} Some{_} False{}:
      {==}
    case Some{_} Some{_} True{}:
      {==}

def portals(+fs: List<&2, C.Floor>, js: List<&2, C.Jump>) ->
    {output(C.jumps_ok(fs, js), C.jumps(js)) == S.portals(fs, js) : Maybe<&2, List<&2, C.Connection>>}:
  match js:
    case Nil{}:
      {==}
    case Con{C.Jump{+a, +b}, +t}:
      +u = S.locate(fs, a)
      +v = S.locate(fs, b)
      +ok = C.jumps_ok(fs, t)
      -links = C.jumps(C.Jump{a, b} <> t)
      -lhs = output(C.jumps_ok(fs, C.Jump{a, b} <> t), links)
      %portals(fs, t) : {lhs == step(u, v, _, a, b) : Maybe<&2, List<&2, C.Connection>>}
      %check(u, v, ok, C.jumps(t), a, b) : {lhs == _ : Maybe<&2, List<&2, C.Connection>>}
      %has(fs, a) : {lhs == output(Bool.and(Bool.and(_, found(v)), ok), links) : Maybe<&2, List<&2, C.Connection>>}
      %has(fs, b) : {lhs == output(Bool.and(Bool.and(C.has_id(fs, a), _), ok), links) : Maybe<&2, List<&2, C.Connection>>}
      {==}
