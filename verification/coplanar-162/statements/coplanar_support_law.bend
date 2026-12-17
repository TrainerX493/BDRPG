import Base
import ./coplanar_types.bend as T
import ./coplanar_exact.bend as A
import ./coplanar_semantics.bend as S
import ./coplanar_interval.bend as I
import ./coplanar_rational_reference.bend as R
import ./coplanar_rational_adequacy.bend as Q
import ./coplanar_projection_reference.bend as P
import ./coplanar_witnesses.bend as W

# Rational point semantics, not an inset/vertex check.
def SquareOnUnion(-p: T.RectPair, -point: T.Point) -> Type:
  Pair(
    {S.on_plane(p, point) == True{} : Bool},
    @x: T.Rat -> @z: T.Rat ->
      {S.square_has(p, point, x, z) == True{} : Bool} ->
      Or({S.first_has(p, x, z) == True{} : Bool},
         {S.last_has(p, x, z) == True{} : Bool}))

def WholeRationalFootprint(-p: T.RectPair, -r: T.Route) -> Type:
  @i: Nat -> @leg: T.Leg -> @t: T.Rat ->
    {S.leg_at(r, i) == Some{leg} : Maybe<&2, T.Leg>} ->
    {S.unit_parameter(t) == True{} : Bool} ->
    SquareOnUnion(p, S.affine(leg, t))

def SupportDuty(-q: T.Query, state: T.Gate) -> Type:
  match state:
    case T.BadInput{}:
      {I.check(q) == T.Malformed{} : T.Decision}
    case T.NotPair{}:
      {I.check(q) == T.OutsidePair{} : T.Decision}
    case T.WrongRoute{}:
      {I.check(q) == T.InvalidRoute{} : T.Decision}
    case T.PairReady{+p, +r}:
      Pair(
        ({I.check(q) == T.Accepted{} : T.Decision} -> WholeRationalFootprint(p, r)),
        Pair(
          (WholeRationalFootprint(p, r) -> {I.check(q) == T.Accepted{} : T.Decision}),
          Or({I.check(q) == T.Accepted{} : T.Decision},
             {I.check(q) == T.Unsupported{} : T.Decision})))

# Structural equality is the independently stated key meaning.
def FrameEquality(-a: T.Frame, -b: T.Frame) -> Type:
  Pair(
    ({A.frame_equal(a, b) == True{} : Bool} -> {a == b : T.Frame}),
    ({a == b : T.Frame} -> {A.frame_equal(a, b) == True{} : Bool}))

def TileEquality(-a: T.TileId, -b: T.TileId) -> Type:
  Pair(
    ({A.tile_equal(a, b) == True{} : Bool} -> {a == b : T.TileId}),
    ({a == b : T.TileId} -> {A.tile_equal(a, b) == True{} : Bool}))

def AddressEquality() -> Type:
  Pair((@a: T.Frame -> @b: T.Frame -> FrameEquality(a, b)),
       (@a: T.TileId -> @b: T.TileId -> TileEquality(a, b)))

def AbsoluteCentreWitness() -> Type:
  Pair(R.SamePoint(S.first_centre(W.pair()), W.absolute_start()),
    Pair(R.SamePoint(S.last_centre(W.pair()), W.absolute_end()),
      Pair(R.SamePoint(I.start(W.pair()), W.absolute_start()),
           R.SamePoint(I.destination(W.pair()), W.absolute_end()))))

def AdmittedWitness(-r: T.Route, -decision: T.Decision) -> Type:
  Pair(
    {S.classify(T.Offer{W.pair(), r}) == T.PairReady{W.pair(), r} : T.Gate},
    {I.check(T.Offer{W.pair(), r}) == decision : T.Decision})

def UnsupportedWitness(-r: T.Route) -> Type:
  Pair(AdmittedWitness(r, T.Unsupported{}),
       (WholeRationalFootprint(W.pair(), r) -> Empty))

def AtEdgeWitness() -> Type:
  Pair(AdmittedWitness(W.touches_edge(), T.Accepted{}),
       WholeRationalFootprint(W.pair(), W.touches_edge()))

def ExposedTipDuty(-c: T.Point, -x: T.Rat, -z: T.Rat) -> Type:
  Pair({S.square_has(W.pair(), c, x, z) == True{} : Bool},
    Pair({S.first_has(W.pair(), x, z) == False{} : Bool},
         {S.last_has(W.pair(), x, z) == False{} : Bool}))

def CentreOverFloor(c: T.Point) -> Type:
  T.Point{x, _, z} = c
  {S.last_has(W.pair(), x, z) == True{} : Bool}

def OverhangEvidence() -> Type:
  Pair({S.leg_at(W.overhang(), 0n) == Some{W.overhang_leg()} : Maybe<&2, T.Leg>},
    Pair({S.unit_parameter(W.one_parameter()) == True{} : Bool},
      Pair(R.SamePoint(S.affine(W.overhang_leg(), W.one_parameter()), W.overhang_centre()),
        Pair({S.on_plane(W.pair(), W.overhang_centre()) == True{} : Bool},
          Pair(CentreOverFloor(W.overhang_centre()),
               ExposedTipDuty(W.overhang_centre(), W.overhang_tip_x(), W.overhang_tip_z()))))))

def LatePlaneEvidence() -> Type:
  Pair({S.leg_at(W.late_hover(), 1n) == Some{W.late_leg()} : Maybe<&2, T.Leg>},
    Pair({S.unit_parameter(W.half_parameter()) == True{} : Bool},
      Pair(R.SamePoint(S.affine(W.late_leg(), W.half_parameter()), W.late_leg_midpoint()),
           {S.on_plane(W.pair(), W.late_leg_midpoint()) == False{} : Bool})))

def SupportWitnesses() -> Type:
  Pair(AbsoluteCentreWitness(),
    Pair(AtEdgeWitness(),
      Pair(Pair(UnsupportedWitness(W.overhang()), OverhangEvidence()),
           Pair(UnsupportedWitness(W.late_hover()), LatePlaneEvidence()))))

def SquareExtentDuty(f: T.FloorRow, cell: Nat, actual: S.Rectangle) -> Type:
  S.Rectangle{x0, x1, z0, z1} = actual
  P.Square(f, cell, x0, x1, z0, z1)

def FloorProjectionDuty(+f: T.FloorRow, +c: Nat, +q: Nat, s: T.Point, i: T.Point) -> Type:
  Pair(P.Centre(f, c, q, s),
    Pair(P.Centre(f, c, q, i), SquareExtentDuty(f, c, S.rectangle(c, f))))

def ProjectionDuty(+p: T.RectPair) -> Type:
  T.RectPair{_, a, b, cp, ep, _} = p
  +c: Nat = 1n+cp
  +q: Nat = 1n+ep
  Pair(FloorProjectionDuty(a, c, q, S.first_centre(p), I.start(p)),
       FloorProjectionDuty(b, c, q, S.last_centre(p), I.destination(p)))

def AdmittedProjection(-p: T.RectPair) -> Type:
  {S.valid_pair(p) == True{} : Bool} -> ProjectionDuty(p)

def Support162S() -> Type:
  Pair((@q: T.Query -> SupportDuty(q, S.classify(q))),
    Pair(AddressEquality(),
      Pair(Q.ArithmeticAdequacy(),
        Pair((@p: T.RectPair -> AdmittedProjection(p)), SupportWitnesses()))))
