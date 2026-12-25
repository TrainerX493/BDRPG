import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../../highest-support-162/order.bend as O
import ../subject.bend as M
import ../statements.bend as L
import ./algebra.bend as G
import ./numbers.bend as N
import ./line.bend as I
import ./raise.bend as R
import ./tile.bend as T

# The pieces that the model makes for a tile have the shape of its painted floor.

def Between(-low: Nat, -length: Nat, -q: Nat) -> Type:
  Pair(L.AtMost(low, q), L.AtMost(q, Nat.add(low, length)))

def on_pick(c: Bool, -low: Nat, -length: Nat, -f: Nat, -s: Nat, -g: Nat, -t: Nat, -q: Nat, on: Between(low, length, q)) ->
    H.On(Bool.pick(S.Patch, c, S.Rising{low, length, f, s}, S.Falling{low, length, g, t}), q):
  match c:
    case True{}:
      on
    case False{}:
      on

def off_pick(c: Bool, -low: Nat, -length: Nat, -f: Nat, -s: Nat, -g: Nat, -t: Nat, -q: Nat,
    on: H.On(Bool.pick(S.Patch, c, S.Rising{low, length, f, s}, S.Falling{low, length, g, t}), q)) -> Between(low, length, q):
  match c:
    case True{}:
      on
    case False{}:
      on

# ---------------- A ramp along the way ----------------

def halves(+start: Nat, +half: Nat, +h: Nat, +back: Nat, +front: Nat) -> List<&2, S.Patch>:
  [M.back_half(start, half, h, back), M.front_half(start, half, h, front)]

def along_back(+start: Nat, +half: Nat, +h: Nat, +back: Nat, +front: Nat, +u: Nat,
    short: Pair(L.AtMost(u, half), L.AtMost(u, half))) ->
    T.Carried(halves(start, half, h, back, front), Nat.add(start, u), L.line(half, h, back, front, u)):
  (one, other) = short
  Inl{(on_pick(Nat.is_le(back, h), start, half, Nat.mul(Nat.add(h, back), half), Nat.sub(h, back), M.level(half, h), Nat.sub(back, h),
      Nat.add(start, u), (O.le_add(start, u), O.add_left(start, u, half, one))),
    N.same_le(L.line(half, h, back, front, u), H.surface(M.back_half(start, half, h, back), Nat.add(start, u)),
      Equal.sym(Nat, H.surface(M.back_half(start, half, h, back), Nat.add(start, u)), L.line(half, h, back, front, u),
        I.back_half(start, half, h, back, front, u, other))))}

def along_front(+start: Nat, +half: Nat, +h: Nat, +back: Nat, +front: Nat, +e: Nat,
    short: Pair(L.AtMost(e, half), L.AtMost(e, half))) ->
    T.Carried(halves(start, half, h, back, front), Nat.add(Nat.add(start, half), e), L.line(half, h, back, front, Nat.add(half, e))):
  (one, other) = short
  +from = Nat.add(start, half)
  Inr{Inl{(on_pick(Nat.is_le(h, front), from, half, M.level(half, h), Nat.sub(front, h), Nat.mul(Nat.add(h, front), half), Nat.sub(h, front),
      Nat.add(from, e), (O.le_add(from, e), O.add_left(from, e, half, one))),
    N.same_le(L.line(half, h, back, front, Nat.add(half, e)), H.surface(M.front_half(start, half, h, front), Nat.add(from, e)),
      Equal.sym(Nat, H.surface(M.front_half(start, half, h, front), Nat.add(from, e)), L.line(half, h, back, front, Nat.add(half, e)),
        I.front_half(start, half, h, back, front, e, other))))}}

def along_past(+start: Nat, +half: Nat, +h: Nat, +back: Nat, +front: Nat, +u: Nat, +e: Nat,
    gap: Pair({Nat.add(half, e) == u : Nat}, {Nat.add(half, e) == u : Nat}), on: L.AtMost(u, Nat.add(half, half))) ->
    T.Carried(halves(start, half, h, back, front), Nat.add(start, u), L.line(half, h, back, front, u)):
  (one, other) = gap
  %one : T.Carried(halves(start, half, h, back, front), Nat.add(start, _), L.line(half, h, back, front, _))
  %G.add_assoc(start, half, e) : T.Carried(halves(start, half, h, back, front), _, L.line(half, h, back, front, Nat.add(half, e)))
  along_front(start, half, h, back, front, e,
    N.two(Bool, Nat.is_le(e, half), True{}, N.cancel(half, e, half, %Equal.sym(Nat, Nat.add(half, e), u, other) : L.AtMost(_, Nat.add(half, half))
      on)))

def along_carried(+start: Nat, +half: Nat, +h: Nat, +back: Nat, +front: Nat, +u: Nat,
    c: Bool, e: {Nat.is_le(u, half) == c : Bool}, on: L.AtMost(u, Nat.add(half, half))) ->
    T.Carried(halves(start, half, h, back, front), Nat.add(start, u), L.line(half, h, back, front, u)):
  match c:
    case True{}:
      along_back(start, half, h, back, front, u, N.two(Bool, Nat.is_le(u, half), True{}, e))
    case False{}:
      along_past(start, half, h, back, front, u, Nat.sub(u, half),
        N.two(Nat, Nat.add(half, Nat.sub(u, half)), u, N.gap(half, u, O.total(u, half, e))), on)

def place_back.at(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, -q: Nat, -y: Nat, +u: Nat,
    at: {Nat.add(start, u) == q : Nat}, short: Pair(L.AtMost(u, half), L.AtMost(u, half)),
    e: {H.surface(M.back_half(start, half, h, back), Nat.add(start, u)) == y : Nat}) ->
    T.Place(T.Face{True{}, h, back, front}, start, half, body, q, y):
  (one, other) = short
  (u, (half, ((at, O.trans(u, half, Nat.add(half, half), one, O.le_add(half, half))),
    ((O.le_add(half, body), O.le_add(half, body)),
      Equal.trans(Nat, L.line(half, h, back, front, u), H.surface(M.back_half(start, half, h, back), Nat.add(start, u)), y,
        Equal.sym(Nat, H.surface(M.back_half(start, half, h, back), Nat.add(start, u)), L.line(half, h, back, front, u),
          I.back_half(start, half, h, back, front, u, other)), e)))))

# The place `u` on the tile for a place on the back half.
def place_back(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +q: Nat, -y: Nat, +u: Nat,
    gap: Pair({Nat.add(start, u) == q : Nat}, Pair({Nat.add(start, u) == q : Nat}, {Nat.add(start, u) == q : Nat})),
    before: L.AtMost(q, Nat.add(start, half)), e: {H.surface(M.back_half(start, half, h, back), q) == y : Nat}) ->
    T.Place(T.Face{True{}, h, back, front}, start, half, body, q, y):
  (one, (two, three)) = gap
  place_back.at(start, half, body, h, back, front, q, y, u, one,
    N.two(Bool, Nat.is_le(u, half), True{}, N.cancel(start, u, half, %Equal.sym(Nat, Nat.add(start, u), q, two) : L.AtMost(_, Nat.add(start, half))
      before)),
    %Equal.sym(Nat, Nat.add(start, u), q, three) : {H.surface(M.back_half(start, half, h, back), _) == y : Nat}
      e)

def place_front.at(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, -q: Nat, -y: Nat, +u: Nat,
    at: {Nat.add(Nat.add(start, half), u) == q : Nat}, short: Pair(L.AtMost(u, half), L.AtMost(u, half)),
    e: {H.surface(M.front_half(start, half, h, front), Nat.add(Nat.add(start, half), u)) == y : Nat}) ->
    T.Place(T.Face{True{}, h, back, front}, start, half, body, q, y):
  (one, other) = short
  (Nat.add(half, u), (half,
    ((Equal.trans(Nat, Nat.add(start, Nat.add(half, u)), Nat.add(Nat.add(start, half), u), q,
        Equal.sym(Nat, Nat.add(Nat.add(start, half), u), Nat.add(start, Nat.add(half, u)), G.add_assoc(start, half, u)), at),
      O.add_left(half, u, half, one)),
    ((O.le_add(half, body), O.le_add(half, body)),
      Equal.trans(Nat, L.line(half, h, back, front, Nat.add(half, u)), H.surface(M.front_half(start, half, h, front), Nat.add(Nat.add(start, half), u)), y,
        Equal.sym(Nat, H.surface(M.front_half(start, half, h, front), Nat.add(Nat.add(start, half), u)), L.line(half, h, back, front, Nat.add(half, u)),
          I.front_half(start, half, h, back, front, u, other)), e)))))

def place_front(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +q: Nat, -y: Nat, +u: Nat,
    gap: Pair({Nat.add(Nat.add(start, half), u) == q : Nat}, Pair({Nat.add(Nat.add(start, half), u) == q : Nat}, {Nat.add(Nat.add(start, half), u) == q : Nat})),
    before: L.AtMost(q, Nat.add(Nat.add(start, half), half)), e: {H.surface(M.front_half(start, half, h, front), q) == y : Nat}) ->
    T.Place(T.Face{True{}, h, back, front}, start, half, body, q, y):
  (one, (two, three)) = gap
  place_front.at(start, half, body, h, back, front, q, y, u, one,
    N.two(Bool, Nat.is_le(u, half), True{}, N.cancel(Nat.add(start, half), u, half,
      %Equal.sym(Nat, Nat.add(Nat.add(start, half), u), q, two) : L.AtMost(_, Nat.add(Nat.add(start, half), half))
      before)),
    %Equal.sym(Nat, Nat.add(Nat.add(start, half), u), q, three) : {H.surface(M.front_half(start, half, h, front), _) == y : Nat}
      e)

def three(-A: Type, -a: A, -b: A, e: {a == b : A}) -> Pair({a == b : A}, Pair({a == b : A}, {a == b : A})):
  %e : Pair({a == _ : A}, Pair({a == _ : A}, {a == _ : A}))
  ({==}, ({==}, {==}))

def place_back.of(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +q: Nat, -y: Nat,
    on: Between(start, half, q), e: {H.surface(M.back_half(start, half, h, back), q) == y : Nat}) ->
    T.Place(T.Face{True{}, h, back, front}, start, half, body, q, y):
  (after, before) = on
  place_back(start, half, body, h, back, front, q, y, Nat.sub(q, start),
    three(Nat, Nat.add(start, Nat.sub(q, start)), q, N.gap(start, q, after)), before, e)

def place_front.of(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +q: Nat, -y: Nat,
    on: Between(Nat.add(start, half), half, q), e: {H.surface(M.front_half(start, half, h, front), q) == y : Nat}) ->
    T.Place(T.Face{True{}, h, back, front}, start, half, body, q, y):
  (after, before) = on
  place_front(start, half, body, h, back, front, q, y, Nat.sub(q, Nat.add(start, half)),
    three(Nat, Nat.add(Nat.add(start, half), Nat.sub(q, Nat.add(start, half))), q, N.gap(Nat.add(start, half), q, after)), before, e)

def along_place(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +q: Nat, -y: Nat,
    held: T.Held(halves(start, half, h, back, front), q, y)) ->
    T.Place(T.Face{True{}, h, back, front}, start, half, body, q, y):
  match held:
    case Inl{(on, e)}:
      place_back.of(start, half, body, h, back, front, q, y,
        off_pick(Nat.is_le(back, h), start, half, Nat.mul(Nat.add(h, back), half), Nat.sub(h, back), M.level(half, h), Nat.sub(back, h), q, on), e)
    case Inr{Inl{(on, e)}}:
      place_front.of(start, half, body, h, back, front, q, y,
        off_pick(Nat.is_le(h, front), Nat.add(start, half), half, M.level(half, h), Nat.sub(front, h), Nat.mul(Nat.add(h, front), half), Nat.sub(h, front), q, on), e)
    case Inr{Inr{no}}:
      Empty.absurd(T.Place(T.Face{True{}, h, back, front}, start, half, body, q, y), no)

def along(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat) ->
    T.Shape(T.Face{True{}, h, back, front}, halves(start, half, h, back, front), start, half, body):
  (+u => +v => on => near => along_carried(start, half, h, back, front, u, Nat.is_le(u, half), {==}, on),
    +q => y => held => along_place(start, half, body, h, back, front, q, y, held))

# ---------------- A ramp across the way, or no ramp ----------------

def flat(+start: Nat, +half: Nat, y: Nat) -> List<&2, S.Patch>:
  [S.Rising{start, Nat.add(half, half), y, 0n}]

def flat_surface(+y: Nat, +k: Nat) -> {Nat.add(y, Nat.mul(k, 0n)) == y : Nat}:
  %Equal.sym(Nat, Nat.mul(k, 0n), 0n, G.mul_zero(k)) : {Nat.add(y, _) == y : Nat}
  G.add_zero(y)

def across_carried(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +u: Nat, +v: Nat,
    on: L.AtMost(u, Nat.add(half, half)), near: L.Near(v, half, body), fits: L.AtMost(body, half)) ->
    T.Carried(flat(start, half, R.lifted(half, h, back, front, body)), Nat.add(start, u), L.line(half, h, back, front, v)):
  +y = R.lifted(half, h, back, front, body)
  Inl{((O.le_add(start, u), O.add_left(start, u, Nat.add(half, half), on)),
    %Equal.sym(Nat, Nat.add(y, Nat.mul(Nat.sub(Nat.add(start, u), start), 0n)), y, flat_surface(y, Nat.sub(Nat.add(start, u), start))) :
      L.AtMost(L.line(half, h, back, front, v), _)
      R.high(half, body, h, back, front, v, near, fits))}

def across_place.on(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, -q: Nat, -y: Nat, +u: Nat, +v: Nat,
    gap: Pair({Nat.add(start, u) == q : Nat}, {Nat.add(start, u) == q : Nat}), before: L.AtMost(q, Nat.add(start, Nat.add(half, half))),
    near: L.Near(v, half, body), high: {L.line(half, h, back, front, v) == y : Nat}) ->
    T.Place(T.Face{False{}, h, back, front}, start, half, body, q, y):
  (one, other) = gap
  (u, (v, ((one, N.cancel(start, u, Nat.add(half, half), %Equal.sym(Nat, Nat.add(start, u), q, other) :
        L.AtMost(_, Nat.add(start, Nat.add(half, half)))
        before)), (near, high))))

def across_place.at(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +q: Nat, -y: Nat,
    on: Between(start, Nat.add(half, half), q), hit: R.Hit(half, body, h, back, front, R.lifted(half, h, back, front, body)),
    e: {R.lifted(half, h, back, front, body) == y : Nat}) ->
    T.Place(T.Face{False{}, h, back, front}, start, half, body, q, y):
  (after, before) = on
  (v, (near, high)) = hit
  across_place.on(start, half, body, h, back, front, q, y, Nat.sub(q, start), v,
    N.two(Nat, Nat.add(start, Nat.sub(q, start)), q, N.gap(start, q, after)), before, near,
    Equal.trans(Nat, L.line(half, h, back, front, v), R.lifted(half, h, back, front, body), y, high, e))

def across_place(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat, +q: Nat, -y: Nat,
    held: T.Held(flat(start, half, R.lifted(half, h, back, front, body)), q, y), fits: L.AtMost(body, half)) ->
    T.Place(T.Face{False{}, h, back, front}, start, half, body, q, y):
  match held:
    case Inl{(on, e)}:
      across_place.at(start, half, body, h, back, front, q, y, on, R.hit(half, body, h, back, front, fits),
        Equal.trans(Nat, R.lifted(half, h, back, front, body),
          Nat.add(R.lifted(half, h, back, front, body), Nat.mul(Nat.sub(q, start), 0n)), y,
          Equal.sym(Nat, Nat.add(R.lifted(half, h, back, front, body), Nat.mul(Nat.sub(q, start), 0n)), R.lifted(half, h, back, front, body),
            flat_surface(R.lifted(half, h, back, front, body), Nat.sub(q, start))), e))
    case Inr{no}:
      Empty.absurd(T.Place(T.Face{False{}, h, back, front}, start, half, body, q, y), no)

def across(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +back: Nat, +front: Nat,
    fits: Pair(L.AtMost(body, half), L.AtMost(body, half))) ->
    T.Shape(T.Face{False{}, h, back, front}, flat(start, half, R.lifted(half, h, back, front, body)), start, half, body):
  (one, other) = fits
  (+u => +v => on => near => across_carried(start, half, body, h, back, front, u, v, on, near, one),
    +q => y => held => across_place(start, half, body, h, back, front, q, y, held, other))

# ---------------- No ramp ----------------

def level_back(+p: Nat, +r: Nat, +h: Nat) -> {L.line(Nat.add(p, r), h, h, h, p) == M.level(Nat.add(p, r), h) : Nat}:
  Equal.trans(Nat, L.line(Nat.add(p, r), h, h, h, p), Nat.add(Nat.mul(h, Nat.add(Nat.add(p, r), p)), Nat.mul(h, r)), M.level(Nat.add(p, r), h),
    I.line_back(p, r, h, h, h),
    G.same_value([h, p, r],
      G.A{G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.b()}}, G.M{G.a(), G.c()}},
      G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.A{G.b(), G.c()}}}, {==}))

def level_front(+e: Nat, +k: Nat, +h: Nat) -> {L.line(Nat.add(e, k), h, h, h, Nat.add(Nat.add(e, k), e)) == M.level(Nat.add(e, k), h) : Nat}:
  Equal.trans(Nat, L.line(Nat.add(e, k), h, h, h, Nat.add(Nat.add(e, k), e)), Nat.add(Nat.mul(h, Nat.add(Nat.add(e, k), k)), Nat.mul(h, e)), M.level(Nat.add(e, k), h),
    I.line_front(e, k, h, h, h),
    G.same_value([h, e, k],
      G.A{G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.c()}}, G.M{G.a(), G.b()}},
      G.M{G.a(), G.A{G.A{G.b(), G.c()}, G.A{G.b(), G.c()}}}, {==}))

def level_past(+half: Nat, +h: Nat, +p: Nat, +e: Nat, gap: Pair({Nat.add(half, e) == p : Nat}, {Nat.add(half, e) == p : Nat}),
    on: L.AtMost(p, Nat.add(half, half))) -> {L.line(half, h, h, h, p) == M.level(half, h) : Nat}:
  (one, other) = gap
  %one : {L.line(half, h, h, h, _) == M.level(half, h) : Nat}
  %N.gap(e, half, N.cancel(half, e, half, %Equal.sym(Nat, Nat.add(half, e), p, other) : L.AtMost(_, Nat.add(half, half))
      on)) :
    {L.line(_, h, h, h, Nat.add(_, e)) == M.level(_, h) : Nat}
  level_front(e, Nat.sub(half, e), h)

def level_at.on(+half: Nat, +h: Nat, +p: Nat, c: Bool, e: {Nat.is_le(p, half) == c : Bool}, on: L.AtMost(p, Nat.add(half, half))) ->
    {L.line(half, h, h, h, p) == M.level(half, h) : Nat}:
  match c:
    case True{}:
      %N.gap(p, half, e) : {L.line(_, h, h, h, p) == M.level(_, h) : Nat}
      level_back(p, Nat.sub(half, p), h)
    case False{}:
      level_past(half, h, p, Nat.sub(p, half), N.two(Nat, Nat.add(half, Nat.sub(p, half)), p, N.gap(half, p, O.total(p, half, e))), on)

# Without a ramp the floor is level all over the tile.
def level_at(+half: Nat, +h: Nat, +p: Nat, on: L.AtMost(p, Nat.add(half, half))) -> {L.line(half, h, h, h, p) == M.level(half, h) : Nat}:
  level_at.on(half, h, p, Nat.is_le(p, half), {==}, on)

def level_face(along: Bool, +half: Nat, +h: Nat, +u: Nat, +v: Nat, on: L.AtMost(u, Nat.add(half, half)), across: L.AtMost(v, Nat.add(half, half))) ->
    {T.at(T.Face{along, h, h, h}, half, u, v) == M.level(half, h) : Nat}:
  match along:
    case True{}:
      level_at(half, h, u, on)
    case False{}:
      level_at(half, h, v, across)

# The body is narrower than the tile it's centered on.
def across_on(+v: Nat, +half: Nat, +body: Nat, near: L.Near(v, half, body), fits: L.AtMost(body, half)) -> L.AtMost(v, Nat.add(half, half)):
  (one, _) = near
  O.trans(v, Nat.add(half, body), Nat.add(half, half), one, O.add_left(half, body, half, fits))

def level_carried.at(+start: Nat, +half: Nat, +h: Nat, +along: Bool, +u: Nat, +v: Nat,
    on: Pair(L.AtMost(u, Nat.add(half, half)), L.AtMost(u, Nat.add(half, half))), across: L.AtMost(v, Nat.add(half, half))) ->
    T.Carried(flat(start, half, M.level(half, h)), Nat.add(start, u), T.at(T.Face{along, h, h, h}, half, u, v)):
  (one, other) = on
  %Equal.sym(Nat, T.at(T.Face{along, h, h, h}, half, u, v), M.level(half, h), level_face(along, half, h, u, v, one, across)) :
    T.Carried(flat(start, half, M.level(half, h)), Nat.add(start, u), _)
  Inl{((O.le_add(start, u), O.add_left(start, u, Nat.add(half, half), other)), O.le_add(M.level(half, h), Nat.mul(Nat.sub(Nat.add(start, u), start), 0n)))}

def level_place.at(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +along: Bool, -q: Nat, -y: Nat, +u: Nat,
    at: {Nat.add(start, u) == q : Nat}, on: Pair(L.AtMost(u, Nat.add(half, half)), L.AtMost(u, Nat.add(half, half))), e: {M.level(half, h) == y : Nat}) ->
    T.Place(T.Face{along, h, h, h}, start, half, body, q, y):
  (one, other) = on
  (u, (half, ((at, one), ((O.le_add(half, body), O.le_add(half, body)),
    Equal.trans(Nat, T.at(T.Face{along, h, h, h}, half, u, half), M.level(half, h), y, level_face(along, half, h, u, half, other, O.le_add(half, half)), e)))))

def level_place.on(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +along: Bool, -q: Nat, -y: Nat, +u: Nat,
    gap: Pair({Nat.add(start, u) == q : Nat}, {Nat.add(start, u) == q : Nat}), before: L.AtMost(q, Nat.add(start, Nat.add(half, half))),
    e: {M.level(half, h) == y : Nat}) -> T.Place(T.Face{along, h, h, h}, start, half, body, q, y):
  (one, other) = gap
  level_place.at(start, half, body, h, along, q, y, u, one, N.two(Bool, Nat.is_le(u, Nat.add(half, half)), True{},
    N.cancel(start, u, Nat.add(half, half), %Equal.sym(Nat, Nat.add(start, u), q, other) : L.AtMost(_, Nat.add(start, Nat.add(half, half)))
      before)), e)

def level_place(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +along: Bool, +q: Nat, -y: Nat, held: T.Held(flat(start, half, M.level(half, h)), q, y)) ->
    T.Place(T.Face{along, h, h, h}, start, half, body, q, y):
  match held:
    case Inl{((after, before), e)}:
      level_place.on(start, half, body, h, along, q, y, Nat.sub(q, start), N.two(Nat, Nat.add(start, Nat.sub(q, start)), q, N.gap(start, q, after)), before,
        Equal.trans(Nat, M.level(half, h), Nat.add(M.level(half, h), Nat.mul(Nat.sub(q, start), 0n)), y,
          Equal.sym(Nat, Nat.add(M.level(half, h), Nat.mul(Nat.sub(q, start), 0n)), M.level(half, h), flat_surface(M.level(half, h), Nat.sub(q, start))), e))
    case Inr{no}:
      Empty.absurd(T.Place(T.Face{along, h, h, h}, start, half, body, q, y), no)

def level(+start: Nat, +half: Nat, +body: Nat, +h: Nat, +along: Bool, fits: L.AtMost(body, half)) ->
    T.Shape(T.Face{along, h, h, h}, flat(start, half, M.level(half, h)), start, half, body):
  (+u => +v => on => near => level_carried.at(start, half, h, along, u, v, N.two(Bool, Nat.is_le(u, Nat.add(half, half)), True{}, on), across_on(v, half, body, near, fits)),
    +q => y => held => level_place(start, half, body, h, along, q, y, held))
