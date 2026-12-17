import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_support_law.bend as F
import ./proof_support_route_endpoints.bend as E
import ./proof_support_blend_ends.bend as B
import ./proof_support_bounds_transport.bend as R
import ./proof_support_center_agreement.bend as C
import ./proof_support_nat.bend as N

def vertices(r: T.Route) -> List<&2, T.Point>:
  T.Route{_, _, _, v} = r
  v

def same_lookup(r: T.Route, i: Nat) -> {S.leg_at(r, i) == S.nth_leg(vertices(r), i) : Maybe<&2, T.Leg>}:
  T.Route{_, _, _, _} = r
  {==}

def expose_leg(r: T.Route, i: Nat, -leg: T.Leg, hit: {S.leg_at(r, i) == Some{leg} : Maybe<&2, T.Leg>}) ->
    {S.nth_leg(vertices(r), i) == Some{leg} : Maybe<&2, T.Leg>}:
  %same_lookup(r, i) : {_ == Some{leg} : Maybe<&2, T.Leg>}
  hit

def hide_leg(r: T.Route, i: Nat, -leg: T.Leg, hit: {S.nth_leg(vertices(r), i) == Some{leg} : Maybe<&2, T.Leg>}) ->
    {S.leg_at(r, i) == Some{leg} : Maybe<&2, T.Leg>}:
  %Equal.sym(Maybe<&2, T.Leg>, S.leg_at(r, i), S.nth_leg(vertices(r), i), same_lookup(r, i)) :
    {_ == Some{leg} : Maybe<&2, T.Leg>}
  hit

# These are explicit premises of this lifting lemma, not open laws with proof
# placeholders. Constructing their inhabitants is the remaining geometry job.
def ConvexBounds(-b: I.Bounds) -> Type:
  @leg: T.Leg -> @t: T.Rat -> {S.unit_parameter(t) == True{} : Bool} ->
    E.EndsPass(b, leg) -> {I.in_bounds(b, S.affine(leg, t)) == True{} : Bool}

def SquareFromBounds(-p: T.RectPair, -b: I.Bounds) -> Type:
  @x: T.Point -> {I.in_bounds(b, x) == True{} : Bool} -> F.SquareOnUnion(p, x)

def BoundsFromSquare(-p: T.RectPair, -b: I.Bounds) -> Type:
  @x: T.Point -> F.SquareOnUnion(p, x) -> {I.in_bounds(b, x) == True{} : Bool}

def fold_forward(+p: T.RectPair, +r: T.Route, +b: I.Bounds,
    convex: ConvexBounds(b), local: SquareFromBounds(p, b),
    pass: {I.every_vertex(b, vertices(r)) == True{} : Bool}) -> F.WholeRationalFootprint(p, r):
  +i => +leg => +t => at => in_unit =>
    local(S.affine(leg, t), convex(leg, t, in_unit, E.accepted_vertex_ends(vertices(r), i, b, leg, pass, expose_leg(r, i, leg, at))))

def contradict(-flag: Bool, fail: {flag == False{} : Bool}, yes: {flag == True{} : Bool}) -> Empty:
  N.false_not_true(Equal.trans(Bool, False{}, flag, True{}, Equal.sym(Bool, flag, False{}, fail), yes))

def origin_fault(+b: I.Bounds, +leg: T.Leg, -p: T.RectPair, -r: T.Route, i: Nat,
    exact: {S.leg_at(r, i) == Some{leg} : Maybe<&2, T.Leg>},
    broken: {I.in_bounds(b, E.from(leg)) == False{} : Bool},
    local: BoundsFromSquare(p, b), whole: F.WholeRationalFootprint(p, r)) -> Empty:
  +x = S.affine(leg, B.unit_zero())
  +end = E.from(leg)
  contradict(I.in_bounds(b, end), broken,
    R.bounds_transport(b, x, end, C.points_sym(end, x, B.affine_zero(leg)),
      local(x, whole(i, leg, B.unit_zero(), exact, B.zero_parameter()))))

def destination_fault(+b: I.Bounds, +leg: T.Leg, -p: T.RectPair, -r: T.Route, i: Nat,
    exact: {S.leg_at(r, i) == Some{leg} : Maybe<&2, T.Leg>},
    broken: {I.in_bounds(b, E.to(leg)) == False{} : Bool},
    local: BoundsFromSquare(p, b), whole: F.WholeRationalFootprint(p, r)) -> Empty:
  +x = S.affine(leg, B.unit_one())
  +end = E.to(leg)
  contradict(I.in_bounds(b, end), broken,
    R.bounds_transport(b, x, end, C.points_sym(end, x, B.affine_one(leg)),
      local(x, whole(i, leg, B.unit_one(), exact, B.one_parameter()))))

def reject_endpoint(b: I.Bounds, leg: T.Leg, -p: T.RectPair, -r: T.Route, i: Nat,
    exact: {S.leg_at(r, i) == Some{leg} : Maybe<&2, T.Leg>},
    failure: E.EndFails(b, leg), local: BoundsFromSquare(p, b), whole: F.WholeRationalFootprint(p, r)) -> Empty:
  match failure:
    case Inl{bad}:
      origin_fault(b, leg, p, r, i, exact, bad, local, whole)
    case Inr{bad}:
      destination_fault(b, leg, p, r, i, exact, bad, local, whole)

def use_fault(b: I.Bounds, -p: T.RectPair, r: T.Route, found: E.FailedLeg(b, vertices(r)),
    local: BoundsFromSquare(p, b), whole: F.WholeRationalFootprint(p, r)) -> Empty:
  (+i, (leg, (at, bad))) = found
  reject_endpoint(b, leg, p, r, i, hide_leg(r, i, leg, at), bad, local, whole)

def FoldReverseTwo(-p: T.RectPair, -b: I.Bounds, -frame: T.Frame, -src: T.TileId, -dst: T.TileId,
    -a: T.Point, -c: T.Point, -rest: List<&2, T.Point>) -> Type:
  BoundsFromSquare(p, b) ->
    F.WholeRationalFootprint(p, T.Route{frame, src, dst, a <> c <> rest}) ->
    {I.every_vertex(b, a <> c <> rest) == True{} : Bool}

def choose_fold_result(+b: I.Bounds, -p: T.RectPair, frame: T.Frame, src: T.TileId, dst: T.TileId,
    +a: T.Point, +c: T.Point, +rest: List<&2, T.Point>, pass: Bool,
    decision: {I.every_vertex(b, a <> c <> rest) == pass : Bool}) -> FoldReverseTwo(p, b, frame, src, dst, a, c, rest):
  match pass:
    case True{}:
      local => whole => decision
    case False{}:
      local => whole => Empty.absurd({I.every_vertex(b, a <> c <> rest) == True{} : Bool},
        use_fault(b, p, T.Route{frame, src, dst, a <> c <> rest}, E.failed_vertex_has_leg(rest, a, c, b, decision), local, whole))

def fold_reverse_two(+b: I.Bounds, -p: T.RectPair, frame: T.Frame, src: T.TileId, dst: T.TileId,
    +a: T.Point, +c: T.Point, +rest: List<&2, T.Point>) -> FoldReverseTwo(p, b, frame, src, dst, a, c, rest):
  choose_fold_result(b, p, frame, src, dst, a, c, rest, I.every_vertex(b, a <> c <> rest), {==})
