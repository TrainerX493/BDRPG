import Base
import ./port.bend as P
import ./reference.bend as R
import ./subject.bend as S
import ./index_link.bend as X
import ./emit_bucket.bend as E
import ./nat_cardinal.bend as G
import ./axis_bridge.bend as A

def wanted(offered: Maybe<&2, P.Site>, target: Maybe<&2, P.Site>) -> Bool:
  match offered:
    case None{}:
      False{}
    case Some{at}:
      X.site_hit(target, at)

def no_target(offered: Maybe<&2, P.Site>) -> {wanted(offered, None{}) == False{} : Bool}:
  match offered:
    case None{}:
      {==}
    case Some{_}:
      {==}

def and_false_right(x: Bool) -> {Bool.and(x, False{}) == False{} : Bool}:
  match x:
    case False{}:
      {==}
    case True{}:
      {==}

def word_dec(+a: U32, b: U32) -> Bool:
  Bool.and(Bool.not(U32.is_zero(a)), U32.is_eq(U32.sub(a, 1), b))

def word_inc(+a: U32, b: U32) -> Bool:
  Bool.and(Bool.not(U32.is_eq(a, U32.not(0))), U32.is_eq(U32.inc(a), b))

def west_words(blocked: Bool, x: U32, z: U32, u: U32, v: U32) ->
    {wanted(S.offer_if(blocked, S.West{}, x, z), Some{P.Site{u, v}}) ==
      Bool.and(Bool.and(Bool.not(blocked), U32.is_eq(U32.sub(x, 1), u)), U32.is_eq(z, v)) : Bool}:
  match blocked:
    case True{}:
      {==}
    case False{}:
      X.site_flip(P.Site{u, v}, P.Site{U32.sub(x, 1), z})

def east_words(blocked: Bool, x: U32, z: U32, u: U32, v: U32) ->
    {wanted(S.offer_if(blocked, S.East{}, x, z), Some{P.Site{u, v}}) ==
      Bool.and(Bool.and(Bool.not(blocked), U32.is_eq(U32.inc(x), u)), U32.is_eq(z, v)) : Bool}:
  match blocked:
    case True{}:
      {==}
    case False{}:
      X.site_flip(P.Site{u, v}, P.Site{U32.inc(x), z})

def north_words(blocked: Bool, x: U32, z: U32, u: U32, v: U32) ->
    {wanted(S.offer_if(blocked, S.North{}, x, z), Some{P.Site{u, v}}) ==
      Bool.and(U32.is_eq(x, u), Bool.and(Bool.not(blocked), U32.is_eq(U32.sub(z, 1), v))) : Bool}:
  match blocked:
    case True{}:
      Equal.sym(Bool, Bool.and(U32.is_eq(x, u), False{}), False{}, and_false_right(U32.is_eq(x, u)))
    case False{}:
      X.site_flip(P.Site{u, v}, P.Site{x, U32.sub(z, 1)})

def south_words(blocked: Bool, x: U32, z: U32, u: U32, v: U32) ->
    {wanted(S.offer_if(blocked, S.South{}, x, z), Some{P.Site{u, v}}) ==
      Bool.and(U32.is_eq(x, u), Bool.and(Bool.not(blocked), U32.is_eq(U32.inc(z), v))) : Bool}:
  match blocked:
    case True{}:
      Equal.sym(Bool, Bool.and(U32.is_eq(x, u), False{}), False{}, and_false_right(U32.is_eq(x, u)))
    case False{}:
      X.site_flip(P.Site{u, v}, P.Site{x, U32.inc(z)})

def decoded_eq(a: U32, b: U32) -> Bool:
  Nat.is_eq(U32.to_nat(a), U32.to_nat(b))

def decoded_dec(a: U32, b: U32) -> Bool:
  Nat.is_eq(U32.to_nat(a), 1n+U32.to_nat(b))

def decoded_inc(a: U32, b: U32) -> Bool:
  Nat.is_eq(1n+U32.to_nat(a), U32.to_nat(b))

def direction(ds: G.Directions, side: S.Side) -> Bool:
  match ds side:
    case G.Directions{w, _, _, _} S.West{}:
      w
    case G.Directions{_, e, _, _} S.East{}:
      e
    case G.Directions{_, _, n, _} S.North{}:
      n
    case G.Directions{_, _, _, s} S.South{}:
      s

def coordinate_directions(a: P.Site, b: P.Site) -> G.Directions:
  P.Site{x, z} = a
  P.Site{u, v} = b
  G.combine(G.facts(U32.to_nat(x), U32.to_nat(u)), G.facts(U32.to_nat(z), U32.to_nat(v)))

def combine_exact(-actual: Bool, -ax: Bool, -az: Bool, -wx: Bool, -wz: Bool,
    word: {actual == Bool.and(wx, wz) : Bool},
    x: {ax == wx : Bool}, z: {az == wz : Bool}) ->
    {actual == Bool.and(ax, az) : Bool}:
  %Equal.sym(Bool, ax, wx, x) : {actual == Bool.and(_, az) : Bool}
  %Equal.sym(Bool, az, wz, z) : {actual == Bool.and(wx, _) : Bool}
  word

def intended_direction(side: S.Side, a: P.Site, b: P.Site) ->
    {wanted(S.offered(side, a), Some{b}) == direction(coordinate_directions(a, b), side) : Bool}:
  match side a b:
    case S.West{} P.Site{+x, +z} P.Site{+u, +v}:
      combine_exact(wanted(S.offered(S.West{}, a), Some{b}), decoded_dec(x, u), decoded_eq(z, v),
        word_dec(x, u), U32.is_eq(z, v), west_words(U32.is_zero(x), x, z, u, v),
        A.axis_dec(x, u), A.axis_eq(z, v))
    case S.East{} P.Site{+x, +z} P.Site{+u, +v}:
      combine_exact(wanted(S.offered(S.East{}, a), Some{b}), decoded_inc(x, u), decoded_eq(z, v),
        word_inc(x, u), U32.is_eq(z, v), east_words(U32.is_eq(x, U32.not(0)), x, z, u, v),
        A.axis_inc(x, u), A.axis_eq(z, v))
    case S.North{} P.Site{+x, +z} P.Site{+u, +v}:
      combine_exact(wanted(S.offered(S.North{}, a), Some{b}), decoded_eq(x, u), decoded_dec(z, v),
        U32.is_eq(x, u), word_dec(z, v), north_words(U32.is_zero(z), x, z, u, v),
        A.axis_eq(x, u), A.axis_dec(z, v))
    case S.South{} P.Site{+x, +z} P.Site{+u, +v}:
      combine_exact(wanted(S.offered(S.South{}, a), Some{b}), decoded_eq(x, u), decoded_inc(z, v),
        U32.is_eq(x, u), word_inc(z, v), south_words(U32.is_eq(z, U32.not(0)), x, z, u, v),
        A.axis_eq(x, u), A.axis_inc(z, v))

def desired_side(side: S.Side, from: P.Site, destination: Maybe<&2, P.Site>) -> Bool:
  match destination:
    case None{}:
      False{}
    case Some{to}:
      direction(coordinate_directions(from, to), side)

def intended_or_absent(side: S.Side, from: P.Site, destination: Maybe<&2, P.Site>) ->
    {wanted(S.offered(side, from), destination) == desired_side(side, from, destination) : Bool}:
  match destination:
    case None{}:
      no_target(S.offered(side, from))
    case Some{to}:
      intended_direction(side, from, to)

def authored_factors(candidate: Maybe<&2, P.Site>, fs: List<&2, P.Floor>,
    origin: P.TileId, key: P.Key) -> Bool:
  P.Neighbor{u, v} = key
  Bool.and(P.same_tile(origin, u), wanted(candidate, R.authored_site(fs, v)))

def authored_parts(candidate: Maybe<&2, P.Site>, fs: List<&2, P.Floor>,
    origin: P.TileId, key: P.Key) ->
    {E.authored_guard(candidate, fs, origin, key) ==
      authored_factors(candidate, fs, origin, key) : Bool}:
  match candidate key:
    case None{} P.Neighbor{source, _}:
      Equal.sym(Bool, Bool.and(P.same_tile(origin, source), False{}), False{},
        and_false_right(P.same_tile(origin, source)))
    case Some{_} P.Neighbor{_, _}:
      {==}

def desired_guard(side: S.Side, from: P.Site, origin: P.TileId,
    key: P.Key, fs: List<&2, P.Floor>) -> Bool:
  P.Neighbor{u, v} = key
  Bool.and(P.same_tile(origin, u), desired_side(side, from, R.authored_site(fs, v)))

def bridge_authored(+side: S.Side, +from: P.Site, +origin: P.TileId, +key: P.Key,
    +fs: List<&2, P.Floor>) ->
    {E.authored_guard(S.offered(side, from), fs, origin, key) ==
      desired_guard(side, from, origin, key, fs) : Bool}:
  match key:
    case P.Neighbor{+u, +v}:
      Equal.trans(Bool, E.authored_guard(S.offered(side, from), fs, origin, key),
        authored_factors(S.offered(side, from), fs, origin, key),
        desired_guard(side, from, origin, key, fs),
        authored_parts(S.offered(side, from), fs, origin, key),
        Equal.cong(Bool, Bool, hit => Bool.and(P.same_tile(origin, u), hit),
          wanted(S.offered(side, from), R.authored_site(fs, v)),
          desired_side(side, from, R.authored_site(fs, v)),
          intended_or_absent(side, from, R.authored_site(fs, v))))

def exact_guard(+fs: List<&2, P.Floor>, +origin: P.TileId, +from: P.Site, +side: S.Side,
    +key: P.Key, valid: {P.unique(fs) == True{} : Bool}) ->
    {E.guard_of(S.coordinate_index(fs), origin, from, side, key) ==
      desired_guard(side, from, origin, key, fs) : Bool}:
  Equal.trans(Bool, E.guard_of(S.coordinate_index(fs), origin, from, side, key),
    E.authored_guard(S.offered(side, from), fs, origin, key),
    desired_guard(side, from, origin, key, fs),
    E.admitted_guard(S.offered(side, from), fs, origin, key, valid),
    bridge_authored(side, from, origin, key, fs))
