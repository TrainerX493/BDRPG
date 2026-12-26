import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../../highest-support-162/order.bend as O
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./at.bend as Q
import ./strip.bend as R
import ./tile.bend as T
import ./spot.bend as C
import ./fan.bend as X
import ./turn.bend as W

# The model's pieces for a flat tile and for one that goes straight along or across the way.

# ---------------- Straight on ----------------

# Both corners of each end are as high as its middle, and nothing rises beside.
def Even(+view: M.View, +h: Nat) -> Data:
  F.Both(F.Both(F.Same(T.side(view, True{}), h), F.Same(T.side(view, False{}), h)),
    F.Both(F.Both(F.Same(T.corner(view, True{}, True{}), Nat.add(h, T.end(view, True{}))), F.Same(T.corner(view, True{}, False{}), Nat.add(h, T.end(view, True{})))),
      F.Both(F.Same(T.corner(view, False{}, True{}), Nat.add(h, T.end(view, False{}))), F.Same(T.corner(view, False{}, False{}), Nat.add(h, T.end(view, False{}))))))

def six(a: Bool, b: Bool, c: Bool, d: Bool, e: Bool, f: Bool, all: F.Yes(a && b && c && d && e && f)) ->
    F.Both(F.Both(F.Yes(a), F.Yes(b)), F.Both(F.Both(F.Yes(c), F.Yes(d)), F.Both(F.Yes(e), F.Yes(f)))):
  match a b c d e f:
    case True{} True{} True{} True{} True{} True{}:
      ((Unit{}, Unit{}), ((Unit{}, Unit{}), (Unit{}, Unit{})))
    case False{} b c d e f:
      Empty.absurd(F.Both(F.Both(F.Yes(False{}), F.Yes(b)), F.Both(F.Both(F.Yes(c), F.Yes(d)), F.Both(F.Yes(e), F.Yes(f)))), all)
    case True{} False{} c d e f:
      Empty.absurd(F.Both(F.Both(F.Yes(True{}), F.Yes(False{})), F.Both(F.Both(F.Yes(c), F.Yes(d)), F.Both(F.Yes(e), F.Yes(f)))), all)
    case True{} True{} False{} d e f:
      Empty.absurd(F.Both(F.Both(F.Yes(True{}), F.Yes(True{})), F.Both(F.Both(F.Yes(False{}), F.Yes(d)), F.Both(F.Yes(e), F.Yes(f)))), all)
    case True{} True{} True{} False{} e f:
      Empty.absurd(F.Both(F.Both(F.Yes(True{}), F.Yes(True{})), F.Both(F.Both(F.Yes(True{}), F.Yes(False{})), F.Both(F.Yes(e), F.Yes(f)))), all)
    case True{} True{} True{} True{} False{} f:
      Empty.absurd(F.Both(F.Both(F.Yes(True{}), F.Yes(True{})), F.Both(F.Both(F.Yes(True{}), F.Yes(True{})), F.Both(F.Yes(False{}), F.Yes(f)))), all)
    case True{} True{} True{} True{} True{} False{}:
      Empty.absurd(F.Both(F.Both(F.Yes(True{}), F.Yes(True{})), F.Both(F.Both(F.Yes(True{}), F.Yes(True{})), F.Both(F.Yes(True{}), F.Yes(False{})))), all)

def even(view: M.View, +h: Nat, yes: F.Yes(M.straight(h, view))) -> Even(view, h):
  match view:
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr}:
      six(Nat.is_eq(left, h), Nat.is_eq(right, h), Nat.is_eq(bl, Nat.add(h, back)), Nat.is_eq(br, Nat.add(h, back)), Nat.is_eq(fl, Nat.add(h, front)), Nat.is_eq(fr, Nat.add(h, front)), yes)

def even_side(+view: M.View, +h: Nat, left: Bool, even: Even(view, h)) -> F.Same(T.side(view, left), h):
  match left:
    case True{}:
      ((one, _), _) = even
      one
    case False{}:
      ((_, other), _) = even
      other

def even_corner(+view: M.View, +h: Nat, behind: Bool, left: Bool, even: Even(view, h)) -> F.Same(T.corner(view, behind, left), Nat.add(h, T.end(view, behind))):
  match behind left:
    case True{} True{}:
      (_, ((e, _), _)) = even
      e
    case True{} False{}:
      (_, ((_, e), _)) = even
      e
    case False{} True{}:
      (_, (_, (e, _))) = even
      e
    case False{} False{}:
      (_, (_, (_, e))) = even
      e

# Then only the steps along the way matter.
def even_is(+half: Nat, +h: Nat, +end: Nat, +side: Nat, +corner: Nat, +a: Nat, +b: Nat, +as: F.Le(a, half), +bs: F.Le(b, half), +sides: F.Same(side, h), +corners: F.Same(corner, Nat.add(h, end))) ->
    F.Same(Nat.add(Q.quarter(half, h, end, side, corner, a, b), Nat.mul(a, h)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(a, end))):
  +y = Q.quarter(half, h, end, side, corner, a, b)
  F.cases(F.Same(Nat.add(y, Nat.mul(a, h)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(a, end))), b, a,
    +ba => A.same([h, half, a, end, y, corner, b], [A.Even{G.V{6n}, G.L{0n}, G.V{5n}, G.A{G.V{0n}, G.V{3n}}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{4n}, G.A{G.M{G.V{0n}, G.A{G.V{2n}, G.V{6n}}}, G.M{G.V{3n}, G.V{6n}}}},
      G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{3n}, G.V{2n}}}, G.M{G.V{5n}, G.V{6n}}}}], G.A{G.V{4n}, G.M{G.V{2n}, G.V{0n}}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, (corners, (Q.out(half, h, end, side, corner, a, b, ba, as), Unit{})), {==}),
    +no => A.same([h, half, a, end, y, corner, side, b], [A.Even{G.V{2n}, G.L{0n}, G.V{5n}, G.A{G.V{0n}, G.V{3n}}}, A.Even{G.V{7n}, G.V{2n}, G.V{6n}, G.V{0n}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{4n}, G.A{G.M{G.V{0n}, G.A{G.V{7n}, G.V{2n}}}, G.M{G.V{6n}, G.V{2n}}}},
      G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{6n}, G.V{7n}}}, G.M{G.V{5n}, G.V{2n}}}}], G.A{G.V{4n}, G.M{G.V{2n}, G.V{0n}}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, (corners, (sides,
      (Q.beside(half, h, end, side, corner, a, b, X.later(b, a, no), bs), Unit{}))), {==}))

def middle_high(+ahead: Bool, +center: Nat, +half: Nat, +h: Nat, +end: Nat, +a: Nat, +q: Nat, +y: Nat, +room: F.Le(half, center), +as: F.Le(a, half), +off: R.Off(ahead, center, a, q),
    +eq: F.Same(Nat.add(y, Nat.mul(a, h)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(a, end)))) -> X.High(M.middle(ahead, center, half, h, end), q, y):
  +top = M.level(half, h)
  +z = M.after_steps(top, a, end, h)
  X.high(M.middle(ahead, center, half, h, end), q, y, z, X.on_middle(ahead, center, half, h, end, a, q, room, as, off),
    A.le([z, y, a, h, half, end], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.M{G.V{2n}, G.V{3n}}}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}, G.M{G.V{2n}, G.V{5n}}}},
      A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}, G.M{G.V{2n}, G.V{5n}}}, G.A{G.M{G.V{2n}, G.V{3n}}, G.V{0n}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
      (A.up(Nat.add(y, Nat.mul(a, h)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(a, end)), eq),
      (A.down(Nat.add(Nat.mul(a, h), z), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(a, end)),
      R.end_is(top, a, end, h, A.le([h, half, a, end], [A.Hint{G.V{0n}, G.V{2n}, G.V{1n}}], G.M{G.V{2n}, G.V{0n}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.A{G.M{G.V{0n}, G.V{1n}}, G.M{G.V{2n}, G.V{3n}}}, (as, Unit{}), {==}))), Unit{})), {==}))

def halves(+center: Nat, +half: Nat, +h: Nat, +view: M.View) -> List<&2, S.Patch>:
  [M.middle(False{}, center, half, h, T.end(view, True{})), M.middle(True{}, center, half, h, T.end(view, False{}))]

def halves_list(+view: M.View, behind: Bool, +center: Nat, +half: Nat, +h: Nat, +q: Nat, +y: Nat, high: X.High(M.middle(Bool.not(behind), center, half, h, T.end(view, behind)), q, y)) ->
    T.Carried(halves(center, half, h, view), q, y):
  match behind:
    case True{}:
      Inl{W.lift(M.middle(False{}, center, half, h, T.end(view, True{})), q, y, high)}
    case False{}:
      Inr{Inl{W.lift(M.middle(True{}, center, half, h, T.end(view, False{})), q, y, high)}}

def along_carried.on(+view: M.View, +start: Nat, +half: Nat, +h: Nat, +u: Nat, +v: Nat, +even: Even(view, h), us: W.Steps(half, half, u), vs: W.Steps(half, half, v)) ->
    T.Carried(halves(Nat.add(start, half), half, h, view), Nat.add(start, u), T.at(T.Face{h, view}, half, u, v)):
  (+behind, (+a, (+as, +eu))) = us
  (+left, (+b, (+bs, +ev))) = vs
  +center = Nat.add(start, half)
  +one = C.place(behind, half, a)
  +other = C.place(left, half, b)
  +y = T.at(T.Face{h, view}, half, one, other)
  +z = T.part(view, behind, left, half, h, a, b)
  %A.equal(one, u, eu) : T.Carried(halves(center, half, h, view), Nat.add(start, _), T.at(T.Face{h, view}, half, _, v))
  %A.equal(other, v, ev) : T.Carried(halves(center, half, h, view), Nat.add(start, one), T.at(T.Face{h, view}, half, one, _))
  %Equal.sym(Nat, y, z, A.equal(y, z, C.at_place(view, behind, left, half, h, a, b, as, bs))) : T.Carried(halves(center, half, h, view), Nat.add(start, one), _)
  halves_list(view, behind, center, half, h, Nat.add(start, one), z,
    middle_high(Bool.not(behind), center, half, h, T.end(view, behind), a, Nat.add(start, one), z,
      A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), as, W.off_from(behind, start, half, a, as),
      even_is(half, h, T.end(view, behind), T.side(view, left), T.corner(view, behind, left), a, b, as, bs, even_side(view, h, left, even), even_corner(view, h, behind, left, even))))

def wide_steps(+half: Nat, +body: Nat, +v: Nat, +fits: F.Le(body, half), near: L.Near(v, half, body)) -> W.Steps(half, half, v):
  (one, other) = near
  W.steps(half, half, v, A.le([v, half, body], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}),
    A.le([half, v, body], [A.Hint{G.L{1n}, G.V{1n}, G.A{G.V{0n}, G.V{2n}}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n},
      (F.yes(Nat.is_le(v, Nat.add(half, body)), one), (fits, Unit{})), {==}))

def along_back(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +q: Nat, -y: Nat, +fits: F.Le(body, half),
    held: T.Held(halves(Nat.add(start, half), half, h, view), q, y)) -> T.Place(T.Face{h, view}, start, half, body, q, y):
  match held:
    case Inl{(on, e)}:
      +r = M.middle(False{}, Nat.add(start, half), half, h, T.end(view, True{}))
      W.place_of(view, True{}, True{}, start, half, body, h, q, H.surface(r, q), y, fits, e,
        X.spot_middle(False{}, Nat.add(start, half), half, body, h, T.end(view, True{}), T.side(view, True{}), T.corner(view, True{}, True{}), q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), W.on_yes(r, q, on)))
    case Inr{Inl{(on, e)}}:
      +r = M.middle(True{}, Nat.add(start, half), half, h, T.end(view, False{}))
      W.place_of(view, False{}, True{}, start, half, body, h, q, H.surface(r, q), y, fits, e,
        X.spot_middle(True{}, Nat.add(start, half), half, body, h, T.end(view, False{}), T.side(view, True{}), T.corner(view, False{}, True{}), q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), W.on_yes(r, q, on)))
    case Inr{Inr{no}}:
      Empty.absurd(T.Place(T.Face{h, view}, start, half, body, q, y), no)

def along(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +fits: F.Le(body, half), +even: Even(view, h)) ->
    T.Shape(T.Face{h, view}, halves(Nat.add(start, half), half, h, view), start, half, body):
  (+u => +v => on => near => along_carried.on(view, start, half, h, u, v, even,
      W.steps(half, half, u, A.le([u, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), F.yes(Nat.is_le(u, Nat.add(half, half)), on)),
        wide_steps(half, body, v, fits, near)),
    +q => y => held => along_back(view, start, half, body, h, q, y, fits, held))
