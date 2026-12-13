import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_arithmetic.bend as A

def id(f: C.Floor) -> {C.Floor.id(f) == S.id(f) : Nat}:
  match f:
    case C.Floor{_, _, _, _}:
      {==}

def eq3(a: Bool, -b: Bool, -c: Bool) -> {Bool.and(a, Bool.and(b, c)) == a && b && c : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def cell(a: C.Floor, b: C.Floor) -> {C.same_cell(a, b) == S.same_site(S.site(a), S.site(b)) : Bool}:
  match a b:
    case C.Floor{i, +x, +z, +l} C.Floor{j, +u, +v, +h}:
      -lhs = C.same_cell(C.Floor{i, x, z, l}, C.Floor{j, u, v, h})
      +xx = S.same(S.signed(x), S.signed(u))
      +zz = S.same(S.signed(z), S.signed(v))
      +ll = S.same(S.signed(l), S.signed(h))
      %eq3(xx, zz, ll) : {lhs == _ : Bool}
      %A.same_signed(x, u) : {lhs == Bool.and(_, Bool.and(zz, ll)) : Bool}
      %A.same_signed(z, v) : {lhs == Bool.and(C.Int.same(x, u), Bool.and(_, ll)) : Bool}
      %A.same_signed(l, h) : {lhs == Bool.and(C.Int.same(x, u), Bool.and(C.Int.same(z, v), _)) : Bool}
      {==}

def int_flip(a: C.Int, b: C.Int) -> {C.Int.same(a, b) == C.Int.same(b, a) : Bool}:
  match a b:
    case C.Pos{m} C.Pos{n}:
      Equal.cong(Nat, Bool, x => Nat.is_eq(x, 0n), C.gap(m, n), C.gap(n, m), A.gap_flip(m, n))
    case C.Neg{m} C.Neg{n}:
      Equal.cong(Nat, Bool, x => Nat.is_eq(x, 0n), C.gap(m, n), C.gap(n, m), A.gap_flip(m, n))
    case C.Pos{m} C.Neg{n}:
      {==}
    case C.Neg{m} C.Pos{n}:
      {==}

def cell_flip(a: C.Floor, b: C.Floor) -> {C.same_cell(a, b) == C.same_cell(b, a) : Bool}:
  match a b:
    case C.Floor{i, x, z, l} C.Floor{j, u, v, h}:
      -lhs = C.same_cell(C.Floor{i, x, z, l}, C.Floor{j, u, v, h})
      %int_flip(x, u) : {lhs == Bool.and(_, Bool.and(C.Int.same(v, z), C.Int.same(h, l))) : Bool}
      %int_flip(z, v) : {lhs == Bool.and(C.Int.same(x, u), Bool.and(_, C.Int.same(h, l))) : Bool}
      %int_flip(l, h) : {lhs == Bool.and(C.Int.same(x, u), Bool.and(C.Int.same(z, v), _)) : Bool}
      {==}

def site_flip(+a: C.Floor, +b: C.Floor) ->
    {S.same_site(S.site(a), S.site(b)) == S.same_site(S.site(b), S.site(a)) : Bool}:
  -lhs = S.same_site(S.site(a), S.site(b))
  %cell(b, a) : {lhs == _ : Bool}
  %cell_flip(a, b) : {lhs == _ : Bool}
  Equal.sym(Bool, C.same_cell(a, b), lhs, cell(a, b))

def hit(+a: C.Floor, +b: C.Floor) -> Bool:
  Nat.is_eq(S.id(a), S.id(b)) || S.same_site(S.site(a), S.site(b))

def apart(+a: C.Floor, +b: C.Floor) -> Bool:
  Bool.and(Bool.not(Nat.is_eq(C.Floor.id(a), C.Floor.id(b))), Bool.not(C.same_cell(a, b)))

def hit_flip(+a: C.Floor, +b: C.Floor) -> {hit(a, b) == hit(b, a) : Bool}:
  %site_flip(a, b) : {hit(a, b) == Bool.or(Nat.is_eq(S.id(b), S.id(a)), _) : Bool}
  %A.symmetric(S.id(a), S.id(b)) : {hit(a, b) == Bool.or(_, S.same_site(S.site(a), S.site(b))) : Bool}
  {==}

def neither(a: Bool, -b: Bool) -> {Bool.and(Bool.not(a), Bool.not(b)) == Bool.not(Bool.or(a, b)) : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def test(+a: C.Floor, +b: C.Floor) -> {apart(a, b) == Bool.not(hit(a, b)) : Bool}:
  %cell(a, b) : {apart(a, b) == Bool.not(Bool.or(Nat.is_eq(S.id(a), S.id(b)), _)) : Bool}
  %id(a) : {apart(a, b) == Bool.not(Bool.or(Nat.is_eq(_, S.id(b)), C.same_cell(a, b))) : Bool}
  %id(b) : {apart(a, b) == Bool.not(Bool.or(Nat.is_eq(C.Floor.id(a), _), C.same_cell(a, b))) : Bool}
  neither(Nat.is_eq(C.Floor.id(a), C.Floor.id(b)), C.same_cell(a, b))

def count_zero(hit: Bool, -n: Nat) ->
    {Bool.and(Bool.not(hit), Nat.is_eq(n, 0n)) == Nat.is_eq(Nat.add(Bool.pick(Nat, hit, 1n, 0n), n), 0n) : Bool}:
  match hit:
    case False{}:
      {==}
    case True{}:
      {==}

def clear(+a: C.Floor, fs: List<&2, C.Floor>) ->
    {C.clear_of(a, fs) == Nat.is_eq(S.occurrences(a, fs), 0n) : Bool}:
  match fs:
    case Nil{}:
      {==}
    case Con{+b, +t}:
      -lhs = C.clear_of(a, b <> t)
      %count_zero(hit(a, b), S.occurrences(a, t)) : {lhs == _ : Bool}
      %test(a, b) : {lhs == Bool.and(_, Nat.is_eq(S.occurrences(a, t), 0n)) : Bool}
      %clear(a, t) : {lhs == Bool.and(apart(a, b), _) : Bool}
      {==}

def own(+a: C.Floor, +fs: List<&2, C.Floor>) ->
    {C.clear_of(a, fs) == Nat.is_eq(S.occurrences(a, a <> fs), 1n) : Bool}:
  %Equal.sym(Bool, Nat.is_eq(S.id(a), S.id(a)), True{}, A.reflexive(S.id(a))) :
    {C.clear_of(a, fs) == Nat.is_eq(Nat.add(Bool.pick(Nat, Bool.or(_, S.same_site(S.site(a), S.site(a))),
      1n, 0n), S.occurrences(a, fs)), 1n) : Bool}
  clear(a, fs)

def other(k: Bool, -n: Nat) ->
    {Bool.and(Bool.not(k), Nat.is_eq(n, 1n)) ==
      Bool.and(Bool.not(k), Nat.is_eq(Nat.add(Bool.pick(Nat, k, 1n, 0n), n), 1n)) : Bool}:
  match k:
    case False{}:
      {==}
    case True{}:
      {==}

def isolate(+a: C.Floor, +b: C.Floor, +fs: List<&2, C.Floor>) ->
    {Bool.and(apart(a, b), Nat.is_eq(S.occurrences(b, fs), 1n)) ==
      Bool.and(apart(a, b), Nat.is_eq(S.occurrences(b, a <> fs), 1n)) : Bool}:
  -n = S.occurrences(b, fs)
  %Equal.sym(Bool, apart(a, b), Bool.not(hit(a, b)), test(a, b)) :
    {Bool.and(_, Nat.is_eq(n, 1n)) == Bool.and(_, Nat.is_eq(S.occurrences(b, a <> fs), 1n)) : Bool}
  %hit_flip(a, b) : {Bool.and(Bool.not(hit(a, b)), Nat.is_eq(n, 1n)) ==
    Bool.and(Bool.not(hit(a, b)), Nat.is_eq(Nat.add(Bool.pick(Nat, _, 1n, 0n), n), 1n)) : Bool}
  other(hit(a, b), n)

def shuffle(a: Bool, b: Bool, c: Bool, -d: Bool) ->
    {Bool.and(Bool.and(a, b), Bool.and(c, d)) == Bool.and(Bool.and(a, c), Bool.and(b, d)) : Bool}:
  match a b c:
    case False{} _ _:
      {==}
    case True{} False{} False{}:
      {==}
    case True{} False{} True{}:
      {==}
    case True{} True{} _:
      {==}

# Counting in a larger list cannot affect a remaining floor if the new head is clear of it.
def extend(+a: C.Floor, +fs: List<&2, C.Floor>, rest: List<&2, C.Floor>) ->
    {Bool.and(C.clear_of(a, rest), S.unique(fs, rest)) ==
      Bool.and(C.clear_of(a, rest), S.unique(a <> fs, rest)) : Bool}:
  match rest:
    case Nil{}:
      {==}
    case Con{+b, +t}:
      +k = apart(a, b)
      +z = C.clear_of(a, t)
      +h = Nat.is_eq(S.occurrences(b, fs), 1n)
      +j = Nat.is_eq(S.occurrences(b, a <> fs), 1n)
      -lhs = Bool.and(C.clear_of(a, b <> t), S.unique(fs, b <> t))
      %shuffle(k, j, z, S.unique(a <> fs, t)) : {lhs == _ : Bool}
      %extend(a, fs, t) : {lhs == Bool.and(Bool.and(k, j), _) : Bool}
      %isolate(a, b, fs) : {lhs == Bool.and(_, Bool.and(z, S.unique(fs, t))) : Bool}
      shuffle(k, z, h, S.unique(fs, t))

def unique(fs: List<&2, C.Floor>) -> {C.floors_ok(fs) == S.unique(fs, fs) : Bool}:
  match fs:
    case Nil{}:
      {==}
    case Con{+a, +t}:
      -lhs = C.floors_ok(a <> t)
      %own(a, t) : {lhs == Bool.and(_, S.unique(a <> t, t)) : Bool}
      %extend(a, t, t) : {lhs == _ : Bool}
      %unique(t) : {lhs == Bool.and(C.clear_of(a, t), _) : Bool}
      {==}
