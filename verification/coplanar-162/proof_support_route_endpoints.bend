import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_semantics.bend as S
import ./proof_support_nat.bend as N
import ./proof_support_identity.bend as H
import ./proof_support_adequacy.bend as B

def from(l: T.Leg) -> T.Point:
  T.Leg{a, _} = l
  a

def to(l: T.Leg) -> T.Point:
  T.Leg{_, b} = l
  b

# One counterexample suffices. The original universally quantified footprint
# evidence is affine, so a proof must not assume it can be duplicated.
def EndFails(-bounds: I.Bounds, -leg: T.Leg) -> Type:
  Or({I.in_bounds(bounds, from(leg)) == False{} : Bool},
     {I.in_bounds(bounds, to(leg)) == False{} : Bool})

def FailedLeg(-bounds: I.Bounds, -points: List<&2, T.Point>) -> Type:
  Exists(Nat, i => Exists(T.Leg, leg => Pair({S.nth_leg(points, i) == Some{leg} : Maybe<&2, T.Leg>},
    EndFails(bounds, leg))))

def and_false(a: Bool, -b: Bool, no: {Bool.and(a, b) == False{} : Bool}) ->
    Or({a == False{} : Bool}, {b == False{} : Bool}):
  match a:
    case False{}:
      Inl{{==}}
    case True{}:
      Inr{no}

def single_false(a: Bool, no: {Bool.and(a, True{}) == False{} : Bool}) -> {a == False{} : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, B.impossible_false(no))

def last_vertex_bad(-bounds: I.Bounds, x: T.Point, y: T.Point,
    fail: {I.in_bounds(bounds, y) == False{} : Bool}) -> FailedLeg(bounds, x <> y <> Nil{}):
  (0n, (T.Leg{x, y}, ({==}, Inr{fail})))

def shift_witness(-bounds: I.Bounds, -x: T.Point, -y: T.Point, -z: T.Point, -rest: List<&2, T.Point>,
    fault: FailedLeg(bounds, y <> z <> rest)) -> FailedLeg(bounds, x <> y <> z <> rest):
  (i, found) = fault
  (1n+i, found)

def keep_bad(-bounds: I.Bounds, x: T.Point, y: T.Point, -rest: List<&2, T.Point>,
    bad: Or({I.in_bounds(bounds, x) == False{} : Bool}, {I.every_vertex(bounds, y <> rest) == False{} : Bool}),
    later: {I.every_vertex(bounds, y <> rest) == False{} : Bool} -> FailedLeg(bounds, x <> y <> rest)) ->
    FailedLeg(bounds, x <> y <> rest):
  match bad:
    case Inl{here}:
      (0n, (T.Leg{x, y}, ({==}, Inl{here})))
    case Inr{elsewhere}:
      later(elsewhere)

def failed_vertex_has_leg(rest: List<&2, T.Point>, +x: T.Point, +y: T.Point, +bounds: I.Bounds,
    rejected: {I.every_vertex(bounds, x <> y <> rest) == False{} : Bool}) -> FailedLeg(bounds, x <> y <> rest):
  match rest:
    case Nil{}:
      keep_bad(bounds, x, y, Nil{},
        and_false(I.in_bounds(bounds, x), I.every_vertex(bounds, y <> Nil{}), rejected),
        tail => last_vertex_bad(bounds, x, y, single_false(I.in_bounds(bounds, y), tail)))
    case Con{+z, +after}:
      keep_bad(bounds, x, y, z <> after,
        and_false(I.in_bounds(bounds, x), I.every_vertex(bounds, y <> z <> after), rejected),
        tail => shift_witness(bounds, x, y, z, after, failed_vertex_has_leg(after, y, z, bounds, tail)))

def EndsPass(-bounds: I.Bounds, -leg: T.Leg) -> Type:
  Pair({I.in_bounds(bounds, from(leg)) == True{} : Bool},
       {I.in_bounds(bounds, to(leg)) == True{} : Bool})

def IfSomeEnds(-bounds: I.Bounds, result: Maybe<&2, T.Leg>) -> Type:
  match result:
    case None{}:
      Unit
    case Some{l}:
      EndsPass(bounds, l)

def if_none(result: Maybe<&2, T.Leg>) -> Type:
  match result:
    case None{}:
      Unit
    case Some{_}:
      Empty

def none_impossible(-l: T.Leg, eq: {None{} == Some{l} : Maybe<&2, T.Leg>}) -> Empty:
  %eq : if_none(_)
  Unit{}

def first_two_proof(+bounds: I.Bounds, -x: T.Point, +y: T.Point, +rest: List<&2, T.Point>,
    parts: Pair({I.in_bounds(bounds, x) == True{} : Bool}, {I.every_vertex(bounds, y <> rest) == True{} : Bool})) ->
    EndsPass(bounds, T.Leg{x, y}):
  (here, later) = parts
  (here, Pair.fst({I.in_bounds(bounds, y) == True{} : Bool}, {I.every_vertex(bounds, rest) == True{} : Bool},
    H.and_sound(I.in_bounds(bounds, y), I.every_vertex(bounds, rest), later)))

def first_two(+bounds: I.Bounds, +x: T.Point, +y: T.Point, +rest: List<&2, T.Point>,
    yes: {I.every_vertex(bounds, x <> y <> rest) == True{} : Bool}) -> EndsPass(bounds, T.Leg{x, y}):
  first_two_proof(bounds, x, y, rest, H.and_sound(I.in_bounds(bounds, x), I.every_vertex(bounds, y <> rest), yes))

def first_index_substitute(+bounds: I.Bounds, +x: T.Point, +y: T.Point, rest: List<&2, T.Point>, -leg: T.Leg,
    all: {I.every_vertex(bounds, x <> y <> rest) == True{} : Bool},
    exact: {Some{T.Leg{x, y}} == Some{leg} : Maybe<&2, T.Leg>}) -> EndsPass(bounds, leg):
  %exact : IfSomeEnds(bounds, _)
  first_two(bounds, x, y, rest, all)

def tail_fold(+bounds: I.Bounds, x: T.Point, +rest: List<&2, T.Point>,
    all: {I.every_vertex(bounds, x <> rest) == True{} : Bool}) -> {I.every_vertex(bounds, rest) == True{} : Bool}:
  Pair.snd({I.in_bounds(bounds, x) == True{} : Bool}, {I.every_vertex(bounds, rest) == True{} : Bool},
    H.and_sound(I.in_bounds(bounds, x), I.every_vertex(bounds, rest), all))

def accepted_vertex_ends(points: List<&2, T.Point>, i: Nat, +bounds: I.Bounds, -leg: T.Leg,
    all: {I.every_vertex(bounds, points) == True{} : Bool},
    exact: {S.nth_leg(points, i) == Some{leg} : Maybe<&2, T.Leg>}) -> EndsPass(bounds, leg):
  match points i:
    case Nil{} 0n:
      Empty.absurd(EndsPass(bounds, leg), none_impossible(leg, exact))
    case Nil{} 1n+_:
      Empty.absurd(EndsPass(bounds, leg), none_impossible(leg, exact))
    case Con{x, Nil{}} 0n:
      Empty.absurd(EndsPass(bounds, leg), none_impossible(leg, exact))
    case Con{x, Con{y, rest}} 0n:
      first_index_substitute(bounds, x, y, rest, leg, all, exact)
    case Con{x, +rest} 1n+j:
      accepted_vertex_ends(rest, j, bounds, leg, tail_fold(bounds, x, rest, all), exact)
