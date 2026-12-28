import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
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

# The model's lines for a tile where ramps turn or cross have the shape of its painted floor.

# ---------------- Between places and steps from the center ----------------

# `u` is `a` steps behind the center or ahead of it, and `a` is at most `most`.
def Steps(+half: Nat, +most: Nat, +u: Nat) -> Data:
  F.Some(Bool, behind => F.Some(Nat, a => F.Both(F.Le(a, most), F.Same(C.place(behind, half, a), u))))

def steps(+half: Nat, +most: Nat, +u: Nat, +low: F.Le(half, Nat.add(u, most)), +high: F.Le(u, Nat.add(half, most))) -> Steps(half, most, u):
  F.cases(Steps(half, most, u), u, half,
    +yes => (True{}, (Nat.sub(half, u),
      (A.le([most, Nat.sub(half, u), u, half], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{2n}, G.V{0n}}}], G.V{1n}, G.V{0n}, 0n,
        G.L{0n}, (A.up(Nat.add(u, Nat.sub(half, u)), half, Q.gap(u, half, yes)), (low, Unit{})), {==}),
       A.same([u, Nat.sub(half, Nat.sub(half, u)), Nat.sub(half, u), half], [A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.V{2n}}, G.V{3n}},
         A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}], G.V{1n}, G.V{0n}, 0n,
         (Q.gap(u, half, yes), (Q.gap(Nat.sub(half, u), half, A.le([half, Nat.sub(half, u), u], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
         G.V{2n}, (A.up(Nat.add(u, Nat.sub(half, u)), half, Q.gap(u, half, yes)), Unit{}), {==})), Unit{})), {==})))),
    +no => (False{}, (Nat.sub(u, half),
      (A.le([most, Nat.sub(u, half), half, u], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{2n}, G.V{0n}}}], G.V{1n}, G.V{0n}, 0n,
        G.L{0n}, (A.up(Nat.add(half, Nat.sub(u, half)), u, Q.gap(half, u, X.later(u, half, no))), (high, Unit{})), {==}),
       A.same([u, half, Nat.sub(u, half)], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n,
         (Q.gap(half, u, X.later(u, half, no)), Unit{}), {==})))))

def place_near(behind: Bool, +half: Nat, +body: Nat, +b: Nat, +bs: F.Le(b, body), +fits: F.Le(body, half)) -> L.Near(C.place(behind, half, b), half, body):
  match behind:
    case True{}:
      +sum = Q.gap(b, half, A.trans(b, body, half, bs, fits))
      +v = Nat.sub(half, b)
      (F.true(Nat.is_le(v, Nat.add(half, body)), A.le([half, body, v, b], [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.V{1n}, G.V{3n}}, (A.up(Nat.add(b, v), half, sum), Unit{}), {==})),
        F.true(Nat.is_le(half, Nat.add(v, body)), A.le([v, body, half, b], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{3n}, G.V{0n}}}, A.Hint{G.L{1n}, G.V{3n}, G.V{1n}}], G.V{2n},
          G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (A.down(Nat.add(b, v), half, sum), (bs, Unit{})), {==})))
    case False{}:
      (F.true(Nat.is_le(Nat.add(half, b), Nat.add(half, body)), A.le([half, body, b], [A.Hint{G.L{1n}, G.V{2n}, G.V{1n}}], G.A{G.V{0n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}},
        0n, G.L{0n}, (bs, Unit{}), {==})),
        F.true(Nat.is_le(half, Nat.add(Nat.add(half, b), body)), A.le([half, b, body], Nil{}, G.V{0n}, G.A{G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, 0n, G.A{G.V{1n}, G.V{2n}},
          Unit{}, {==})))

def place_on(behind: Bool, +half: Nat, +a: Nat, +as: F.Le(a, half)) -> F.Le(C.place(behind, half, a), Nat.add(half, half)):
  match behind:
    case True{}:
      A.le([half, Nat.sub(half, a), a], [A.Hint{G.L{2n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.A{G.V{1n}, G.M{G.L{2n}, G.V{2n}}},
        (A.up(Nat.add(a, Nat.sub(half, a)), half, Q.gap(a, half, as)), Unit{}), {==})
    case False{}:
      A.le([half, a], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.A{G.V{0n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n}, (as, Unit{}), {==})

def off_from(behind: Bool, +start: Nat, +half: Nat, +a: Nat, +as: F.Le(a, half)) ->
    R.Off(Bool.not(behind), Nat.add(start, half), a, Nat.add(start, C.place(behind, half, a))):
  match behind:
    case True{}:
      A.same([start, half, Nat.sub(half, a), a], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{3n}, G.V{2n}}, G.V{1n}}], G.A{G.A{G.V{0n}, G.V{2n}}, G.V{3n}}, G.A{G.V{0n}, G.V{1n}},
        0n, (Q.gap(a, half, as), Unit{}), {==})
    case False{}:
      A.same([start, half, a], Nil{}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, G.A{G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, 0n, Unit{}, {==})

def off_to(behind: Bool, +start: Nat, +half: Nat, +a: Nat, +q: Nat, +as: F.Le(a, half), +off: R.Off(Bool.not(behind), Nat.add(start, half), a, q)) ->
    F.Same(Nat.add(start, C.place(behind, half, a)), q):
  match behind:
    case True{}:
      A.same([q, start, Nat.sub(half, a), a, half], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{3n}, G.V{2n}}, G.V{4n}},
        A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.V{3n}}, G.A{G.V{1n}, G.V{4n}}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, (Q.gap(a, half, as), (off, Unit{})), {==})
    case False{}:
      A.same([q, start, half, a], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.A{G.A{G.V{1n}, G.V{2n}}, G.V{3n}}}], G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}, 0n,
        (off, Unit{}), {==})

# ---------------- From the model's lines to the shape ----------------

def Held(+r: S.Patch, +q: Nat, +y: Nat) -> Type:
  Pair(H.On(r, q), L.AtMost(y, H.surface(r, q)))

def on_true(r: S.Patch, +q: Nat, on: R.HOn(r, q)) -> H.On(r, q):
  match r:
    case S.Rising{+low, +length, _, _}:
      (one, other) = on
      (F.true(Nat.is_le(low, q), one), F.true(Nat.is_le(q, Nat.add(low, length)), other))
    case S.Falling{+low, +length, _, _}:
      (one, other) = on
      (F.true(Nat.is_le(low, q), one), F.true(Nat.is_le(q, Nat.add(low, length)), other))

def on_yes(r: S.Patch, +q: Nat, on: H.On(r, q)) -> R.HOn(r, q):
  match r:
    case S.Rising{+low, +length, _, _}:
      (one, other) = on
      (F.yes(Nat.is_le(low, q), one), F.yes(Nat.is_le(q, Nat.add(low, length)), other))
    case S.Falling{+low, +length, _, _}:
      (one, other) = on
      (F.yes(Nat.is_le(low, q), one), F.yes(Nat.is_le(q, Nat.add(low, length)), other))

def lift(+r: S.Patch, +q: Nat, +y: Nat, high: X.High(r, q, y)) -> Held(r, q, y):
  (on, low) = high
  (on_true(r, q, on), F.true(Nat.is_le(y, H.surface(r, q)), low))

def LinesOf(+view: M.View, +behind: Bool, +left: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +q: Nat, +y: Nat) -> Data:
  X.Lines(Bool.not(behind), center, half, body, h, T.end(view, behind), T.side(view, left), T.corner(view, behind, left), q, y)

# Each quarter's lines are on the list.
def on_list(view: M.View, behind: Bool, left: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +q: Nat, +y: Nat,
    lines: LinesOf(view, behind, left, center, half, body, h, q, y)) -> T.Carried(M.turning(center, half, body, h, view), q, y):
  match view behind left lines:
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} True{} True{} Inl{high}:
      Inl{lift(M.middle(False{}, center, half, h, back), q, y, high)}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} True{} True{} Inr{Inl{high}}:
      Inr{Inr{Inl{lift(M.piece(False{}, center, 0n, body, M.level(half, h), bl, Nat.add(h, h)), q, y, high)}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} True{} True{} Inr{Inr{Inl{high}}}:
      Inr{Inr{Inr{Inl{lift(M.piece(False{}, center, 0n, body, X.inner(half, body, h, left), bl, Nat.add(h, left)), q, y, high)}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} True{} True{} Inr{Inr{Inr{high}}}:
      Inr{Inr{Inr{Inr{Inl{lift(M.piece(False{}, center, body, Nat.sub(half, body), X.outer(half, body, h, bl), back, h), q, y, high)}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} True{} False{} Inl{high}:
      Inl{lift(M.middle(False{}, center, half, h, back), q, y, high)}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} True{} False{} Inr{Inl{high}}:
      Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(False{}, center, 0n, body, M.level(half, h), br, Nat.add(h, h)), q, y, high)}}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} True{} False{} Inr{Inr{Inl{high}}}:
      Inr{Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(False{}, center, 0n, body, X.inner(half, body, h, right), br, Nat.add(h, right)), q, y, high)}}}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} True{} False{} Inr{Inr{Inr{high}}}:
      Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(False{}, center, body, Nat.sub(half, body), X.outer(half, body, h, br), back, h), q, y, high)}}}}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} False{} True{} Inl{high}:
      Inr{Inl{lift(M.middle(True{}, center, half, h, front), q, y, high)}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} False{} True{} Inr{Inl{high}}:
      Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(True{}, center, 0n, body, M.level(half, h), fl, Nat.add(h, h)), q, y, high)}}}}}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} False{} True{} Inr{Inr{Inl{high}}}:
      Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(True{}, center, 0n, body, X.inner(half, body, h, left), fl, Nat.add(h, left)), q, y, high)}}}}}}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} False{} True{} Inr{Inr{Inr{high}}}:
      Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(True{}, center, body, Nat.sub(half, body), X.outer(half, body, h, fl), front, h), q, y, high)}}}}}}}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} False{} False{} Inl{high}:
      Inr{Inl{lift(M.middle(True{}, center, half, h, front), q, y, high)}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} False{} False{} Inr{Inl{high}}:
      Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(True{}, center, 0n, body, M.level(half, h), fr, Nat.add(h, h)), q, y, high)}}}}}}}}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} False{} False{} Inr{Inr{Inl{high}}}:
      Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(True{}, center, 0n, body, X.inner(half, body, h, right), fr, Nat.add(h, right)), q, y, high)}}}}}}}}}}}}}
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} False{} False{} Inr{Inr{Inr{high}}}:
      Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{lift(M.piece(True{}, center, body, Nat.sub(half, body), X.outer(half, body, h, fr), front, h), q, y, high)}}}}}}}}}}}}}}

def carried.at(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +fits: F.Le(body, half), +behind: Bool, +left: Bool, +a: Nat, +b: Nat, +as: F.Le(a, half), +bs: F.Le(b, body)) ->
    T.Carried(M.turning(Nat.add(start, half), half, body, h, view), Nat.add(start, C.place(behind, half, a)), T.at(T.Face{h, view}, half, C.place(behind, half, a), C.place(left, half, b))):
  +center = Nat.add(start, half)
  +q = Nat.add(start, C.place(behind, half, a))
  +y = T.at(T.Face{h, view}, half, C.place(behind, half, a), C.place(left, half, b))
  +z = T.part(view, behind, left, half, h, a, b)
  %Equal.sym(Nat, y, z, A.equal(y, z, C.at_place(view, behind, left, half, h, a, b, as, A.trans(b, body, half, bs, fits)))) :
    T.Carried(M.turning(center, half, body, h, view), q, _)
  on_list(view, behind, left, center, half, body, h, q, z,
    X.carry(Bool.not(behind), center, half, body, h, T.end(view, behind), T.side(view, left), T.corner(view, behind, left), a, b, q,
      A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits, as, bs, off_from(behind, start, half, a, as)))

def carried.on(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +u: Nat, +v: Nat, +fits: F.Le(body, half), us: Steps(half, half, u), vs: Steps(half, body, v)) ->
    T.Carried(M.turning(Nat.add(start, half), half, body, h, view), Nat.add(start, u), T.at(T.Face{h, view}, half, u, v)):
  (+behind, (+a, (+as, +eu))) = us
  (+left, (+b, (+bs, +ev))) = vs
  %A.equal(C.place(behind, half, a), u, eu) : T.Carried(M.turning(Nat.add(start, half), half, body, h, view), Nat.add(start, _), T.at(T.Face{h, view}, half, _, v))
  %A.equal(C.place(left, half, b), v, ev) : T.Carried(M.turning(Nat.add(start, half), half, body, h, view), Nat.add(start, C.place(behind, half, a)), T.at(T.Face{h, view}, half, C.place(behind, half, a), _))
  carried.at(view, start, half, body, h, fits, behind, left, a, b, as, bs)

def steps_near(+half: Nat, +body: Nat, +v: Nat, near: L.Near(v, half, body)) -> Steps(half, body, v):
  (one, other) = near
  steps(half, body, v, F.yes(Nat.is_le(half, Nat.add(v, body)), other), F.yes(Nat.is_le(v, Nat.add(half, body)), one))

def carried(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +u: Nat, +v: Nat, +fits: F.Le(body, half), on: L.AtMost(u, Nat.add(half, half)), near: L.Near(v, half, body)) ->
    T.Carried(M.turning(Nat.add(start, half), half, body, h, view), Nat.add(start, u), T.at(T.Face{h, view}, half, u, v)):
  carried.on(view, start, half, body, h, u, v, fits,
    steps(half, half, u, A.le([u, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), F.yes(Nat.is_le(u, Nat.add(half, half)), on)),
      steps_near(half, body, v, near))

# ---------------- And back ----------------

def place_of(+view: M.View, +behind: Bool, +left: Bool, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +q: Nat, +z: Nat, -y: Nat, +fits: F.Le(body, half), zy: {z == y : Nat},
    spot: X.Spot(Bool.not(behind), Nat.add(start, half), half, body, h, T.end(view, behind), T.side(view, left), T.corner(view, behind, left), q, z)) ->
    T.Place(T.Face{h, view}, start, half, body, q, y):
  (+a, (+b, (+as, (+bs, (+same, +off))))) = spot
  +u = C.place(behind, half, a)
  +v = C.place(left, half, b)
  +one = T.at(T.Face{h, view}, half, u, v)
  +two = T.part(view, behind, left, half, h, a, b)
  %zy : T.Place(T.Face{h, view}, start, half, body, q, _)
  (u, (v, ((A.equal(Nat.add(start, u), q, off_to(behind, start, half, a, q, as, off)), F.true(Nat.is_le(u, Nat.add(half, half)), place_on(behind, half, a, as))),
    (place_near(left, half, body, b, bs, fits),
      A.equal(one, z, A.same([z, one, two], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
        (C.at_place(view, behind, left, half, h, a, b, as, A.trans(b, body, half, bs, fits)), (same, Unit{})), {==}))))))

def back(view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +q: Nat, -y: Nat, +fits: F.Le(body, half),
    held: T.Held(M.turning(Nat.add(start, half), half, body, h, view), q, y)) -> T.Place(T.Face{h, view}, start, half, body, q, y):
  match view held:
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inl{(on, e)}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, True{}, True{}, start, half, body, h, q, H.surface(M.middle(False{}, Nat.add(start, half), half, h, back), q), y, fits, e,
        X.spot_middle(False{}, Nat.add(start, half), half, body, h, back, left, bl, q, A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{},
          {==}), on_yes(M.middle(False{}, Nat.add(start, half), half, h, back), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inl{(on, e)}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, False{}, True{}, start, half, body, h, q, H.surface(M.middle(True{}, Nat.add(start, half), half, h, front), q), y, fits, e,
        X.spot_middle(True{}, Nat.add(start, half), half, body, h, front, left, fl, q, A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{},
          {==}), on_yes(M.middle(True{}, Nat.add(start, half), half, h, front), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inl{(on, e)}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, True{}, True{}, start, half, body, h, q, H.surface(M.piece(False{}, Nat.add(start, half), 0n, body, M.level(half, h), bl, Nat.add(h, h)), q), y, fits, e,
        X.spot_quarter.first(False{}, Nat.add(start, half), half, body, h, back, left, bl, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(False{}, Nat.add(start, half), 0n, body, M.level(half, h), bl, Nat.add(h, h)), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inl{(on, e)}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, True{}, True{}, start, half, body, h, q, H.surface(M.piece(False{}, Nat.add(start, half), 0n, body, X.inner(half, body, h, left), bl, Nat.add(h, left)), q), y, fits, e,
        X.spot_quarter.second(False{}, Nat.add(start, half), half, body, h, back, left, bl, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(False{}, Nat.add(start, half), 0n, body, X.inner(half, body, h, left), bl, Nat.add(h, left)), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, True{}, True{}, start, half, body, h, q, H.surface(M.piece(False{}, Nat.add(start, half), body, Nat.sub(half, body), X.outer(half, body, h, bl), back, h), q), y, fits, e,
        X.spot_quarter.third(False{}, Nat.add(start, half), half, body, h, back, left, bl, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(False{}, Nat.add(start, half), body, Nat.sub(half, body), X.outer(half, body, h, bl), back, h), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, True{}, False{}, start, half, body, h, q, H.surface(M.piece(False{}, Nat.add(start, half), 0n, body, M.level(half, h), br, Nat.add(h, h)), q), y, fits, e,
        X.spot_quarter.first(False{}, Nat.add(start, half), half, body, h, back, right, br, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(False{}, Nat.add(start, half), 0n, body, M.level(half, h), br, Nat.add(h, h)), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, True{}, False{}, start, half, body, h, q, H.surface(M.piece(False{}, Nat.add(start, half), 0n, body, X.inner(half, body, h, right), br, Nat.add(h, right)), q), y, fits, e,
        X.spot_quarter.second(False{}, Nat.add(start, half), half, body, h, back, right, br, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(False{}, Nat.add(start, half), 0n, body, X.inner(half, body, h, right), br, Nat.add(h, right)), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, True{}, False{}, start, half, body, h, q, H.surface(M.piece(False{}, Nat.add(start, half), body, Nat.sub(half, body), X.outer(half, body, h, br), back, h), q), y, fits, e,
        X.spot_quarter.third(False{}, Nat.add(start, half), half, body, h, back, right, br, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(False{}, Nat.add(start, half), body, Nat.sub(half, body), X.outer(half, body, h, br), back, h), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, False{}, True{}, start, half, body, h, q, H.surface(M.piece(True{}, Nat.add(start, half), 0n, body, M.level(half, h), fl, Nat.add(h, h)), q), y, fits, e,
        X.spot_quarter.first(True{}, Nat.add(start, half), half, body, h, front, left, fl, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(True{}, Nat.add(start, half), 0n, body, M.level(half, h), fl, Nat.add(h, h)), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, False{}, True{}, start, half, body, h, q, H.surface(M.piece(True{}, Nat.add(start, half), 0n, body, X.inner(half, body, h, left), fl, Nat.add(h, left)), q), y, fits, e,
        X.spot_quarter.second(True{}, Nat.add(start, half), half, body, h, front, left, fl, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(True{}, Nat.add(start, half), 0n, body, X.inner(half, body, h, left), fl, Nat.add(h, left)), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, False{}, True{}, start, half, body, h, q, H.surface(M.piece(True{}, Nat.add(start, half), body, Nat.sub(half, body), X.outer(half, body, h, fl), front, h), q), y, fits, e,
        X.spot_quarter.third(True{}, Nat.add(start, half), half, body, h, front, left, fl, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(True{}, Nat.add(start, half), body, Nat.sub(half, body), X.outer(half, body, h, fl), front, h), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, False{}, False{}, start, half, body, h, q, H.surface(M.piece(True{}, Nat.add(start, half), 0n, body, M.level(half, h), fr, Nat.add(h, h)), q), y, fits, e,
        X.spot_quarter.first(True{}, Nat.add(start, half), half, body, h, front, right, fr, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(True{}, Nat.add(start, half), 0n, body, M.level(half, h), fr, Nat.add(h, h)), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}}}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, False{}, False{}, start, half, body, h, q, H.surface(M.piece(True{}, Nat.add(start, half), 0n, body, X.inner(half, body, h, right), fr, Nat.add(h, right)), q), y, fits, e,
        X.spot_quarter.second(True{}, Nat.add(start, half), half, body, h, front, right, fr, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(True{}, Nat.add(start, half), 0n, body, X.inner(half, body, h, right), fr, Nat.add(h, right)), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inl{(on, e)}}}}}}}}}}}}}}:
      place_of(M.View{back, front, left, right, bl, br, fl, fr}, False{}, False{}, start, half, body, h, q, H.surface(M.piece(True{}, Nat.add(start, half), body, Nat.sub(half, body), X.outer(half, body, h, fr), front, h), q), y, fits, e,
        X.spot_quarter.third(True{}, Nat.add(start, half), half, body, h, front, right, fr, q,
          A.le([start, half], Nil{}, G.V{1n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{0n}, Unit{}, {==}), fits,
          on_yes(M.piece(True{}, Nat.add(start, half), body, Nat.sub(half, body), X.outer(half, body, h, fr), front, h), q, on)))
    case M.View{+back, +front, +left, +right, +bl, +br, +fl, +fr} Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{Inr{no}}}}}}}}}}}}}}:
      Empty.absurd(T.Place(T.Face{h, M.View{back, front, left, right, bl, br, fl, fr}}, start, half, body, q, y), no)

def shape(+view: M.View, +start: Nat, +half: Nat, +body: Nat, +h: Nat, +fits: F.Le(body, half)) ->
    T.Shape(T.Face{h, view}, M.turning(Nat.add(start, half), half, body, h, view), start, half, body):
  (+u => +v => on => near => carried(view, start, half, body, h, u, v, fits, on, near),
    +q => y => held => back(view, start, half, body, h, q, y, fits, held))
