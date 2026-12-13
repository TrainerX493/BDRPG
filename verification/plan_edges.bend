import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_arithmetic.bend as A
import ./plan_coordinates.bend as D
import ./plan_floors.bend as F

type Point is Data:
  Point{x: C.Int, z: C.Int, level: C.Int}

def level(p: Point) -> C.Int:
  Point{_, _, l} = p
  l

def point(site: S.Site) -> Point:
  S.Site{x, z, l} = site
  Point{D.raised(x), D.raised(z), A.norm(l)}

def encoded(e: C.Edge) -> Point:
  C.Edge{x, z, l, +v} = e
  Point{D.code(x, Bool.not(v)), D.code(z, v), l}

def same(a: Point, b: Point) -> Bool:
  Point{x, z, l} = a
  Point{u, v, h} = b
  Bool.and(C.Int.same(x, u), Bool.and(C.Int.same(z, v), C.Int.same(l, h)))

def offset(a: S.Z, b: S.Z) -> {C.Int.same(D.raised(a), D.raised(b)) == S.same(a, b) : Bool}:
  match a b:
    case S.Z{p, n} S.Z{q, m}:
      A.same(S.Z{1n+p, n}, S.Z{1n+q, m})

def compare(a: S.Site, b: S.Site) -> {same(point(a), point(b)) == S.same_site(a, b) : Bool}:
  match a b:
    case S.Site{+x, +z, +l} S.Site{+u, +v, +h}:
      -lhs = same(point(S.Site{x, z, l}), point(S.Site{u, v, h}))
      %F.eq3(S.same(x, u), S.same(z, v), S.same(l, h)) : {lhs == _ : Bool}
      %offset(x, u) : {lhs == Bool.and(_, Bool.and(S.same(z, v), S.same(l, h))) : Bool}
      %offset(z, v) : {lhs == Bool.and(C.Int.same(D.raised(x), D.raised(u)), Bool.and(_, S.same(l, h))) : Bool}
      %A.same(l, h) : {lhs == Bool.and(C.Int.same(D.raised(x), D.raised(u)),
        Bool.and(C.Int.same(D.raised(z), D.raised(v)), _)) : Bool}
      {==}

def combine(a: Bool, b: Bool, c: Bool, d: Bool) ->
    {Bool.and(Bool.and(a, b), Bool.and(c, d)) == Bool.and(Bool.and(a, d), Bool.and(Bool.and(b, d), c)) : Bool}:
  match a b c d:
    case False{} _ _ _:
      {==}
    case True{} False{} _ False{}:
      {==}
    case True{} False{} _ True{}:
      {==}
    case True{} True{} False{} False{}:
      {==}
    case True{} True{} False{} True{}:
      {==}
    case True{} True{} True{} False{}:
      {==}
    case True{} True{} True{} True{}:
      {==}

def edge_same(a: C.Edge, b: C.Edge) -> {C.edge_same(a, b) == same(encoded(a), encoded(b)) : Bool}:
  match a b:
    case C.Edge{+x, +z, +l, +p} C.Edge{+u, +v, +h, +q}:
      -lhs = C.edge_same(C.Edge{x, z, l, p}, C.Edge{u, v, h, q})
      +ax = C.Int.same(x, u)
      +az = C.Int.same(z, v)
      +al = C.Int.same(l, h)
      +side = C.Bool.same(p, q)
      %Equal.sym(Bool, C.Int.same(D.code(x, Bool.not(p)), D.code(u, Bool.not(q))),
        Bool.and(ax, C.Bool.same(Bool.not(p), Bool.not(q))), D.code_eq(x, u, Bool.not(p), Bool.not(q))) :
        {lhs == Bool.and(_, Bool.and(C.Int.same(D.code(z, p), D.code(v, q)), al)) : Bool}
      %Equal.sym(Bool, C.Bool.same(Bool.not(p), Bool.not(q)), side, D.flipped(p, q)) :
        {lhs == Bool.and(Bool.and(ax, _), Bool.and(C.Int.same(D.code(z, p), D.code(v, q)), al)) : Bool}
      %Equal.sym(Bool, C.Int.same(D.code(z, p), D.code(v, q)), Bool.and(az, side), D.code_eq(z, v, p, q)) :
        {lhs == Bool.and(Bool.and(ax, side), Bool.and(_, al)) : Bool}
      combine(ax, az, al, side)

def low(+x: C.Int) ->
    {D.raised(S.plus(D.square(x), S.Z{0n, 1n})) == D.code(x, False{}) : C.Int}:
  %D.lower_edge(x) : {D.raised(S.plus(D.square(x), S.Z{0n, 1n})) == _ : C.Int}
  %D.minus_one(D.square(x)) : {D.raised(S.plus(D.square(x), S.Z{0n, 1n})) == D.raised(_) : C.Int}
  {==}

def high(+x: C.Int) ->
    {D.raised(S.plus(D.square(x), S.Z{1n, 0n})) == D.code(C.Int.succ(x), False{}) : C.Int}:
  %D.upper_edge(x) : {D.raised(S.plus(D.square(x), S.Z{1n, 0n})) == _ : C.Int}
  %D.plus_one(D.square(x)) : {D.raised(S.plus(D.square(x), S.Z{1n, 0n})) == D.raised(_) : C.Int}
  {==}

def at(-i: Nat, +x: C.Int, +z: C.Int, +l: C.Int, s: C.Side) ->
    {point(S.midpoint.offset(D.square(x), D.square(z), S.signed(l), s))
      == encoded(C.edge(C.Floor{i, x, z, l}, s)) : Point}:
  match s:
    case C.North{}:
      -lhs = point(S.midpoint.offset(D.square(x), D.square(z), S.signed(l), C.North{}))
      %D.center(x) : {lhs == Point{_, D.code(z, False{}), l} : Point}
      %low(z) : {lhs == Point{D.raised(D.square(x)), _, l} : Point}
      %A.normal(l) : {lhs == Point{D.raised(D.square(x)), D.raised(S.plus(D.square(z), S.Z{0n, 1n})), _} : Point}
      {==}
    case C.East{}:
      -lhs = point(S.midpoint.offset(D.square(x), D.square(z), S.signed(l), C.East{}))
      %D.center(z) : {lhs == Point{D.code(C.Int.succ(x), False{}), _, l} : Point}
      %high(x) : {lhs == Point{_, D.raised(D.square(z)), l} : Point}
      %A.normal(l) : {lhs == Point{D.raised(S.plus(D.square(x), S.Z{1n, 0n})), D.raised(D.square(z)), _} : Point}
      {==}
    case C.South{}:
      -lhs = point(S.midpoint.offset(D.square(x), D.square(z), S.signed(l), C.South{}))
      %D.center(x) : {lhs == Point{_, D.code(C.Int.succ(z), False{}), l} : Point}
      %high(z) : {lhs == Point{D.raised(D.square(x)), _, l} : Point}
      %A.normal(l) : {lhs == Point{D.raised(D.square(x)), D.raised(S.plus(D.square(z), S.Z{1n, 0n})), _} : Point}
      {==}
    case C.West{}:
      -lhs = point(S.midpoint.offset(D.square(x), D.square(z), S.signed(l), C.West{}))
      %D.center(z) : {lhs == Point{D.code(x, False{}), _, l} : Point}
      %low(x) : {lhs == Point{_, D.raised(D.square(z)), l} : Point}
      %A.normal(l) : {lhs == Point{D.raised(S.plus(D.square(x), S.Z{0n, 1n})), D.raised(D.square(z)), _} : Point}
      {==}

def midpoint(f: C.Floor, +s: C.Side) ->
    {point(S.midpoint(S.site(f), s)) == encoded(C.edge(f, s)) : Point}:
  match f:
    case C.Floor{i, +x, +z, +l}:
      -lhs = point(S.midpoint(S.site(C.Floor{i, x, z, l}), s))
      %at(i, x, z, l, s) : {lhs == _ : Point}
      %D.doubled(x) : {lhs == point(S.midpoint.offset(_, D.square(z), S.signed(l), s)) : Point}
      %D.doubled(z) : {lhs == point(S.midpoint.offset(S.plus(S.signed(x), S.signed(x)), _, S.signed(l), s)) : Point}
      {==}
