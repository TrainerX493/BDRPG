import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I

# The reference computes the last vertex before comparing; the interval
# validator compares inside its traversal. Both find the same terminal.
def last_check(xs: List<&2, T.Point>, a: T.Point, b: T.Point) ->
    {A.point_equal(S.last_vertex(xs, a), b) == I.has_last(xs, a, b) : Bool}:
  match xs:
    case Nil{}:
      {==}
    case Con{head, rest}:
      last_check(rest, head, b)

# The exact centre representations may differ. The only bridge required
# here is substitutability in the actual numeric point comparison.
def endpoint_checks(+p: T.RectPair, xs: List<&2, T.Point>,
    start_same: @x:T.Point ->
      {A.point_equal(x, S.first_centre(p)) == A.point_equal(x, I.start(p)) : Bool},
    end_same: @x:T.Point ->
      {A.point_equal(x, S.last_centre(p)) == A.point_equal(x, I.destination(p)) : Bool}) ->
    {S.endpoints(p, xs) == I.has_terminals(xs, I.start(p), I.destination(p)) : Bool}:
  match xs:
    case Nil{}:
      {==}
    case Con{_, Nil{}}:
      {==}
    case Con{+a, Con{+b, +bs}}:
      %start_same(a) : {S.endpoints(p, a <> b <> bs) ==
        _ && I.has_last(bs, b, I.destination(p)) : Bool}
      %last_check(bs, b, I.destination(p)) : {S.endpoints(p, a <> b <> bs) ==
        A.point_equal(a, S.first_centre(p)) && _ : Bool}
      %end_same(S.last_vertex(bs, b)) : {S.endpoints(p, a <> b <> bs) ==
        A.point_equal(a, S.first_centre(p)) && _ : Bool}
      {==}

def increment(n: Nat) -> {1n+n == Nat.add(n, 1n) : Nat}:
  match n:
    case 0n:
      {==}
    case 1n+m:
      %increment(m) : {1n+1n+m == 1n+_ : Nat}
      {==}

def width_shift(+w: Nat, +c: Nat) ->
    {Nat.is_lt(Nat.add(w, 1n), Nat.add(c, 1n)) == Nat.is_lt(w, c) : Bool}:
  %increment(w) : {Nat.is_lt(_, Nat.add(c, 1n)) == Nat.is_lt(w, c) : Bool}
  %increment(c) : {Nat.is_lt(1n+w, _) == Nat.is_lt(w, c) : Bool}
  {==}

def WidthPredictor(p: T.RectPair) -> Bool:
  T.RectPair{_, _, _, cp, _, wp} = p
  Nat.is_lt(wp, cp)

def width_agreement(p: T.RectPair) -> {S.body_fits(p) == WidthPredictor(p) : Bool}:
  T.RectPair{_, _, _, cp, _, wp} = p
  width_shift(wp, cp)

def route_gate_builders(ok: Bool, -p: T.RectPair, -r: T.Route) ->
    {S.route_gate(ok, p, r) == I.with_route(ok, p, r) : T.Gate}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def same_pair_branch(good: Bool, +p: T.RectPair, +r: T.Route,
    same_route: {S.route_ok(p, r) == I.route_matches(p, r) : Bool}) ->
    {S.eligible_gate(p, r, True{}, good) == I.with_pair(good, p, r) : T.Gate}:
  match good:
    case False{}:
      {==}
    case True{}:
      %same_route : {S.route_gate(S.route_ok(p, r), p, r) == I.with_route(_, p, r) : T.Gate}
      route_gate_builders(S.route_ok(p, r), p, r)

def same_width_branch(fits: Bool, +p: T.RectPair, +r: T.Route,
    same_pair: {S.adjacent_pair(p) == I.plain_pair(p) : Bool},
    same_route: {S.route_ok(p, r) == I.route_matches(p, r) : Bool}) ->
    {S.eligible_gate(p, r, fits, S.adjacent_pair(p)) == I.with_width(fits, p, r) : T.Gate}:
  match fits:
    case False{}:
      {==}
    case True{}:
      %same_pair : {S.eligible_gate(p, r, True{}, S.adjacent_pair(p)) ==
        I.with_pair(_, p, r) : T.Gate}
      same_pair_branch(S.adjacent_pair(p), p, r, same_route)

def checked_width(p: T.RectPair, -r: T.Route) ->
    {I.checked(p, r) == I.with_width(WidthPredictor(p), p, r) : T.Gate}:
  T.RectPair{_, _, _, _, _, _} = p
  {==}

def classify_offer(+p: T.RectPair, +r: T.Route,
    same_pair: {S.adjacent_pair(p) == I.plain_pair(p) : Bool},
    same_route: {S.route_ok(p, r) == I.route_matches(p, r) : Bool}) ->
    {S.classify(T.Offer{p, r}) == I.gate(T.Offer{p, r}) : T.Gate}:
  %Equal.sym(T.Gate, I.checked(p, r), I.with_width(WidthPredictor(p), p, r),
    checked_width(p, r)) : {S.classify(T.Offer{p, r}) == _ : T.Gate}
  %width_agreement(p) : {S.classify(T.Offer{p, r}) == I.with_width(_, p, r) : T.Gate}
  same_width_branch(S.body_fits(p), p, r, same_pair, same_route)

def classification(q: T.Query,
    pairs: @p:T.RectPair -> {S.adjacent_pair(p) == I.plain_pair(p) : Bool},
    routes: @p:T.RectPair -> @r:T.Route ->
      {S.route_ok(p, r) == I.route_matches(p, r) : Bool}) ->
    {S.classify(q) == I.gate(q) : T.Gate}:
  match q:
    case T.WireFailure{}:
      {==}
    case T.Offer{+p, +r}:
      classify_offer(p, r, pairs(p), routes(p, r))
