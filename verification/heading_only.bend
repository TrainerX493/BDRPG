import Base
import ./connections.bend as C
import ./heading_spec.bend as S
import ./heading_turns.bend as T
import ./heading_sets.bend as P

# A successful choice is present, and every member equals that choice.
def Facts(+xs: List<&2, Nat>, answer: Maybe<&2, Nat>) -> Type:
  match answer:
    case None{}:
      Unit
    case Some{+y}:
      {C.member(xs, y) == True{} : Bool} & {C.all_same(xs, y) == True{} : Bool}

def present(+h: Nat, -t: List<&2, Nat>) -> {C.member(h <> t, h) == True{} : Bool}:
  %Equal.sym(Bool, Nat.is_eq(h, h), True{}, P.eq_refl(h)) : {Bool.or(_, C.member(t, h)) == True{} : Bool}
  {==}

def all_head(+h: Nat, -t: List<&2, Nat>, ok: {C.all_same(t, h) == True{} : Bool}) ->
    {C.all_same(h <> t, h) == True{} : Bool}:
  %Equal.sym(Bool, Nat.is_eq(h, h), True{}, P.eq_refl(h)) : {Bool.and(_, C.all_same(t, h)) == True{} : Bool}
  ok

def pick(ok: Bool, +h: Nat, -t: List<&2, Nat>, same: {C.all_same(t, h) == ok : Bool}) ->
    Facts(h <> t, C.only.pick(h, ok)):
  match ok:
    case False{}:
      Unit{}
    case True{}:
      (present(h, t), all_head(h, t, same))

def sound(xs: List<&2, Nat>) -> Facts(xs, C.only(xs)):
  match xs:
    case Nil{}:
      Unit{}
    case Con{+h, +t}:
      pick(C.all_same(t, h), h, t, {==})

def some(+xs: List<&2, Nat>, -y: Nat, choice: {C.only(xs) == Some{y} : Maybe<&2, Nat>}) ->
    {C.member(xs, y) == True{} : Bool} & {C.all_same(xs, y) == True{} : Bool}:
  %choice : Facts(xs, _)
  sound(xs)

def report_head(-h: Nat, -t: List<&2, Nat>, ok: {C.all_same(t, h) == True{} : Bool}) ->
    {C.only(h <> t) == Some{h} : Maybe<&2, Nat>}:
  %Equal.sym(Bool, C.all_same(t, h), True{}, ok) : {C.only.pick(h, _) == Some{h} : Maybe<&2, Nat>}
  {==}

def report_cons(-h: Nat, -t: List<&2, Nat>, -y: Nat, same: {h == y : Nat}) ->
    {C.all_same(t, y) == True{} : Bool} -> {C.only(h <> t) == Some{y} : Maybe<&2, Nat>}:
  %same : {C.all_same(t, _) == True{} : Bool} -> {C.only(h <> t) == Some{_} : Maybe<&2, Nat>}
  ok => report_head(h, t, ok)

def report(xs: List<&2, Nat>, +y: Nat, hit: {C.member(xs, y) == True{} : Bool},
    ok: {C.all_same(xs, y) == True{} : Bool}) -> {C.only(xs) == Some{y} : Maybe<&2, Nat>}:
  match xs:
    case Nil{}:
      Empty.absurd({C.only(Nil{}) == Some{y} : Maybe<&2, Nat>}, T.absurd(hit))
    case Con{+h, +t}:
      P.unpack(Nat.is_eq(h, y), C.all_same(t, y), {C.only(h <> t) == Some{y} : Maybe<&2, Nat>},
        P.both(Nat.is_eq(h, y), C.all_same(t, y), ok), same => rest =>
        report_cons(h, t, y, P.eq_nat(h, y, same), rest))

def uniform_head(h: Nat, k: Nat, -y: Nat, same: {Nat.is_eq(h, y) == True{} : Bool},
    hit: {Nat.is_eq(h, k) == True{} : Bool}) -> {Nat.is_eq(k, y) == True{} : Bool}:
  %P.eq_nat(h, k, hit) : {Nat.is_eq(_, y) == True{} : Bool}
  same

def uniform(xs: List<&2, Nat>, +y: Nat, +k: Nat, same: {C.all_same(xs, y) == True{} : Bool},
    hit: {C.member(xs, k) == True{} : Bool}) -> {Nat.is_eq(k, y) == True{} : Bool}:
  match xs:
    case Nil{}:
      Empty.absurd({Nat.is_eq(k, y) == True{} : Bool}, T.absurd(hit))
    case Con{+h, +t}:
      P.unpack(Nat.is_eq(h, y), C.all_same(t, y), {Nat.is_eq(k, y) == True{} : Bool},
        P.both(Nat.is_eq(h, y), C.all_same(t, y), same), hy => ty =>
        P.either(Nat.is_eq(h, k), C.member(t, k), {Nat.is_eq(k, y) == True{} : Bool}, hit,
          e => uniform_head(h, k, y, hy, e), e => uniform(t, y, k, ty, e)))

def Fixed(-xs: List<&2, Nat>, -y: Nat) -> Type:
  @k: Nat -> {C.member(xs, k) == True{} : Bool} -> {Nat.is_eq(k, y) == True{} : Bool}

def tail_hit(hit: Bool, -rest: Bool, e: {rest == True{} : Bool}) ->
    {Bool.or(hit, rest) == True{} : Bool}:
  match hit:
    case False{}:
      e
    case True{}:
      {==}

def restrict(h: Nat, -t: List<&2, Nat>, -y: Nat, +k: Nat, fixed: Fixed(h <> t, y),
    hit: {C.member(t, k) == True{} : Bool}) -> {Nat.is_eq(k, y) == True{} : Bool}:
  fixed(k, tail_hit(Nat.is_eq(h, k), C.member(t, k), hit))

# Use the affine membership argument only at the first dissenting element.
def force_step(equal: Bool, +h: Nat, -t: List<&2, Nat>, -y: Nat,
    eq: {Nat.is_eq(h, y) == equal : Bool}, fixed: Fixed(h <> t, y),
    next: Fixed(t, y) -> {C.all_same(t, y) == True{} : Bool}) ->
    {Bool.and(equal, C.all_same(t, y)) == True{} : Bool}:
  match equal:
    case False{}:
      Equal.trans(Bool, False{}, Nat.is_eq(h, y), True{},
        Equal.sym(Bool, Nat.is_eq(h, y), False{}, eq), fixed(h, present(h, t)))
    case True{}:
      next(k => e => restrict(h, t, y, k, fixed, e))

def force(xs: List<&2, Nat>, +y: Nat, fixed: Fixed(xs, y)) -> {C.all_same(xs, y) == True{} : Bool}:
  match xs:
    case Nil{}:
      {==}
    case Con{+h, +t}:
      force_step(Nat.is_eq(h, y), h, t, y, {==}, fixed, f => force(t, y, f))

def Same(-xs: List<&2, Nat>, -ys: List<&2, Nat>) -> Type:
  @k: Nat -> {C.member(xs, k) == C.member(ys, k) : Bool}

def pull(+xs: List<&2, Nat>, -ys: List<&2, Nat>, y: Nat, +k: Nat, xy: Same(xs, ys),
    same: {C.all_same(xs, y) == True{} : Bool}, hit: {C.member(ys, k) == True{} : Bool}) ->
    {Nat.is_eq(k, y) == True{} : Bool}:
  uniform(xs, y, k, same, Equal.trans(Bool, C.member(xs, k), C.member(ys, k), True{}, xy(k), hit))

def transfer(+xs: List<&2, Nat>, +ys: List<&2, Nat>, +y: Nat,
    choice: {C.only(xs) == Some{y} : Maybe<&2, Nat>}, xy: Same(xs, ys), yx: Same(ys, xs)) ->
    {C.only(ys) == Some{y} : Maybe<&2, Nat>}:
  P.unpack(C.member(xs, y), C.all_same(xs, y), {C.only(ys) == Some{y} : Maybe<&2, Nat>},
    some(xs, y, choice), hit => all =>
    there = Equal.trans(Bool, C.member(ys, y), C.member(xs, y), True{}, yx(y), hit)
    report(ys, y, there, force(ys, y, k => e => pull(xs, ys, y, k, xy, all, e))))

def ext(a: Maybe<&2, Nat>, b: Maybe<&2, Nat>, +xs: List<&2, Nat>, +ys: List<&2, Nat>,
    ax: {C.only(xs) == a : Maybe<&2, Nat>}, by: {C.only(ys) == b : Maybe<&2, Nat>},
    xy: Same(xs, ys), yx: Same(ys, xs)) -> {a == b : Maybe<&2, Nat>}:
  match a b:
    case None{} None{}:
      {==}
    case None{} Some{y}:
      Equal.trans(Maybe<&2, Nat>, None{}, C.only(xs), Some{y},
        Equal.sym(Maybe<&2, Nat>, C.only(xs), None{}, ax), transfer(ys, xs, y, by, yx, xy))
    case Some{x} _:
      Equal.trans(Maybe<&2, Nat>, Some{x}, C.only(ys), b,
        Equal.sym(Maybe<&2, Nat>, C.only(ys), Some{x}, transfer(xs, ys, x, ax, xy, yx)), by)

def distinct(xs: List<&2, Nat>) -> Bool:
  match xs:
    case Nil{}:
      True{}
    case Con{h, +t}:
      Bool.and(Bool.not(C.member(t, h)), distinct(t))

def absent(b: Bool, +p: Bool, miss: {Bool.not(b) == True{} : Bool}) ->
    {Bool.not(Bool.and(p, b)) == True{} : Bool}:
  match b:
    case False{}:
      %Equal.sym(Bool, Bool.and(p, False{}), False{}, P.and_false(p)) : {Bool.not(_) == True{} : Bool}
      {==}
    case True{}:
      Empty.absurd({Bool.not(Bool.and(p, True{})) == True{} : Bool}, T.absurd(miss))

def fresh(+t: List<&2, Nat>, +xs: List<&2, Nat>, +r: Nat, +m: Nat, +h: Nat,
    miss: {Bool.not(C.member(t, h)) == True{} : Bool}) ->
    {Bool.not(C.member(S.candidates(t, xs, r, m), h)) == True{} : Bool}:
  %Equal.sym(Bool, C.member(S.candidates(t, xs, r, m), h),
    Bool.and(P.option(h, xs, r, m), C.member(t, h)), P.candidates(t, xs, r, m, h)) :
    {Bool.not(_) == True{} : Bool}
  absent(C.member(t, h), P.option(h, xs, r, m), miss)

def insert(k: Bool, -h: Nat, -t: List<&2, Nat>, miss: {Bool.not(C.member(t, h)) == True{} : Bool},
    ok: {distinct(t) == True{} : Bool}) -> {distinct(List.filter.put(Nat, h, t, k)) == True{} : Bool}:
  match k:
    case False{}:
      ok
    case True{}:
      %Equal.sym(Bool, Bool.not(C.member(t, h)), True{}, miss) : {Bool.and(_, distinct(t)) == True{} : Bool}
      ok

def filter_distinct(compass: List<&2, Nat>, +xs: List<&2, Nat>, +r: Nat, +m: Nat,
    ok: {distinct(compass) == True{} : Bool}) -> {distinct(S.candidates(compass, xs, r, m)) == True{} : Bool}:
  match compass:
    case Nil{}:
      {==}
    case Con{+h, +t}:
      P.unpack(Bool.not(C.member(t, h)), distinct(t), {distinct(S.candidates(h <> t, xs, r, m)) == True{} : Bool},
        P.both(Bool.not(C.member(t, h)), distinct(t), ok), new => rest =>
        insert(P.option(h, xs, r, m), h, S.candidates(t, xs, r, m),
          fresh(t, xs, r, m, h, new), filter_distinct(t, xs, r, m, rest)))

def miss_head(a: Bool, -b: Bool, miss: {Bool.not(Bool.or(a, b)) == True{} : Bool}) ->
    {a == False{} : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, T.absurd(miss))

def singleton(-r: Nat, ys: List<&2, Nat>, ok: {distinct(ys) == True{} : Bool}) ->
    {C.only(ys) == S.continuation(r, False{}, ys) : Maybe<&2, Nat>}:
  match ys:
    case Nil{}:
      {==}
    case Con{h, Nil{}}:
      {==}
    case Con{+h, Con{+j, +t}}:
      P.unpack(Bool.not(C.member(j <> t, h)), distinct(j <> t), {C.only(h <> j <> t) == None{} : Maybe<&2, Nat>},
        P.both(Bool.not(C.member(j <> t, h)), distinct(j <> t), ok), miss => rest =>
        %Equal.sym(Bool, Nat.is_eq(j, h), False{}, miss_head(Nat.is_eq(j, h), C.member(t, h), miss)) :
          {C.only.pick(h, Bool.and(_, C.all_same(t, h))) == None{} : Maybe<&2, Nat>}
        {==})
