import Base
import ./coplanar_types.bend as T
import ./coplanar_exact.bend as A
import ./coplanar_interval.bend as I

type Axis is Data:
  AlongX{}
  AlongZ{}

def along(a: Axis, p: T.Point) -> T.Rat:
  match a p:
    case AlongX{} T.Point{x, _, _}:
      x
    case AlongZ{} T.Point{_, _, z}:
      z

def across(a: Axis, p: T.Point) -> T.Rat:
  match a p:
    case AlongX{} T.Point{_, _, z}:
      z
    case AlongZ{} T.Point{x, _, _}:
      x

def directed(up: Bool, before: T.Rat, after: T.Rat) -> Bool:
  match up:
    case True{}:
      A.le(before, after)
    case False{}:
      A.le(after, before)

def vertices(ps: List<&2, T.Point>, +a: Axis, +up: Bool, +h: T.Rat, +other: T.Rat, prior: T.Rat) -> Bool:
  match ps:
    case Nil{}:
      True{}
    case Con{+p, rest}:
      T.Point{_, y, _} = p
      +next = along(a, p)
      A.eq(y, h) && A.eq(across(a, p), other) && directed(up, prior, next) &&
        vertices(rest, a, up, h, other, next)

def axis(+a: T.Point, +b: T.Point) -> Axis:
  T.Point{x, _, _} = a
  T.Point{u, _, _} = b
  Bool.pick(Axis, A.eq(x, u), AlongZ{}, AlongX{})

def order_on_centres(+a: T.Point, +b: T.Point, ps: List<&2, T.Point>) -> Bool:
  T.Point{_, h, _} = a
  +k = axis(a, b)
  +first = along(k, a)
  vertices(ps, k, A.le(first, along(k, b)), h, across(k, a), first)

def order_on_pair(+p: T.RectPair, ps: List<&2, T.Point>) -> Bool:
  order_on_centres(I.start(p), I.destination(p), ps)

def check_gate(g: T.Gate) -> Bool:
  match g:
    case T.PairReady{p, T.Route{_, _, _, ps}}:
      order_on_pair(p, ps)
    case _:
      False{}

def check(q: T.Query) -> Bool:
  check_gate(I.gate(q))
