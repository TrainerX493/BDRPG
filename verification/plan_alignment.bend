import Base
import ./connections.bend as C
import ./plan_arithmetic.bend as A
import ./plan_coordinates.bend as D
import ./plan_edges.bend as E

type Faces is Data:
  Faces{first: E.Point, second: E.Point}

def join(+x: C.Int, +z: C.Int, l: C.Int, h: C.Int) -> Faces:
  Faces{E.Point{x, z, l}, E.Point{x, z, h}}

def span(a: C.Floor, b: C.Floor) -> Faces:
  C.Floor{_, x, z, l} = a
  C.Floor{_, u, v, h} = b
  join(D.mix(x, u), D.mix(z, v), l, h)

def target(side: Maybe<&2, C.Side>, a: C.Floor, b: C.Floor) -> Faces:
  match side:
    case None{}:
      span(a, b)
    case Some{+s}:
      Faces{E.encoded(C.edge(a, s)), E.encoded(C.edge(b, C.opposite(s)))}

def Aligned(-a: C.Floor, -b: C.Floor, -s: C.Side) -> Type:
  {span(a, b) == target(Some{s}, a, b) : Faces}

def join_eq(-x: C.Int, -z: C.Int, -u: C.Int, -v: C.Int, -l: C.Int, -h: C.Int,
    ex: {x == u : C.Int}, ez: {z == v : C.Int}) -> {join(x, z, l, h) == join(u, v, l, h) : Faces}:
  %ex : {join(x, z, l, h) == join(_, v, l, h) : Faces}
  %ez : {join(x, z, l, h) == join(x, _, l, h) : Faces}
  {==}

def south(-i: Nat, -j: Nat, x: C.Int, z: C.Int, -u: C.Int, -v: C.Int, -l: C.Int, -h: C.Int,
    ex: {x == u : C.Int}, ez: {C.Int.succ(z) == v : C.Int}) ->
    Aligned(C.Floor{i, x, z, l}, C.Floor{j, u, v, h}, C.South{}):
  %ex : Aligned(C.Floor{i, x, z, l}, C.Floor{j, _, v, h}, C.South{})
  %ez : Aligned(C.Floor{i, x, z, l}, C.Floor{j, x, _, h}, C.South{})
  join_eq(D.mix(x, x), D.mix(z, C.Int.succ(z)), D.code(x, True{}), D.code(C.Int.succ(z), False{}),
    l, h, D.center_mix(x), D.forward(z))

def north(-i: Nat, -j: Nat, x: C.Int, +z: C.Int, -u: C.Int, -v: C.Int, -l: C.Int, -h: C.Int,
    ex: {x == u : C.Int}, ez: {C.Int.pred(z) == v : C.Int}) ->
    Aligned(C.Floor{i, x, z, l}, C.Floor{j, u, v, h}, C.North{}):
  %ex : Aligned(C.Floor{i, x, z, l}, C.Floor{j, _, v, h}, C.North{})
  %ez : Aligned(C.Floor{i, x, z, l}, C.Floor{j, x, _, h}, C.North{})
  %Equal.sym(C.Int, C.Int.succ(C.Int.pred(z)), z, D.succ_pred(z)) :
    {join(D.mix(x, x), D.mix(z, C.Int.pred(z)), l, h) ==
      Faces{E.Point{D.code(x, True{}), D.code(z, False{}), l}, E.Point{D.code(x, True{}), D.code(_, False{}), h}} : Faces}
  join_eq(D.mix(x, x), D.mix(z, C.Int.pred(z)), D.code(x, True{}), D.code(z, False{}),
    l, h, D.center_mix(x), D.backward(z))

def east(-i: Nat, -j: Nat, x: C.Int, z: C.Int, -u: C.Int, -v: C.Int, -l: C.Int, -h: C.Int,
    ex: {C.Int.succ(x) == u : C.Int}, ez: {z == v : C.Int}) ->
    Aligned(C.Floor{i, x, z, l}, C.Floor{j, u, v, h}, C.East{}):
  %ex : Aligned(C.Floor{i, x, z, l}, C.Floor{j, _, v, h}, C.East{})
  %ez : Aligned(C.Floor{i, x, z, l}, C.Floor{j, C.Int.succ(x), _, h}, C.East{})
  join_eq(D.mix(x, C.Int.succ(x)), D.mix(z, z), D.code(C.Int.succ(x), False{}), D.code(z, True{}),
    l, h, D.forward(x), D.center_mix(z))

def west(-i: Nat, -j: Nat, +x: C.Int, z: C.Int, -u: C.Int, -v: C.Int, -l: C.Int, -h: C.Int,
    ex: {C.Int.pred(x) == u : C.Int}, ez: {z == v : C.Int}) ->
    Aligned(C.Floor{i, x, z, l}, C.Floor{j, u, v, h}, C.West{}):
  %ex : Aligned(C.Floor{i, x, z, l}, C.Floor{j, _, v, h}, C.West{})
  %ez : Aligned(C.Floor{i, x, z, l}, C.Floor{j, C.Int.pred(x), _, h}, C.West{})
  %Equal.sym(C.Int, C.Int.succ(C.Int.pred(x)), x, D.succ_pred(x)) :
    {join(D.mix(x, C.Int.pred(x)), D.mix(z, z), l, h) ==
      Faces{E.Point{D.code(x, False{}), D.code(z, True{}), l}, E.Point{D.code(_, False{}), D.code(z, True{}), h}} : Faces}
  join_eq(D.mix(x, C.Int.pred(x)), D.mix(z, z), D.code(x, False{}), D.code(z, True{}),
    l, h, D.backward(x), D.center_mix(z))

def select(sx: Bool, sz: Bool, e: Bool, w: Bool, s: Bool, n: Bool, -a: C.Floor, -b: C.Floor,
    down: {sx == True{} : Bool} -> {s == True{} : Bool} -> Aligned(a, b, C.South{}),
    up: {sx == True{} : Bool} -> {n == True{} : Bool} -> Aligned(a, b, C.North{}),
    right: {e == True{} : Bool} -> {sz == True{} : Bool} -> Aligned(a, b, C.East{}),
    left: {w == True{} : Bool} -> {sz == True{} : Bool} -> Aligned(a, b, C.West{})) ->
    {span(a, b) == target(C.side_to.pick(sx, sz, e, w, s, n), a, b) : Faces}:
  match sx sz e w s n:
    case True{} _ True{} True{} True{} True{}:
      down({==}, {==})
    case True{} _ True{} True{} True{} False{}:
      down({==}, {==})
    case True{} _ True{} False{} True{} True{}:
      down({==}, {==})
    case True{} _ True{} False{} True{} False{}:
      down({==}, {==})
    case True{} _ False{} True{} True{} True{}:
      down({==}, {==})
    case True{} _ False{} True{} True{} False{}:
      down({==}, {==})
    case True{} _ False{} False{} True{} True{}:
      down({==}, {==})
    case True{} _ False{} False{} True{} False{}:
      down({==}, {==})
    case True{} _ True{} True{} False{} True{}:
      up({==}, {==})
    case True{} _ True{} False{} False{} True{}:
      up({==}, {==})
    case True{} _ False{} True{} False{} True{}:
      up({==}, {==})
    case True{} _ False{} False{} False{} True{}:
      up({==}, {==})
    case True{} False{} True{} True{} False{} False{}:
      {==}
    case True{} False{} True{} False{} False{} False{}:
      {==}
    case True{} False{} False{} True{} False{} False{}:
      {==}
    case True{} False{} False{} False{} False{} False{}:
      {==}
    case True{} True{} True{} True{} False{} False{}:
      right({==}, {==})
    case True{} True{} True{} False{} False{} False{}:
      right({==}, {==})
    case True{} True{} False{} True{} False{} False{}:
      left({==}, {==})
    case True{} True{} False{} False{} False{} False{}:
      {==}
    case False{} False{} _ _ _ _:
      {==}
    case False{} True{} True{} True{} _ _:
      right({==}, {==})
    case False{} True{} True{} False{} _ _:
      right({==}, {==})
    case False{} True{} False{} True{} _ _:
      left({==}, {==})
    case False{} True{} False{} False{} _ _:
      {==}

def aligned(a: C.Floor, b: C.Floor) -> {span(a, b) == target(C.side_to(a, b), a, b) : Faces}:
  match a b:
    case C.Floor{i, +x, +z, l} C.Floor{j, +u, +v, h}:
      select(C.Int.same(x, u), C.Int.same(z, v), C.Int.same(C.Int.succ(x), u), C.Int.same(C.Int.pred(x), u),
        C.Int.same(C.Int.succ(z), v), C.Int.same(C.Int.pred(z), v), a, b,
        ex => ez => south(i, j, x, z, u, v, l, h, A.int_equal(x, u, ex), A.int_equal(C.Int.succ(z), v, ez)),
        ex => ez => north(i, j, x, z, u, v, l, h, A.int_equal(x, u, ex), A.int_equal(C.Int.pred(z), v, ez)),
        ex => ez => east(i, j, x, z, u, v, l, h, A.int_equal(C.Int.succ(x), u, ex), A.int_equal(z, v, ez)),
        ex => ez => west(i, j, x, z, u, v, l, h, A.int_equal(C.Int.pred(x), u, ex), A.int_equal(z, v, ez)))
