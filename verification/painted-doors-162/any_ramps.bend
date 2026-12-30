import Base
import ../highest-support-162/order.bend as O
import ../painted-map-162/map.bend as P
import ../painted-map-162/statements.bend as L
import ../painted-map-162/parts/facts.bend as F
import ../painted-map-162/parts/linear.bend as A
import ../painted-map-162/parts/logic.bend as B
import ../painted-map-162/parts/top.bend as T
import ../painted-map-162/parts/corner.bend as K
import ../painted-map-162/parts/near.bend as N
import ../painted-map-162/parts/group.bend as G
import ../painted-map-162/parts/cap.bend as C
import ./statements.bend as S
import ./proof.bend as Q

# Ramps beside a way never climb more than two of the highest ramps. So with a share of that to
# spare, a door stays open whatever ramps are painted: at_work.bend puts the third law and this
# together. This is about the meaning alone. It uses none of the three laws and doesn't look at the
# model. proof.bend is imported because `--verdict` asks for a proof of each law.

# ---------------- Around one corner ----------------

# Two ramps above the higher of the two tiles.
def Top(+h: Nat, +k: Nat, +m: Nat) -> Nat:
  Nat.add(Nat.max(h, k), Nat.add(m, m))

# `k` is the height of a tile, `h` that of the next one on the way, `q` that of the one to the
# side, and `f` that of the one across the corner. `r1` says that a ramp leads on along the way,
# and `r2` one to the side. From there `r3` leads on along the way. `r5` leads to the side from
# the next tile, and `r6` back from there.
def side_top(+k: Nat, +h: Nat, +q: Nat, +f: Nat, +m: Nat, r2: Bool, r1: Bool, r5: Bool, r6: Bool,
    i2: G.If(r2, N.Within(k, q, m)), i5: G.If(r5, N.Within(h, f, m)), i6: G.If(r1, G.If(r6, N.Within(f, q, m)))) -> F.Le(K.seen(r2 || (r1 && r5 && r6), q, k), Top(h, k, m)):
  match r2 r1 r5 r6:
    case True{} r1 r5 r6:
      (_, +qk) = i2
      G.near1(h, k, q, m, qk)
    case False{} False{} r5 r6:
      G.kept(h, k, m)
    case False{} True{} False{} r6:
      G.kept(h, k, m)
    case False{} True{} True{} False{}:
      G.kept(h, k, m)
    case False{} True{} True{} True{}:
      (_, +fh) = i5
      (_, +qf) = i6
      G.far2(h, k, f, q, m, fh, qf)

def far_top(+k: Nat, +h: Nat, +q: Nat, +f: Nat, +m: Nat, r2: Bool, r3: Bool, r1: Bool, r5: Bool,
    i2: G.If(r2, N.Within(k, q, m)), i3: G.If(r3, N.Within(q, f, m)), i5: G.If(r5, N.Within(h, f, m))) -> F.Le(K.seen((r2 && r3) || (r1 && r5), f, k), Top(h, k, m)):
  match r2 r3 r1 r5:
    case True{} True{} r1 r5:
      (_, +qk) = i2
      (_, +fq) = i3
      G.near2(h, k, q, f, m, qk, fq)
    case True{} False{} False{} r5:
      G.kept(h, k, m)
    case True{} False{} True{} False{}:
      G.kept(h, k, m)
    case True{} False{} True{} True{}:
      (_, +fh) = i5
      G.far1(h, k, f, m, fh)
    case False{} r3 False{} r5:
      G.kept(h, k, m)
    case False{} r3 True{} False{}:
      G.kept(h, k, m)
    case False{} r3 True{} True{}:
      (_, +fh) = i5
      G.far1(h, k, f, m, fh)

def corner_top(+plan: P.Plan, +s: P.Spot, +x_axis: Bool, +back: Bool, +left: Bool) ->
    F.Le(L.highest(plan, s, C.across(x_axis, left), C.way(x_axis, back)), Top(P.height(plan, P.next(s, C.way(x_axis, back))), P.height(plan, s), N.most(plan))):
  +a = C.way(x_axis, back)
  +b = C.across(x_axis, left)
  +n = P.next(s, a)
  +t = P.next(s, b)
  +k = P.height(plan, s)
  +h = P.height(plan, n)
  +q = P.height(plan, t)
  +f = P.height(plan, P.next(n, b))
  +m = N.most(plan)
  +r1 = L.ramp(plan, s, a)
  +r2 = L.ramp(plan, s, b)
  +r3 = L.ramp(plan, t, a)
  +r5 = L.ramp(plan, n, b)
  +i2 = C.ramp_if(plan, s, b)
  +i5 = C.ramp_if(plan, n, b)
  %Equal.sym(P.Spot, P.next(t, a), P.next(n, b), C.commute(s, x_axis, back, left)) :
    F.Le(K.high(k, q, h, P.height(plan, _), L.leads_beside(plan, s, b, a), L.leads_beside(plan, s, a, b), L.leads_across(plan, s, b, a)), Top(h, k, m))
  K.most_all(Top(h, k, m), k, K.seen(L.leads_beside(plan, s, b, a), q, k), K.seen(L.leads_beside(plan, s, a, b), h, k), K.seen(L.leads_across(plan, s, b, a), f, k),
    G.kept(h, k, m),
    side_top(k, h, q, f, m, r2, r1, r5, L.ramp(plan, P.next(n, b), P.opposite(a)), i2, i5, C.sixth(plan, s, x_axis, back, left)),
    K.high_seen(L.leads_beside(plan, s, a, b), Top(h, k, m), h, k, A.trans(h, Nat.max(h, k), Top(h, k, m), T.left_max(h, k), A.more(Nat.max(h, k), Nat.add(m, m))), G.kept(h, k, m)),
    far_top(k, h, q, f, m, r2, r3, r1, r5, i2, C.third(plan, s, x_axis, back, left), i5))

# ---------------- Beside a way ----------------

def Beside(ahead: P.Side, side: P.Side) -> Type:
  {S.beside(ahead, side) == True{} : Bool}

def Low(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +side: P.Side) -> Data:
  F.Le(L.highest(plan, s, side, ahead), Top(P.height(plan, P.next(s, ahead)), P.height(plan, s), N.most(plan)))

def no(-goal: Type, e: {False{} == True{} : Bool}) -> goal:
  Empty.absurd(goal, O.false_not_true(e))

def low(+plan: P.Plan, +s: P.Spot, ahead: P.Side, side: P.Side, beside: Beside(ahead, side)) -> Low(plan, s, ahead, side):
  match ahead side:
    case P.East{} P.North{}:
      corner_top(plan, s, True{}, False{}, True{})
    case P.East{} P.South{}:
      corner_top(plan, s, True{}, False{}, False{})
    case P.West{} P.North{}:
      corner_top(plan, s, True{}, True{}, True{})
    case P.West{} P.South{}:
      corner_top(plan, s, True{}, True{}, False{})
    case P.South{} P.West{}:
      corner_top(plan, s, False{}, False{}, True{})
    case P.South{} P.East{}:
      corner_top(plan, s, False{}, False{}, False{})
    case P.North{} P.West{}:
      corner_top(plan, s, False{}, True{}, True{})
    case P.North{} P.East{}:
      corner_top(plan, s, False{}, True{}, False{})
    case P.East{} P.East{}:
      no(Low(plan, s, P.East{}, P.East{}), beside)
    case P.East{} P.West{}:
      no(Low(plan, s, P.East{}, P.West{}), beside)
    case P.West{} P.East{}:
      no(Low(plan, s, P.West{}, P.East{}), beside)
    case P.West{} P.West{}:
      no(Low(plan, s, P.West{}, P.West{}), beside)
    case P.South{} P.South{}:
      no(Low(plan, s, P.South{}, P.South{}), beside)
    case P.South{} P.North{}:
      no(Low(plan, s, P.South{}, P.North{}), beside)
    case P.North{} P.South{}:
      no(Low(plan, s, P.North{}, P.South{}), beside)
    case P.North{} P.North{}:
      no(Low(plan, s, P.North{}, P.North{}), beside)

# The higher of two heights, whichever comes first.
def swap(+h: Nat, +k: Nat, +m: Nat) -> F.Le(Top(h, k, m), Top(k, h, m)):
  A.add_both(Nat.max(h, k), Nat.max(k, h), Nat.add(m, m), Nat.add(m, m), K.high_both(Nat.max(k, h), h, k, T.right_max(k, h), T.left_max(k, h)), A.refl(Nat.add(m, m)))

def turned(ahead: P.Side, side: P.Side, beside: Beside(ahead, side)) -> Beside(P.opposite(ahead), side):
  match ahead side:
    case P.East{} P.North{}:
      {==}
    case P.East{} P.South{}:
      {==}
    case P.West{} P.North{}:
      {==}
    case P.West{} P.South{}:
      {==}
    case P.South{} P.West{}:
      {==}
    case P.South{} P.East{}:
      {==}
    case P.North{} P.West{}:
      {==}
    case P.North{} P.East{}:
      {==}
    case P.East{} P.East{}:
      beside
    case P.East{} P.West{}:
      beside
    case P.West{} P.East{}:
      beside
    case P.West{} P.West{}:
      beside
    case P.South{} P.South{}:
      beside
    case P.South{} P.North{}:
      beside
    case P.North{} P.South{}:
      beside
    case P.North{} P.North{}:
      beside

def climbs.from(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +side: P.Side, beside: Beside(ahead, side)) ->
    L.AtMost(L.highest(plan, s, side, ahead), Nat.add(S.higher(plan, s, ahead), Nat.add(N.most(plan), N.most(plan)))):
  +h = P.height(plan, P.next(s, ahead))
  +k = P.height(plan, s)
  F.true(Nat.is_le(L.highest(plan, s, side, ahead), Top(k, h, N.most(plan))),
    A.trans(L.highest(plan, s, side, ahead), Top(h, k, N.most(plan)), Top(k, h, N.most(plan)), low(plan, s, ahead, side, beside), swap(h, k, N.most(plan))))

def climbs.to(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +side: P.Side, inside: B.Yes(P.inside(s, ahead)), beside: Beside(ahead, side)) ->
    L.AtMost(L.highest(plan, P.next(s, ahead), side, P.opposite(ahead)), Nat.add(S.higher(plan, s, ahead), Nat.add(N.most(plan), N.most(plan)))):
  +n = P.next(s, ahead)
  %B.home(s, ahead, inside) : L.AtMost(L.highest(plan, n, side, P.opposite(ahead)), Nat.add(Nat.max(P.height(plan, _), P.height(plan, n)), Nat.add(N.most(plan), N.most(plan))))
  F.true(Nat.is_le(L.highest(plan, n, side, P.opposite(ahead)), Top(P.height(plan, P.next(n, P.opposite(ahead))), P.height(plan, n), N.most(plan))),
    low(plan, n, P.opposite(ahead), side, turned(ahead, side, beside)))

# ---------------- In the words of the third law ----------------

# Two of the highest ramps. One rises by at most `reach`, or `steep` if that is less.
def two_ramps(plan: P.Plan) -> Nat:
  P.Plan{_, _, _, +reach, +steep} = plan
  (Nat.min(reach, steep) + Nat.min(reach, steep) : Nat)

def two_are(plan: P.Plan) -> {Nat.add(N.most(plan), N.most(plan)) == two_ramps(plan) : Nat}:
  match plan:
    case P.Plan{_, _, _, _, _}:
      {==}

def climbs.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +side: P.Side, +inside: F.Yes(P.inside(s, ahead)), +beside: F.Yes(S.beside(ahead, side))) ->
    Pair(L.AtMost(L.highest(plan, s, side, ahead), Nat.add(S.higher(plan, s, ahead), two_ramps(plan))),
      L.AtMost(L.highest(plan, P.next(s, ahead), side, P.opposite(ahead)), Nat.add(S.higher(plan, s, ahead), two_ramps(plan)))):
  %two_are(plan) : Pair(L.AtMost(L.highest(plan, s, side, ahead), Nat.add(S.higher(plan, s, ahead), _)), L.AtMost(L.highest(plan, P.next(s, ahead), side, P.opposite(ahead)), Nat.add(S.higher(plan, s, ahead), _)))
  (climbs.from(plan, s, ahead, side, F.true(S.beside(ahead, side), beside)), climbs.to(plan, s, ahead, side, F.true(P.inside(s, ahead), inside), F.true(S.beside(ahead, side), beside)))

# On any map, `two_ramps` is as much as the third law asks for.
def climbs(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +inside: F.Yes(P.inside(s, ahead))) -> S.Climbs(plan, s, ahead, two_ramps(plan)):
  +side => beside => climbs.on(plan, s, ahead, side, inside, F.yes(S.beside(ahead, side), beside))
