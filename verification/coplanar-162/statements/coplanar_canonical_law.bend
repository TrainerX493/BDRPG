import Base
import ./coplanar_types.bend as T
import ./coplanar_semantics.bend as S
import ./coplanar_interval.bend as I
import ./coplanar_order.bend as O
import ./coplanar_witnesses.bend as W

# Existence of already ordered affine parameters is independent of the axis scan.
def OrderedAffine(-p: T.RectPair, -r: T.Route) -> Type:
  Exists(List<&2, T.Rat>, ts => {S.ordered_affine(p, r, ts) == True{} : Bool})

def CanonicalDuty(-q: T.Query, state: T.Gate) -> Type:
  match state:
    case T.BadInput{}:
      {O.check(q) == False{} : Bool}
    case T.NotPair{}:
      {O.check(q) == False{} : Bool}
    case T.WrongRoute{}:
      {O.check(q) == False{} : Bool}
    case T.PairReady{+p, +r}:
      Pair(
        ({O.check(q) == True{} : Bool} -> OrderedAffine(p, r)),
        (OrderedAffine(p, r) -> {O.check(q) == True{} : Bool}))

def QueryDuty(-q: T.Query) -> Type:
  Pair(CanonicalDuty(q, S.classify(q)),
    ({O.check(q) == True{} : Bool} -> {I.check(q) == T.Accepted{} : T.Decision}))

def PositiveDuty(-p: T.RectPair, -r: T.Route) -> Type:
  Pair(
    {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    Pair({O.check(T.Offer{p, r}) == True{} : Bool},
         {I.check(T.Offer{p, r}) == T.Accepted{} : T.Decision}))

def StraightDuty(-p: T.RectPair) -> Type:
  PositiveDuty(p, S.address(p, [S.first_centre(p), S.last_centre(p)]))

def BothDirections(-p: T.RectPair) -> Type:
  {S.valid_pair(p) == True{} : Bool} ->
    Pair(StraightDuty(p), StraightDuty(S.reverse_pair(p)))

def SupportedNoncanonical(-p: T.RectPair, -r: T.Route) -> Type:
  Pair(
    {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    Pair({I.check(T.Offer{p, r}) == T.Accepted{} : T.Decision},
         {O.check(T.Offer{p, r}) == False{} : Bool}))

def WitnessDuty() -> Type:
  Pair(
    {S.valid_pair(W.pair()) == True{} : Bool},
    Pair(
      StraightDuty(W.pair()),
      Pair(SupportedNoncanonical(W.pair(), W.detour()),
           SupportedNoncanonical(W.pair(), W.backtrack()))))

def RejectWrongAddress(-r: T.Route) -> Type:
  Pair(
    {S.classify(T.Offer{W.pair(), r}) == T.WrongRoute{} : T.Gate},
    Pair({I.check(T.Offer{W.pair(), r}) == T.InvalidRoute{} : T.Decision},
         {O.check(T.Offer{W.pair(), r}) == False{} : Bool}))

def AddressWitnessDuty() -> Type:
  Pair(PositiveDuty(W.pair(), W.straight()),
    Pair(RejectWrongAddress(W.replace_world(W.straight())),
      Pair(RejectWrongAddress(W.replace_snapshot(W.straight())),
        Pair(RejectWrongAddress(W.replace_map(W.straight())),
          Pair(RejectWrongAddress(W.replace_origin(W.straight())),
            Pair(RejectWrongAddress(W.replace_destination(W.straight())),
                 RejectWrongAddress(W.swap_address_order(W.straight()))))))))

def Canonical162C() -> Type:
  Pair((@q: T.Query -> QueryDuty(q)),
       Pair((@p: T.RectPair -> BothDirections(p)),
            Pair(WitnessDuty(), AddressWitnessDuty())))
