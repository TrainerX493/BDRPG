import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./at.bend as Q
import ./sides.bend as I
import ./ramps.bend as R
import ./under.bend as U
import ./way.bend as V
import ./walk.bend as K
import ./jump.bend as J
import ./touch.bend as D
import ./ledge.bend as E

# The model's lifts are the lifts of the statements.

# ---------------- The two tiles' own heights ----------------

def scan_only(yes: Bool, +xs: List<&2, S.Patch>, +back: Nat, +front: Nat) -> {S.scan(M.only(yes, xs), back, front) == J.kept(yes, S.scan(xs, back, front)) : Maybe<&2, Nat>}:
  match yes:
    case True{}:
      {==}
    case False{}:
      {==}

def scan_both(+a: Bool, +b: Bool, +xs: List<&2, S.Patch>, +ys: List<&2, S.Patch>, +back: Nat, +front: Nat) ->
    {S.scan(List.append(&2, S.Patch, M.only(a, xs), M.only(b, ys)), back, front) == J.early(a, b, S.scan(xs, back, front), S.scan(ys, back, front)) : Maybe<&2, Nat>}:
  %scan_only(a, xs, back, front) : {S.scan(List.append(&2, S.Patch, M.only(a, xs), M.only(b, ys)), back, front) == S.higher(_, J.kept(b, S.scan(ys, back, front))) : Maybe<&2, Nat>}
  %scan_only(b, ys, back, front) : {S.scan(List.append(&2, S.Patch, M.only(a, xs), M.only(b, ys)), back, front) == S.higher(S.scan(M.only(a, xs), back, front), _) : Maybe<&2, Nat>}
  V.scan_append(M.only(a, xs), M.only(b, ys), back, front)

def tall(+xs: List<&2, S.Patch>, +half: Nat, +body: Nat, +at: Nat) -> Maybe<&2, Nat>:
  M.base(xs, half, body, at)

def heights_are(+xs: List<&2, S.Patch>, +ys: List<&2, S.Patch>, +half: Nat, +body: Nat, +at: Nat) ->
    {M.heights_at(xs, ys, half, body, at) == M.heights(J.before(half, body, at, tall(xs, half, body, at), tall(ys, half, body, at)), J.after(half, body, at, tall(xs, half, body, at), tall(ys, half, body, at))) : Maybe<&2, P.Lift>}:
  +back = Nat.sub(Nat.add(half, at), body)
  +front = Nat.add(back, Nat.add(body, body))
  %scan_both(Nat.is_le(at, Nat.add(half, body)), Nat.is_lt(half, Nat.add(at, body)), xs, ys, back, front) :
    {M.heights_at(xs, ys, half, body, at) == M.heights(_, J.after(half, body, at, tall(xs, half, body, at), tall(ys, half, body, at))) : Maybe<&2, P.Lift>}
  %scan_both(Nat.is_lt(at, Nat.add(half, body)), Nat.is_le(half, Nat.add(at, body)), xs, ys, back, front) :
    {M.heights_at(xs, ys, half, body, at) == M.heights(M.before(xs, ys, half, body, at), _) : Maybe<&2, P.Lift>}
  {==}

# ---------------- One way ----------------

def OnWay(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Maybe<&2, P.Lift>:
  M.real(M.heights_at(V.floors(plan, x_axis, False{}, a, b, half, body), V.floors(plan, x_axis, True{}, a, b, half, body), half, body, g))

def gap_of(+half: Nat, +body: Nat, +fits: F.Le(1n+body, half)) -> F.Same(Nat.add(body, Nat.sub(half, body)), half):
  +le = A.le([half, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{1n}, (fits, Unit{}), {==})
  Q.gap(body, half, le)

def ledge_jump(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), ledge: E.Ledge(plan, x_axis, a, b, half, body, g, low, high)) ->
    J.JumpAt(half, body, g, V.top_height(plan, x_axis, False{}, a, b, half, body, Nat.add(half, g)), V.top_height(plan, x_axis, True{}, a, b, half, body, Nat.add(half, g)), low, high):
  match ledge:
    case Inl{(+at, (+one, (+two, +less)))}:
      Inl{(A.same([half, g, body, Nat.sub(half, body)], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{3n}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.V{3n}}, G.V{0n}}],
        G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, (at, (gap_of(half, body, fits), Unit{})), {==}), (one, (two, less)))}
    case Inr{(+at, (+one, (+two, +less)))}:
      Inr{(at, (one, (two, less)))}

def jump_ledge(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    jump: J.JumpAt(half, body, g, V.top_height(plan, x_axis, False{}, a, b, half, body, Nat.add(half, g)), V.top_height(plan, x_axis, True{}, a, b, half, body, Nat.add(half, g)), low, high)) ->
    E.Ledge(plan, x_axis, a, b, half, body, g, low, high):
  match jump:
    case Inl{(+at, (+one, (+two, +less)))}:
      Inl{(A.same([Nat.sub(half, body), g, body, half], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.V{2n}}, G.V{3n}},
        A.Even{G.L{0n}, G.L{1n}, G.A{G.V{2n}, G.V{0n}}, G.V{3n}}], G.V{1n}, G.V{0n}, 0n, (at, (gap_of(half, body, fits), Unit{})), {==}), (one, (two, less)))}
    case Inr{(+at, (+one, (+two, +less)))}:
      Inr{(at, (one, (two, less)))}

def lifted_at(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: E.Paints(plan, x_axis, a, b),
    ends: E.Ends(plan, x_axis, second, a, b, half, body, g, low, high)) -> L.Lifted(plan, half, body, E.Center(x_axis, a, b, half, g), low, high):
  (+at, (+that, (+this, +less))) = ends
  E.lifted(plan, x_axis, second, a, b, half, body, g, low, high, on, fits,
    %A.equal(D.meet(second, half, body), g, J.back(g, D.meet(second, half, body), at)) : B.Yes(L.touches(half, body, E.Center(x_axis, a, b, half, _), V.tile_spot(x_axis, second, a, b)))
      D.touching(x_axis, second, a, b, half, body, F.true(Nat.is_le(1n+body, half), fits)),
    E.paint_of(plan, x_axis, second, a, b, paints), E.paint_of(plan, x_axis, Bool.not(second), a, b, paints), this, that, less)

def ledge_lifted(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +on: F.Le(g, Nat.add(half, half)), +fits: F.Le(1n+body, half), +paints: E.Paints(plan, x_axis, a, b),
    ledge: E.Ledge(plan, x_axis, a, b, half, body, g, low, high)) -> L.Lifted(plan, half, body, E.Center(x_axis, a, b, half, g), low, high):
  match ledge:
    case Inl{ends}:
      lifted_at(plan, x_axis, True{}, a, b, half, body, g, low, high, on, fits, paints, ends)
    case Inr{ends}:
      lifted_at(plan, x_axis, False{}, a, b, half, body, g, low, high, on, fits, paints, ends)

def Says(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat) -> Type:
  {OnWay(plan, x_axis, a, b, half, body, g) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}

def says_ledge(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    says: Says(plan, x_axis, a, b, half, body, g, low, high)) -> E.Ledge(plan, x_axis, a, b, half, body, g, low, high):
  +one = V.floors(plan, x_axis, False{}, a, b, half, body)
  +two = V.floors(plan, x_axis, True{}, a, b, half, body)
  +ones = V.top_height(plan, x_axis, False{}, a, b, half, body, Nat.add(half, g))
  +twos = V.top_height(plan, x_axis, True{}, a, b, half, body, Nat.add(half, g))
  jump_ledge(plan, x_axis, a, b, half, body, g, low, high, fits,
    J.model_jump(half, body, g, ones, twos, low, high,
      %heights_are(one, two, half, body, g) : {M.real(_) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}
        says))

def ledge_says(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    ledge: E.Ledge(plan, x_axis, a, b, half, body, g, low, high)) -> Says(plan, x_axis, a, b, half, body, g, low, high):
  +one = V.floors(plan, x_axis, False{}, a, b, half, body)
  +two = V.floors(plan, x_axis, True{}, a, b, half, body)
  +ones = V.top_height(plan, x_axis, False{}, a, b, half, body, Nat.add(half, g))
  +twos = V.top_height(plan, x_axis, True{}, a, b, half, body, Nat.add(half, g))
  %Equal.sym(Maybe<&2, P.Lift>, M.heights_at(one, two, half, body, g), M.heights(J.before(half, body, g, ones, twos), J.after(half, body, g, ones, twos)), heights_are(one, two, half, body, g)) :
    {M.real(_) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}
  J.jump_model(half, body, g, ones, twos, low, high, ledge_jump(plan, x_axis, a, b, half, body, g, low, high, fits, ledge))

# ---------------- In all four directions ----------------

def PaintsOf(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Data:
  E.Paints(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead))

def Facts(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat) -> Data:
  F.Both(F.Yes(P.inside(s, ahead)), F.Both(PaintsOf(plan, s, ahead), F.Both(F.Le(gone, Nat.add(half, half)), F.Le(K.past(ahead, half, gone), Nat.add(half, half)))))

def paints.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, both: K.Painted(plan, V.tile_spot(M.along_x(ahead), False{}, K.count(s, ahead), K.line_of(s, ahead)), V.tile_spot(M.along_x(ahead), True{}, K.count(s, ahead), K.line_of(s, ahead)))) ->
    PaintsOf(plan, s, ahead):
  (one, other) = both
  (F.yes(P.painted(plan, V.tile_spot(M.along_x(ahead), False{}, K.count(s, ahead), K.line_of(s, ahead))), one),
    F.yes(P.painted(plan, V.tile_spot(M.along_x(ahead), True{}, K.count(s, ahead), K.line_of(s, ahead))), other))

def paints(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +joined: F.Yes(L.joined(plan, s, ahead))) -> PaintsOf(plan, s, ahead):
  +j = L.joined(plan, s, ahead)
  paints.on(plan, s, ahead, K.painted(plan, s, ahead, (F.true(j, joined), F.true(j, joined))))

def facts(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +joined: F.Yes(L.joined(plan, s, ahead)), +on: F.Le(gone, Nat.add(half, half))) -> Facts(plan, s, ahead, gone, half):
  +w = Nat.add(half, half)
  (F.yes(P.inside(s, ahead), I.inside_of(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined))),
    (paints(plan, s, ahead, joined), (on, F.yes(Nat.is_le(K.past(ahead, half, gone), w), K.past_on(ahead, half, gone, F.true(Nat.is_le(gone, w), on))))))

def there_parts(+a: Bool, +b: Bool, +yes: F.Yes(a && b)) -> F.Both(F.Yes(a), F.Yes(b)):
  (F.yes(a, B.and_left(a, b, F.true(a && b, yes))), F.yes(b, B.and_right(a, b, F.true(a && b, yes))))

def facts_of.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, both: F.Both(F.Yes(L.joined(plan, s, ahead)), F.Le(gone, Nat.add(half, half)))) -> Facts(plan, s, ahead, gone, half):
  (+joined, +on) = both
  facts(plan, s, ahead, gone, half, joined, on)

def Way(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat) -> Bool:
  L.there(plan, s, half, P.Walking{ahead, gone})

def facts_of(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +yes: F.Yes(Way(plan, s, ahead, gone, half))) -> Facts(plan, s, ahead, gone, half):
  facts_of.on(plan, s, ahead, gone, half, there_parts(L.joined(plan, s, ahead), Nat.is_le(gone, Nat.add(half, half)), yes))

def way_lift(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat) -> Maybe<&2, P.Lift>:
  M.real(M.heights_at(M.first(plan, M.ramps(plan), s, ahead, half, body), M.second(plan, M.ramps(plan), s, ahead, half, body), half, body, M.past(ahead, half, gone)))

def way_is(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +inside: F.Yes(P.inside(s, ahead))) ->
    {way_lift(plan, s, ahead, gone, half, body) == OnWay(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone)) : Maybe<&2, P.Lift>}:
  +x = M.along_x(ahead)
  +w = Nat.add(half, half)
  +g = K.past(ahead, half, gone)
  %K.first_is(s, ahead, F.true(P.inside(s, ahead), inside)) :
    {way_lift(plan, s, ahead, gone, half, body) == M.real(M.heights_at(K.tile_at(plan, _, x, 0n, half, body), V.floors(plan, x, True{}, K.count(s, ahead), K.line_of(s, ahead), half, body), half, body, g)) : Maybe<&2, P.Lift>}
  %K.second_is(s, ahead, F.true(P.inside(s, ahead), inside)) :
    {way_lift(plan, s, ahead, gone, half, body) == M.real(M.heights_at(K.tile_at(plan, K.first_spot(s, ahead), x, 0n, half, body), K.tile_at(plan, _, x, w, half, body), half, body, g)) : Maybe<&2, P.Lift>}
  {==}

def Same(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat) -> Type:
  {way_lift(plan, s, ahead, gone, half, body) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}

def LiftedAt(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat) -> Type:
  L.Lifted(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), low, high)

def LedgeAt(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat) -> Data:
  E.Ledge(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone), low, high)

def same_ledge(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), facts: Facts(plan, s, ahead, gone, half),
    same: Same(plan, s, ahead, gone, half, body, low, high)) -> LedgeAt(plan, s, ahead, gone, half, body, low, high):
  (+inside, _) = facts
  says_ledge(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone), low, high, fits,
    %way_is(plan, s, ahead, gone, half, body, inside) : {_ == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}
      same)

def ledge_same(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), facts: Facts(plan, s, ahead, gone, half),
    ledge: LedgeAt(plan, s, ahead, gone, half, body, low, high)) -> Same(plan, s, ahead, gone, half, body, low, high):
  (+inside, _) = facts
  +x = M.along_x(ahead)
  %Equal.sym(Maybe<&2, P.Lift>, way_lift(plan, s, ahead, gone, half, body), OnWay(plan, x, K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone)), way_is(plan, s, ahead, gone, half, body, inside)) :
    {_ == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}
  ledge_says(plan, x, K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone), low, high, fits, ledge)

def ledge_there(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), facts: Facts(plan, s, ahead, gone, half),
    ledge: LedgeAt(plan, s, ahead, gone, half, body, low, high)) -> LiftedAt(plan, s, ahead, gone, half, body, low, high):
  (+inside, (+paints, (+on, +pon))) = facts
  %K.center_is(s, ahead, half, gone, F.true(P.inside(s, ahead), inside), F.true(Nat.is_le(gone, Nat.add(half, half)), on)) : L.Lifted(plan, half, body, _, low, high)
  ledge_lifted(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone), low, high, pon, fits, paints, ledge)

def there_ledge(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half), facts: Facts(plan, s, ahead, gone, half),
    lift: LiftedAt(plan, s, ahead, gone, half, body, low, high)) -> LedgeAt(plan, s, ahead, gone, half, body, low, high):
  (+inside, (+paints, (+on, +pon))) = facts
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +g = K.past(ahead, half, gone)
  E.ends(plan, x, a, b, half, body, g, low, high, pon, fits, paints,
    %Equal.sym(P.Spot, E.Center(x, a, b, half, g), L.center(s, half, P.Walking{ahead, gone}), K.center_is(s, ahead, half, gone, F.true(P.inside(s, ahead), inside), F.true(Nat.is_le(gone, Nat.add(half, half)), on))) :
      L.Lifted(plan, half, body, _, low, high)
      lift)

# ---------------- The answer ----------------

def gone_lift(-goal: Type, -l: Maybe<&2, P.Lift>, +low: Nat, +high: Nat, yes: Bool, no: F.No(yes), e: {Bool.pick(Maybe<&2, P.Lift>, yes, l, None{}) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}) -> goal:
  match yes:
    case True{}:
      Empty.absurd(goal, no)
    case False{}:
      J.no_lift(goal, P.Lift{low, high}, e)

def picked(-l: Maybe<&2, P.Lift>, -m: Maybe<&2, P.Lift>, yes: Bool, is_yes: F.Yes(yes), e: {Bool.pick(Maybe<&2, P.Lift>, yes, l, None{}) == m : Maybe<&2, P.Lift>}) -> {l == m : Maybe<&2, P.Lift>}:
  match yes:
    case True{}:
      e
    case False{}:
      Empty.absurd({l == m : Maybe<&2, P.Lift>}, is_yes)

def unpicked(-l: Maybe<&2, P.Lift>, -m: Maybe<&2, P.Lift>, yes: Bool, is_yes: F.Yes(yes), e: {l == m : Maybe<&2, P.Lift>}) -> {Bool.pick(Maybe<&2, P.Lift>, yes, l, None{}) == m : Maybe<&2, P.Lift>}:
  match yes:
    case True{}:
      e
    case False{}:
      Empty.absurd({None{} == m : Maybe<&2, P.Lift>}, is_yes)

# The model asks the same question first: is there such a place on the way?
def lift_is(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat) ->
    {M.lift(plan, s, ahead, gone, half, body) == Bool.pick(Maybe<&2, P.Lift>, Way(plan, s, ahead, gone, half), way_lift(plan, s, ahead, gone, half, body), None{}) : Maybe<&2, P.Lift>}:
  %R.link(plan, s, ahead) : {M.lift(plan, s, ahead, gone, half, body) == Bool.pick(Maybe<&2, P.Lift>, _ && Nat.is_le(gone, Nat.add(half, half)), way_lift(plan, s, ahead, gone, half, body), None{}) : Maybe<&2, P.Lift>}
  {==}

def lift_to.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    c: F.One(F.Yes(Way(plan, s, ahead, gone, half)), F.No(Way(plan, s, ahead, gone, half))),
    e: {Bool.pick(Maybe<&2, P.Lift>, Way(plan, s, ahead, gone, half), way_lift(plan, s, ahead, gone, half, body), None{}) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}) ->
    L.LiftAt(plan, s, ahead, gone, half, body, P.Lift{low, high}):
  match c:
    case Inl{+yes}:
      +facts = facts_of(plan, s, ahead, gone, half, yes)
      (F.true(Way(plan, s, ahead, gone, half), yes),
        ledge_there(plan, s, ahead, gone, half, body, low, high, fits, facts, same_ledge(plan, s, ahead, gone, half, body, low, high, fits, facts,
          picked(way_lift(plan, s, ahead, gone, half, body), Some{P.Lift{low, high}}, Way(plan, s, ahead, gone, half), yes, e))))
    case Inr{+no}:
      gone_lift(L.LiftAt(plan, s, ahead, gone, half, body, P.Lift{low, high}), way_lift(plan, s, ahead, gone, half, body), low, high, Way(plan, s, ahead, gone, half), no, e)

def lift_to(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    e: {M.lift(plan, s, ahead, gone, half, body) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}) -> L.LiftAt(plan, s, ahead, gone, half, body, P.Lift{low, high}):
  lift_to.on(plan, s, ahead, gone, half, body, low, high, fits, F.either(Way(plan, s, ahead, gone, half)),
    %lift_is(plan, s, ahead, gone, half, body) : {_ == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}
      e)

# The two ends of a lift, as the model sees them.
def ledge_of(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    lift: L.LiftAt(plan, s, ahead, gone, half, body, P.Lift{low, high})) -> F.Both(F.Yes(Way(plan, s, ahead, gone, half)), LedgeAt(plan, s, ahead, gone, half, body, low, high)):
  (there, lifted) = lift
  +yes = F.yes(Way(plan, s, ahead, gone, half), there)
  (yes, there_ledge(plan, s, ahead, gone, half, body, low, high, fits, facts_of(plan, s, ahead, gone, half, yes), lifted))

def lift_from.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    both: F.Both(F.Yes(Way(plan, s, ahead, gone, half)), LedgeAt(plan, s, ahead, gone, half, body, low, high))) -> {M.lift(plan, s, ahead, gone, half, body) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}:
  (+yes, +ledge) = both
  %Equal.sym(Maybe<&2, P.Lift>, M.lift(plan, s, ahead, gone, half, body), Bool.pick(Maybe<&2, P.Lift>, Way(plan, s, ahead, gone, half), way_lift(plan, s, ahead, gone, half, body), None{}),
    lift_is(plan, s, ahead, gone, half, body)) : {_ == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}
  unpicked(way_lift(plan, s, ahead, gone, half, body), Some{P.Lift{low, high}}, Way(plan, s, ahead, gone, half), yes,
    ledge_same(plan, s, ahead, gone, half, body, low, high, fits, facts_of(plan, s, ahead, gone, half, yes), ledge))

def lift_from(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat, +low: Nat, +high: Nat, +fits: F.Le(1n+body, half),
    lift: L.LiftAt(plan, s, ahead, gone, half, body, P.Lift{low, high})) -> {M.lift(plan, s, ahead, gone, half, body) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}:
  lift_from.on(plan, s, ahead, gone, half, body, low, high, fits, ledge_of(plan, s, ahead, gone, half, body, low, high, fits, lift))
