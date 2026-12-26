import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./at.bend as Q
import ./strip.bend as R
import ./tile.bend as T
import ./spot.bend as C
import ./fan.bend as X
import ./turn.bend as W
import ./plain.bend as E
import ./top.bend as P

# ---------------- A body centered on its tile ----------------

def lifted(+half: Nat, +body: Nat, +h: Nat, +view: M.View) -> Nat:
  Nat.add(M.level(half, h), M.raise(h, view, body))

def lifted_is(+half: Nat, +body: Nat, +h: Nat, +view: M.View) -> F.Same(lifted(half, body, h, view), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(body, P.tallest(view, h)))):
  %P.tallest_is(view, h) : F.Same(lifted(half, body, h, view), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(body, _)))
  R.same_self(lifted(half, body, h, view))

# No place under it is higher.
def under_top(+half: Nat, +body: Nat, +h: Nat, +view: M.View, +behind: Bool, +left: Bool, +a: Nat, +b: Nat, +as: F.Le(a, body), +bs: F.Le(b, body), +fits: F.Le(body, half)) ->
    F.Le(T.part(view, behind, left, half, h, a, b), lifted(half, body, h, view)):
  +m = P.tallest(view, h)
  +end = T.end(view, behind)
  +side = T.side(view, left)
  +corner = T.corner(view, behind, left)
  +y = T.part(view, behind, left, half, h, a, b)
  +top = lifted(half, body, h, view)
  +eq = lifted_is(half, body, h, view)
  F.cases(F.Le(y, top), b, a,
    +ba => A.le([top, y, h, half, body, m, a, b, Nat.sub(a, b), end, corner], [A.Hint{G.L{1n}, G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}, G.V{0n}},
      A.Hint{G.V{5n}, G.V{6n}, G.V{4n}}, A.Hint{G.A{G.V{2n}, G.V{5n}}, G.A{G.V{7n}, G.V{8n}}, G.V{6n}}, A.Hint{G.V{9n}, G.V{6n}, G.A{G.V{7n}, G.V{8n}}},
      A.Hint{G.V{8n}, G.V{9n}, G.A{G.V{2n}, G.V{5n}}}, A.Hint{G.V{7n}, G.V{10n}, G.A{G.A{G.V{2n}, G.V{2n}}, G.V{5n}}},
      A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.M{G.V{2n}, G.A{G.V{6n}, G.V{7n}}}, G.M{G.V{9n}, G.V{7n}}}},
      G.A{G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{9n}, G.V{6n}}}, G.M{G.V{10n}, G.V{7n}}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
      (A.down(top, Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(body, m)), eq), (as,
      (A.up(Nat.add(b, Nat.sub(a, b)), a, Q.gap(b, a, ba)), (A.down(Nat.add(b, Nat.sub(a, b)), a, Q.gap(b, a, ba)),
      (P.end_low(view, h, behind), (P.corner_low(view, h, behind, left), (A.up(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(a, b)), Nat.mul(end, b))),
      Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(end, a)), Nat.mul(corner, b)),
      Q.out(half, h, end, side, corner, a, b, ba, A.trans(a, body, half, as, fits))), Unit{}))))))), {==}),
    +no => A.le([top, y, h, half, body, m, b, a, Nat.sub(b, a), side, corner], [A.Hint{G.L{1n}, G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}, G.V{0n}},
      A.Hint{G.V{5n}, G.V{6n}, G.V{4n}}, A.Hint{G.A{G.V{2n}, G.V{5n}}, G.A{G.V{7n}, G.V{8n}}, G.V{6n}}, A.Hint{G.V{9n}, G.V{6n}, G.A{G.V{7n}, G.V{8n}}},
      A.Hint{G.V{8n}, G.V{9n}, G.A{G.V{2n}, G.V{5n}}}, A.Hint{G.V{7n}, G.V{10n}, G.A{G.A{G.V{2n}, G.V{2n}}, G.V{5n}}},
      A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.M{G.V{2n}, G.A{G.V{6n}, G.V{7n}}}, G.M{G.V{9n}, G.V{7n}}}},
      G.A{G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{9n}, G.V{6n}}}, G.M{G.V{10n}, G.V{7n}}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
      (A.down(top, Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(body, m)), eq), (bs,
      (A.up(Nat.add(a, Nat.sub(b, a)), b, Q.gap(a, b, X.later(b, a, no))), (A.down(Nat.add(a, Nat.sub(b, a)), b, Q.gap(a, b, X.later(b, a, no))),
      (P.side_low(view, h, left), (P.corner_low(view, h, behind, left), (A.up(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(b, a)), Nat.mul(side, a))),
      Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(side, b)), Nat.mul(corner, a)),
      Q.beside(half, h, end, side, corner, a, b, X.later(b, a, no), A.trans(b, body, half, bs, fits))), Unit{}))))))), {==}))

# And some place is that high.
def Top(+half: Nat, +body: Nat, +h: Nat, +view: M.View) -> Data:
  F.Some(Bool, behind => F.Some(Bool, left => F.Some(Nat, a => F.Some(Nat, b => F.Both(F.Le(a, body), F.Both(F.Le(b, body),
    F.Same(T.part(view, behind, left, half, h, a, b), lifted(half, body, h, view))))))))

def top_flat(+half: Nat, +body: Nat, +h: Nat, +view: M.View, +zero: F.Same(P.tallest(view, h), 0n)) -> Top(half, body, h, view):
  +m = P.tallest(view, h)
  +end = T.end(view, True{})
  +side = T.side(view, True{})
  +corner = T.corner(view, True{}, True{})
  +y = T.part(view, True{}, True{}, half, h, 0n, 0n)
  +top = lifted(half, body, h, view)
  (True{}, (True{}, (0n, (0n, (A.le([body], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}), (A.le([body], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}),
    A.same([top, y, h, half, body, m, end, corner], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}},
      A.Even{G.L{0n}, G.V{4n}, G.V{5n}, G.L{0n}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{2n}, G.A{G.L{0n}, G.L{0n}}}, G.M{G.V{6n}, G.L{0n}}}},
      G.A{G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{6n}, G.L{0n}}}, G.M{G.V{7n}, G.L{0n}}}}], G.V{1n}, G.V{0n}, 0n,
      (lifted_is(half, body, h, view), (zero, (Q.out(half, h, end, side, corner, 0n, 0n, Unit{}, A.le([half], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==})),
      Unit{}))), {==})))))))

def no_rise(+x: Nat, +h: Nat, +m: Nat, +e: F.Same(m, Nat.sub(x, h)), +low: F.Le(x, h)) -> F.Same(m, 0n):
  P.same_trans(m, Nat.sub(x, h), 0n, e, C.none_left(x, h, low))

def top_end(+half: Nat, +body: Nat, +h: Nat, +view: M.View, +fits: F.Le(body, half), +behind: Bool, +e: F.Same(P.tallest(view, h), P.rise(view, h, behind))) -> Top(half, body, h, view):
  +m = P.tallest(view, h)
  +end = T.end(view, behind)
  +side = T.side(view, True{})
  +corner = T.corner(view, behind, True{})
  +y = T.part(view, behind, True{}, half, h, body, 0n)
  +top = lifted(half, body, h, view)
  F.cases(Top(half, body, h, view), end, h,
    +low => top_flat(half, body, h, view, no_rise(end, h, m, e, low)),
    +no => (behind, (True{}, (body, (0n, (A.refl(body), (A.le([body], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}),
      A.same([top, y, h, half, body, m, Nat.sub(end, h), end, corner], [A.Even{G.L{0n}, G.L{1n}, G.V{0n},
        G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}}, A.Even{G.L{0n}, G.V{4n}, G.V{5n}, G.V{6n}},
        A.Even{G.L{0n}, G.V{4n}, G.A{G.V{2n}, G.V{6n}}, G.V{7n}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{2n}, G.A{G.V{4n}, G.L{0n}}}, G.M{G.V{7n}, G.L{0n}}}},
        G.A{G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{7n}, G.V{4n}}}, G.M{G.V{8n}, G.L{0n}}}}], G.V{1n}, G.V{0n}, 0n,
        (lifted_is(half, body, h, view), (e, (Q.gap(h, end, X.later(end, h, no)), (Q.out(half, h, end, side, corner, body, 0n,
        A.le([body], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}), fits), Unit{})))), {==}))))))))

def top_side(+half: Nat, +body: Nat, +h: Nat, +view: M.View, +fits: F.Le(body, half), +left: Bool, +e: F.Same(P.tallest(view, h), P.rise_beside(view, h, left))) -> Top(half, body, h, view):
  +m = P.tallest(view, h)
  +end = T.end(view, True{})
  +side = T.side(view, left)
  +corner = T.corner(view, True{}, left)
  +y = T.part(view, True{}, left, half, h, 0n, body)
  +top = lifted(half, body, h, view)
  F.cases(Top(half, body, h, view), side, h,
    +low => top_flat(half, body, h, view, no_rise(side, h, m, e, low)),
    +no => (True{}, (left, (0n, (body, (A.le([body], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}), (A.refl(body),
      A.same([top, y, h, half, body, m, Nat.sub(side, h), side, corner], [A.Even{G.L{0n}, G.L{1n}, G.V{0n},
        G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}}, A.Even{G.L{0n}, G.V{4n}, G.V{5n}, G.V{6n}},
        A.Even{G.L{0n}, G.V{4n}, G.A{G.V{2n}, G.V{6n}}, G.V{7n}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{2n}, G.A{G.V{4n}, G.L{0n}}}, G.M{G.V{7n}, G.L{0n}}}},
        G.A{G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{7n}, G.V{4n}}}, G.M{G.V{8n}, G.L{0n}}}}], G.V{1n}, G.V{0n}, 0n,
        (lifted_is(half, body, h, view), (e, (Q.gap(h, side, X.later(side, h, no)), (Q.beside(half, h, end, side, corner, 0n, body,
        A.le([body], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}), fits), Unit{})))), {==}))))))))

def top_corner(+half: Nat, +body: Nat, +h: Nat, +view: M.View, +fits: F.Le(body, half), +behind: Bool, +left: Bool, +e: F.Same(P.tallest(view, h), P.rise_corner(view, h, behind, left))) -> Top(half, body, h, view):
  +m = P.tallest(view, h)
  +end = T.end(view, behind)
  +side = T.side(view, left)
  +corner = T.corner(view, behind, left)
  +y = T.part(view, behind, left, half, h, body, body)
  +top = lifted(half, body, h, view)
  F.cases(Top(half, body, h, view), corner, Nat.add(h, h),
    +low => top_flat(half, body, h, view, no_rise(corner, Nat.add(h, h), m, e, low)),
    +no => (behind, (left, (body, (body, (A.refl(body), (A.refl(body),
      A.same([top, y, h, half, body, m, Nat.sub(corner, Nat.add(h, h)), corner, end], [A.Even{G.L{0n}, G.L{1n}, G.V{0n},
        G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}}, A.Even{G.L{0n}, G.V{4n}, G.V{5n}, G.V{6n}},
        A.Even{G.L{0n}, G.V{4n}, G.A{G.A{G.V{2n}, G.V{2n}}, G.V{6n}}, G.V{7n}}, A.Even{G.L{1n}, G.L{0n},
        G.A{G.V{1n}, G.A{G.M{G.V{2n}, G.A{G.V{4n}, G.V{4n}}}, G.M{G.V{8n}, G.V{4n}}}}, G.A{G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{8n}, G.V{4n}}},
        G.M{G.V{7n}, G.V{4n}}}}], G.V{1n}, G.V{0n}, 0n, (lifted_is(half, body, h, view),
        (e, (Q.gap(Nat.add(h, h), corner, X.later(corner, Nat.add(h, h), no)), (Q.out(half, h, end, side, corner, body, body, A.refl(body), fits), Unit{})))),
        {==}))))))))

def top.on(+half: Nat, +body: Nat, +h: Nat, +view: M.View, +fits: F.Le(body, half), which: P.Which(view, h, P.tallest(view, h))) -> Top(half, body, h, view):
  match which:
    case Inl{(+behind, +e)}:
      top_end(half, body, h, view, fits, behind, e)
    case Inr{Inl{(+left, +e)}}:
      top_side(half, body, h, view, fits, left, e)
    case Inr{Inr{(+behind, (+left, +e))}}:
      top_corner(half, body, h, view, fits, behind, left, e)

def top(+half: Nat, +body: Nat, +h: Nat, +view: M.View, +fits: F.Le(body, half)) -> Top(half, body, h, view):
  top.on(half, body, h, view, fits, P.which(view, h))

# ---------------- Straight across the way ----------------

# Nothing rises ahead or behind, and the corners are as high as the middle of their side.
def Across(+view: M.View, +h: Nat) -> Data:
  E.Even(M.turned(view), h)

def turned_even(view: M.View, +h: Nat, behind: Bool, even: Across(view, h)) -> F.Same(T.end(view, behind), h):
  match view behind:
    case M.View{_, _, _, _, _, _, _, _} True{}:
      ((one, _), _) = even
      one
    case M.View{_, _, _, _, _, _, _, _} False{}:
      ((_, other), _) = even
      other

def turned_corner(view: M.View, +h: Nat, behind: Bool, left: Bool, even: Across(view, h)) -> F.Same(T.corner(view, behind, left), Nat.add(h, T.side(view, left))):
  match view behind left:
    case M.View{_, _, _, _, _, _, _, _} True{} True{}:
      (_, ((e, _), _)) = even
      e
    case M.View{_, _, _, _, _, _, _, _} False{} True{}:
      (_, ((_, e), _)) = even
      e
    case M.View{_, _, _, _, _, _, _, _} True{} False{}:
      (_, (_, (e, _))) = even
      e
    case M.View{_, _, _, _, _, _, _, _} False{} False{}:
      (_, (_, (_, e))) = even
      e

# Then only the steps across the way matter.
def across_is(+half: Nat, +h: Nat, +view: M.View, +behind: Bool, +left: Bool, +a: Nat, +b: Nat, +as: F.Le(a, half), +bs: F.Le(b, half), +even: Across(view, h)) ->
    F.Same(Nat.add(T.part(view, behind, left, half, h, a, b), Nat.mul(b, h)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(b, T.side(view, left)))):
  +end = T.end(view, behind)
  +side = T.side(view, left)
  +corner = T.corner(view, behind, left)
  +y = T.part(view, behind, left, half, h, a, b)
  +ends = turned_even(view, h, behind, even)
  +corners = turned_corner(view, h, behind, left, even)
  F.cases(F.Same(Nat.add(y, Nat.mul(b, h)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(b, side))), b, a,
    +ba => A.same([h, half, b, side, y, corner, end, a], [A.Even{G.V{2n}, G.L{0n}, G.V{5n}, G.A{G.V{0n}, G.V{3n}}}, A.Even{G.V{7n}, G.V{2n}, G.V{6n}, G.V{0n}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{4n}, G.A{G.M{G.V{0n}, G.A{G.V{7n}, G.V{2n}}}, G.M{G.V{6n}, G.V{2n}}}},
      G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{6n}, G.V{7n}}}, G.M{G.V{5n}, G.V{2n}}}}], G.A{G.V{4n}, G.M{G.V{2n}, G.V{0n}}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, (corners, (ends, (Q.out(half, h, end, side, corner, a, b, ba, as), Unit{}))), {==}),
    +no => A.same([h, half, b, side, y, corner, a], [A.Even{G.V{6n}, G.L{0n}, G.V{5n}, G.A{G.V{0n}, G.V{3n}}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{4n}, G.A{G.M{G.V{0n}, G.A{G.V{2n}, G.V{6n}}}, G.M{G.V{3n}, G.V{6n}}}},
      G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{3n}, G.V{2n}}}, G.M{G.V{5n}, G.V{6n}}}}], G.A{G.V{4n}, G.M{G.V{2n}, G.V{0n}}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, (corners, (Q.beside(half, h, end, side, corner, a, b, X.later(b, a, no), bs), Unit{})), {==}))

def across_low(+half: Nat, +body: Nat, +h: Nat, +view: M.View, +behind: Bool, +left: Bool, +a: Nat, +b: Nat, +as: F.Le(a, half), +bs: F.Le(b, body), +fits: F.Le(body, half), +even: Across(view, h)) ->
    F.Le(T.part(view, behind, left, half, h, a, b), lifted(half, body, h, view)):
  +m = P.tallest(view, h)
  +side = T.side(view, left)
  +y = T.part(view, behind, left, half, h, a, b)
  +top = lifted(half, body, h, view)
  A.le([top, y, h, half, body, m, side, b], [A.Hint{G.L{1n}, G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{4n}, G.V{5n}}}, G.V{0n}},
    A.Hint{G.V{7n}, G.V{6n}, G.A{G.V{2n}, G.V{5n}}}, A.Hint{G.V{5n}, G.V{7n}, G.V{4n}},
    A.Hint{G.L{1n}, G.A{G.V{1n}, G.M{G.V{7n}, G.V{2n}}}, G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{7n}, G.V{6n}}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
    (A.down(top, Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(body, m)), lifted_is(half, body, h, view)),
    (P.side_low(view, h, left), (bs, (A.up(Nat.add(y, Nat.mul(b, h)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(b, side)),
    across_is(half, h, view, behind, left, a, b, as, A.trans(b, body, half, bs, fits), even)), Unit{})))), {==})

# The height of the whole flat piece, and a place across the way with that height.
def flat(+start: Nat, +half: Nat, +y: Nat) -> List<&2, S.Patch>:
  [S.Rising{start, Nat.add(half, half), y, 0n}]

def across_carried.on(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +u: Nat, +v: Nat, +fits: F.Le(body, half), +even: Across(view, h), us: W.Steps(half, half, u), vs: W.Steps(half, body, v)) ->
    T.Carried(flat(start, half, lifted(half, body, h, view)), Nat.add(start, u), T.at(T.Face{h, view}, half, u, v)):
  (+behind, (+a, (+as, +eu))) = us
  (+left, (+b, (+bs, +ev))) = vs
  +top = lifted(half, body, h, view)
  +one = C.place(behind, half, a)
  +other = C.place(left, half, b)
  +y = T.at(T.Face{h, view}, half, one, other)
  +z = T.part(view, behind, left, half, h, a, b)
  %A.equal(one, u, eu) : T.Carried(flat(start, half, top), Nat.add(start, _), T.at(T.Face{h, view}, half, _, v))
  %A.equal(other, v, ev) : T.Carried(flat(start, half, top), Nat.add(start, one), T.at(T.Face{h, view}, half, one, _))
  +q = Nat.add(start, one)
  +far = W.place_on(behind, half, a, as)
  Inl{((F.true(Nat.is_le(start, q), A.le([start, one], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==})),
    F.true(Nat.is_le(q, Nat.add(start, Nat.add(half, half))), A.le([start, half, one], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{1n}, G.V{1n}}}], G.A{G.V{0n}, G.V{2n}},
    G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.L{0n}, (far, Unit{}), {==}))),
    F.true(Nat.is_le(y, Nat.add(top, Nat.mul(Nat.sub(q, start), 0n))),
      A.le([top, Nat.sub(q, start), y, z], [A.Hint{G.L{1n}, G.V{2n}, G.V{3n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.M{G.V{1n}, G.L{0n}}}, 0n,
        G.L{0n}, (A.up(y, z, C.at_place(view, behind, left, half, h, a, b, as, A.trans(b, body, half, bs, fits))),
        (across_low(half, body, h, view, behind, left, a, b, as, bs, fits, even), Unit{})), {==})))}

# A place on the piece, with the steps across the way from the highest point.
def across_back.at(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +q: Nat, +fits: F.Le(body, half), +even: Across(view, h), us: W.Steps(half, half, Nat.sub(q, start)),
    +from: F.Le(start, q), top: Top(half, body, h, view)) -> T.Place(T.Face{h, view}, start, half, body, q, lifted(half, body, h, view)):
  (+behind, (+a, (+as, +eu))) = us
  (+back, (+left, (+c, (+b, (+cs, (+bs, +high)))))) = top
  +u = C.place(behind, half, a)
  +v = C.place(left, half, b)
  +one = T.at(T.Face{h, view}, half, u, v)
  +two = T.part(view, behind, left, half, h, a, b)
  +three = T.part(view, back, left, half, h, c, b)
  +y = lifted(half, body, h, view)
  +side = T.side(view, left)
  +near = A.trans(b, body, half, bs, fits)
  (u, (v, ((A.equal(Nat.add(start, u), q, A.same([q, start, u, Nat.sub(q, start)], [A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{3n}},
    A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.V{3n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, (eu, (Q.gap(start, q, from), Unit{})), {==})),
      F.true(Nat.is_le(u, Nat.add(half, half)), W.place_on(behind, half, a, as))),
    (W.place_near(left, half, body, b, bs, fits),
      A.equal(one, y, A.same([y, one, two, three, b, h, half, side], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{3n}, G.V{0n}},
        A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.M{G.V{4n}, G.V{5n}}}, G.A{G.M{G.V{5n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{4n}, G.V{7n}}}},
        A.Even{G.L{0n}, G.L{1n}, G.A{G.V{3n}, G.M{G.V{4n}, G.V{5n}}}, G.A{G.M{G.V{5n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{4n}, G.V{7n}}}}], G.V{1n}, G.V{0n}, 0n,
        (C.at_place(view, behind, left, half, h, a, b, as, near), (high, (across_is(half, h, view, behind, left, a, b, as, near, even),
        (across_is(half, h, view, back, left, c, b, A.trans(c, body, half, cs, fits), near, even), Unit{})))), {==}))))))

def across_back.on(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +q: Nat, +fits: F.Le(body, half), +even: Across(view, h),
    between: F.Both(F.Le(start, q), F.Le(q, Nat.add(start, Nat.add(half, half))))) -> T.Place(T.Face{h, view}, start, half, body, q, lifted(half, body, h, view)):
  (+from, +to) = between
  +u = Nat.sub(q, start)
  across_back.at(view, start, half, body, h, q, fits, even,
    W.steps(half, half, u, A.le([u, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}),
      A.le([half, u, start, q], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}}], G.V{1n},
      G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n}, (A.up(Nat.add(start, u), q, Q.gap(start, q, from)), (to, Unit{})), {==})),
    from, top(half, body, h, view, fits))

def across_back(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +q: Nat, -y: Nat, +fits: F.Le(body, half), +even: Across(view, h),
    held: T.Held(flat(start, half, lifted(half, body, h, view)), q, y)) -> T.Place(T.Face{h, view}, start, half, body, q, y):
  match held:
    case Inl{(on, e)}:
      +r = {S.Rising{start, Nat.add(half, half), lifted(half, body, h, view), 0n} : S.Patch}
      +top = lifted(half, body, h, view)
      %e : T.Place(T.Face{h, view}, start, half, body, q, _)
      %A.equal(top, Nat.add(top, Nat.mul(Nat.sub(q, start), 0n)), A.same([top, Nat.sub(q, start)], Nil{}, G.V{0n}, G.A{G.V{0n}, G.M{G.V{1n}, G.L{0n}}}, 0n, Unit{},
        {==})) : T.Place(T.Face{h, view}, start, half, body, q, _)
      across_back.on(view, start, half, body, h, q, fits, even, W.on_yes(r, q, on))
    case Inr{no}:
      Empty.absurd(T.Place(T.Face{h, view}, start, half, body, q, y), no)

def across(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +fits: F.Le(body, half), +even: Across(view, h)) ->
    T.Shape(T.Face{h, view}, flat(start, half, lifted(half, body, h, view)), start, half, body):
  (+u => +v => on => near => across_carried.on(view, start, half, body, h, u, v, fits, even,
      W.steps(half, half, u, A.le([u, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), F.yes(Nat.is_le(u, Nat.add(half, half)), on)),
        W.steps_near(half, body, v, near)),
    +q => y => held => across_back(view, start, half, body, h, q, y, fits, even, held))

# ---------------- Any tile ----------------

def pieces.view(view: M.View, cross: Bool, +start: Nat, +half: Nat, +body: Nat, +h: Nat) -> {[M.middle(False{}, Nat.add(start, half), half, h, T.end(view, True{})), M.middle(True{}, Nat.add(start, half), half, h, T.end(view, False{}))] ==
    M.pieces.on(True{}, cross, view, start, half, body, h) : List<&2, S.Patch>}:
  match view cross:
    case M.View{_, _, _, _, _, _, _, _} True{}:
      {==}
    case M.View{_, _, _, _, _, _, _, _} False{}:
      {==}

def shape.on(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +fits: F.Le(body, half), along: Bool, cross: Bool,
    one: F.Yes(along) -> E.Even(view, h), other: F.Yes(cross) -> Across(view, h)) ->
    T.Shape(T.Face{h, view}, M.pieces.on(along, cross, view, start, half, body, h), start, half, body):
  match along cross:
    case True{} True{}:
      %pieces.view(view, True{}, start, half, body, h) : T.Shape(T.Face{h, view}, _, start, half, body)
      E.along(view, start, half, body, h, fits, one(Unit{}))
    case True{} False{}:
      %pieces.view(view, False{}, start, half, body, h) : T.Shape(T.Face{h, view}, _, start, half, body)
      E.along(view, start, half, body, h, fits, one(Unit{}))
    case False{} True{}:
      across(view, start, half, body, h, fits, other(Unit{}))
    case False{} False{}:
      W.shape(view, start, half, body, h, fits)

def shape(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +fits: F.Le(body, half)) ->
    T.Shape(T.Face{h, view}, M.pieces.on(M.straight(h, view), M.straight(h, M.turned(view)), view, start, half, body, h), start, half, body):
  shape.on(view, start, half, body, h, fits, M.straight(h, view), M.straight(h, M.turned(view)), yes => E.even(view, h, yes), yes => E.even(M.turned(view), h, yes))

# A tile without a ramp.
def level_view(+h: Nat) -> M.View:
  +two = Nat.add(h, h)
  M.View{h, h, h, h, two, two, two, two}

def level_even(+h: Nat) -> Across(level_view(h), h):
  +one = R.same_self(h)
  +two = R.same_self(Nat.add(h, h))
  ((one, one), ((two, two), (two, two)))

def level_top(+half: Nat, +body: Nat, +h: Nat) -> F.Same(lifted(half, body, h, level_view(h)), M.level(half, h)):
  +view = level_view(h)
  +two = Nat.add(h, h)
  +x = C.none_left(h, h, A.refl(h))
  +y = C.none_left(two, two, A.refl(two))
  %Equal.sym(Nat, Nat.sub(h, h), 0n, A.equal(Nat.sub(h, h), 0n, x)) : F.Same(Nat.add(M.level(half, h), Nat.mul(body, Nat.max(Nat.max(Nat.max(_, _), Nat.max(_, _)),
    Nat.max(Nat.max(Nat.sub(two, two), Nat.sub(two, two)), Nat.max(Nat.sub(two, two), Nat.sub(two, two)))))), M.level(half, h))
  %Equal.sym(Nat, Nat.sub(two, two), 0n, A.equal(Nat.sub(two, two), 0n, y)) : F.Same(Nat.add(M.level(half, h), Nat.mul(body, Nat.max(0n, Nat.max(Nat.max(_, _), Nat.max(_, _))))), M.level(half, h))
  A.same([M.level(half, h), body], Nil{}, G.A{G.V{0n}, G.M{G.V{1n}, G.L{0n}}}, G.V{0n}, 0n, Unit{}, {==})

def level(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +fits: F.Le(body, half)) ->
    T.Shape(T.Face{h, level_view(h)}, flat(start, half, M.level(half, h)), start, half, body):
  %A.equal(lifted(half, body, h, level_view(h)), M.level(half, h), level_top(half, body, h)) : T.Shape(T.Face{h, level_view(h)}, flat(start, half, _), start, half, body)
  across(level_view(h), start, half, body, h, fits, level_even(h))
