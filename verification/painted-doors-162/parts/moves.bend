import Base
import ../../highest-support-162/subject.bend as S
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/parts/facts.bend as F
import ../subject.bend as D
import ./bits.bend as B

# The model sweeps the body along the way in moves: a stop at each place, and a stride from each
# place to the next. All blocks are missed on the whole sweep exactly when each one is.

# The place where a move ends, a stride or a stop.
def last(long: Bool, +g: Nat) -> Nat:
  Bool.pick(Nat, long, 1n+g, g)

# The heights that the feet pass in one move.
def passed(long: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +g: Nat) -> Maybe<&2, P.Lift>:
  match long:
    case True{}:
      M.heights(M.after(one, two, half, body, g), M.before(one, two, half, body, 1n+g))
    case False{}:
      M.heights_at(one, two, half, body, g)

def step(+blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat, +long: Bool, +g: Nat) -> Bool:
  D.move(blocks, M.body_at(start, x_axis, half, g), M.body_at(start, x_axis, half, last(long, g)), body, tall, passed(long, one, two, half, body, g))

# ---------------- One move that isn't free, or every one ----------------

# Some move up to place `n` hits a block.
def Hits(+n: Nat, +blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat) -> Data:
  F.Some(Nat, g => F.Some(Bool, long => F.Both(F.Le(last(long, g), n), F.No(step(blocks, start, x_axis, one, two, half, body, tall, long, g)))))

def later(+n: Nat, +blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat,
    hits: Hits(n, blocks, start, x_axis, one, two, half, body, tall)) -> Hits(1n+n, blocks, start, x_axis, one, two, half, body, tall):
  (+g, (+long, (+on, +no))) = hits
  (g, (long, (B.le_up(last(long, g), n, on), no)))

def hits.on(+k: Nat, +blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat,
    c: F.One(F.No(step(blocks, start, x_axis, one, two, half, body, tall, False{}, 1n+k)), F.One(F.No(step(blocks, start, x_axis, one, two, half, body, tall, True{}, k)),
      F.No(D.sweep(k, blocks, start, x_axis, one, two, half, body, tall)))),
    more: F.No(D.sweep(k, blocks, start, x_axis, one, two, half, body, tall)) -> Hits(k, blocks, start, x_axis, one, two, half, body, tall)) ->
    Hits(1n+k, blocks, start, x_axis, one, two, half, body, tall):
  match c:
    case Inl{+no}:
      (1n+k, (False{}, (B.le_same(1n+k), no)))
    case Inr{Inl{+no}}:
      (k, (True{}, (B.le_same(1n+k), no)))
    case Inr{Inr{no}}:
      later(k, blocks, start, x_axis, one, two, half, body, tall, more(no))

# If the sweep doesn't pass, one of its moves doesn't.
def hits(n: Nat, +blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat,
    no: F.No(D.sweep(n, blocks, start, x_axis, one, two, half, body, tall))) -> Hits(n, blocks, start, x_axis, one, two, half, body, tall):
  match n:
    case 0n:
      +no = no
      (0n, (False{}, (Unit{}, no)))
    case 1n+k:
      +k = k
      hits.on(k, blocks, start, x_axis, one, two, half, body, tall,
        B.no_three(D.stop(blocks, start, x_axis, one, two, half, body, tall, 1n+k), D.stride(blocks, start, x_axis, one, two, half, body, tall, k), D.sweep(k, blocks, start, x_axis, one, two, half, body, tall), no),
        rest => hits(k, blocks, start, x_axis, one, two, half, body, tall, rest))

# If it does, every move on it does.
def free.on(+k: Nat, +blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat, long: Bool, +g: Nat,
    +on: F.Le(last(long, g), 1n+k), c: F.One(F.Le(last(long, g), k), F.No(Nat.is_le(last(long, g), k))),
    all: F.Both(F.Yes(D.stop(blocks, start, x_axis, one, two, half, body, tall, 1n+k)), F.Both(F.Yes(D.stride(blocks, start, x_axis, one, two, half, body, tall, k)), F.Yes(D.sweep(k, blocks, start, x_axis, one, two, half, body, tall)))),
    more: F.Le(last(long, g), k) -> F.Yes(D.sweep(k, blocks, start, x_axis, one, two, half, body, tall)) -> F.Yes(step(blocks, start, x_axis, one, two, half, body, tall, long, g))) ->
    F.Yes(step(blocks, start, x_axis, one, two, half, body, tall, long, g)):
  match long c:
    case long Inl{less}:
      (_, (_, rest)) = all
      more(less, rest)
    case True{} Inr{+no}:
      (_, (stride, _)) = all
      %Equal.sym(Nat, g, k, B.last_one(g, k, on, no)) : F.Yes(step(blocks, start, x_axis, one, two, half, body, tall, True{}, _))
      stride
    case False{} Inr{+no}:
      (stop, _) = all
      %Equal.sym(Nat, g, 1n+k, B.last_one2(g, k, on, no)) : F.Yes(step(blocks, start, x_axis, one, two, half, body, tall, False{}, _))
      stop

def free.none(+blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat, long: Bool, g: Nat,
    +on: F.Le(last(long, g), 0n), all: F.Yes(D.sweep(0n, blocks, start, x_axis, one, two, half, body, tall))) -> F.Yes(step(blocks, start, x_axis, one, two, half, body, tall, long, g)):
  match long g:
    case True{} +g:
      Empty.absurd(F.Yes(step(blocks, start, x_axis, one, two, half, body, tall, True{}, g)), on)
    case False{} 0n:
      all
    case False{} 1n+g:
      +g = g
      Empty.absurd(F.Yes(step(blocks, start, x_axis, one, two, half, body, tall, False{}, 1n+g)), on)

def free(n: Nat, +blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat, +long: Bool, +g: Nat,
    +on: F.Le(last(long, g), n), all: F.Yes(D.sweep(n, blocks, start, x_axis, one, two, half, body, tall))) -> F.Yes(step(blocks, start, x_axis, one, two, half, body, tall, long, g)):
  match n:
    case 0n:
      free.none(blocks, start, x_axis, one, two, half, body, tall, long, g, on, all)
    case 1n+k:
      +k = k
      free.on(k, blocks, start, x_axis, one, two, half, body, tall, long, g, on,
        F.order(last(long, g), k),
        B.three(D.stop(blocks, start, x_axis, one, two, half, body, tall, 1n+k), D.stride(blocks, start, x_axis, one, two, half, body, tall, k), D.sweep(k, blocks, start, x_axis, one, two, half, body, tall), all), less => rest => free(k, blocks, start, x_axis, one, two, half, body, tall, long, g, less, rest))

# ---------------- Two lists of blocks ----------------

def missed_two.put(+block: D.Block, +rest: List<&2, D.Block>, +ys: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +low: Nat, +head: Nat, here: F.Yes(D.misses(block, from, to, body, low, head)),
    both: F.Both(F.Yes(D.misses_all(rest, from, to, body, low, head)), F.Yes(D.misses_all(ys, from, to, body, low, head)))) ->
    F.Both(F.Yes(D.misses_all(block <> rest, from, to, body, low, head)), F.Yes(D.misses_all(ys, from, to, body, low, head))):
  (one, other) = both
  (B.and_yes(D.misses(block, from, to, body, low, head), D.misses_all(rest, from, to, body, low, head), here, one), other)

def missed_two.on(+block: D.Block, +rest: List<&2, D.Block>, +ys: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +low: Nat, +head: Nat,
    both: F.Both(F.Yes(D.misses(block, from, to, body, low, head)), F.Yes(D.misses_all(D.join(rest, ys), from, to, body, low, head))),
    more: F.Yes(D.misses_all(D.join(rest, ys), from, to, body, low, head)) -> F.Both(F.Yes(D.misses_all(rest, from, to, body, low, head)), F.Yes(D.misses_all(ys, from, to, body, low, head)))) ->
    F.Both(F.Yes(D.misses_all(block <> rest, from, to, body, low, head)), F.Yes(D.misses_all(ys, from, to, body, low, head))):
  (here, others) = both
  missed_two.put(block, rest, ys, from, to, body, low, head, here, more(others))

def missed_both.on(+block: D.Block, +rest: List<&2, D.Block>, +ys: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +low: Nat, +head: Nat,
    both: F.Both(F.Yes(D.misses(block, from, to, body, low, head)), F.Yes(D.misses_all(rest, from, to, body, low, head))),
    more: F.Yes(D.misses_all(rest, from, to, body, low, head)) -> F.Yes(D.misses_all(D.join(rest, ys), from, to, body, low, head))) ->
    F.Yes(D.misses_all(D.join(block <> rest, ys), from, to, body, low, head)):
  (here, others) = both
  B.and_yes(D.misses(block, from, to, body, low, head), D.misses_all(D.join(rest, ys), from, to, body, low, head), here, more(others))

def missed_two(xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +low: Nat, +head: Nat, yes: F.Yes(D.misses_all(D.join(xs, ys), from, to, body, low, head))) ->
    F.Both(F.Yes(D.misses_all(xs, from, to, body, low, head)), F.Yes(D.misses_all(ys, from, to, body, low, head))):
  match xs:
    case Nil{}:
      (Unit{}, yes)
    case Con{+block, +rest}:
      missed_two.on(block, rest, ys, from, to, body, low, head, B.and_two(D.misses(block, from, to, body, low, head), D.misses_all(D.join(rest, ys), from, to, body, low, head), yes),
        more => missed_two(rest, ys, from, to, body, low, head, more))

def missed_both(xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +low: Nat, +head: Nat, one: F.Yes(D.misses_all(xs, from, to, body, low, head)),
    other: F.Yes(D.misses_all(ys, from, to, body, low, head))) -> F.Yes(D.misses_all(D.join(xs, ys), from, to, body, low, head)):
  match xs:
    case Nil{}:
      other
    case Con{+block, +rest}:
      missed_both.on(block, rest, ys, from, to, body, low, head, B.and_two(D.misses(block, from, to, body, low, head), D.misses_all(rest, from, to, body, low, head), one),
        more => missed_both(rest, ys, from, to, body, low, head, more, other))

def move_two(+xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +tall: Nat, h: Maybe<&2, P.Lift>, yes: F.Yes(D.move(D.join(xs, ys), from, to, body, tall, h))) ->
    F.Both(F.Yes(D.move(xs, from, to, body, tall, h)), F.Yes(D.move(ys, from, to, body, tall, h))):
  match h:
    case Some{P.Lift{+low, +high}}:
      missed_two(xs, ys, from, to, body, low, Nat.add(high, tall), yes)
    case None{}:
      Empty.absurd(F.Both(F.Yes(D.move(xs, from, to, body, tall, None{})), F.Yes(D.move(ys, from, to, body, tall, None{}))), yes)

def move_both(+xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +tall: Nat, h: Maybe<&2, P.Lift>, one: F.Yes(D.move(xs, from, to, body, tall, h)), other: F.Yes(D.move(ys, from, to, body, tall, h))) ->
    F.Yes(D.move(D.join(xs, ys), from, to, body, tall, h)):
  match h:
    case Some{P.Lift{+low, +high}}:
      missed_both(xs, ys, from, to, body, low, Nat.add(high, tall), one, other)
    case None{}:
      one

def Swept(+n: Nat, +blocks: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat) -> Data:
  F.Yes(D.sweep(n, blocks, start, x_axis, one, two, half, body, tall))

# A hit on both lists together is a hit on one of them.
def both.no(+n: Nat, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat,
    hits: Hits(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall), +a: Swept(n, xs, start, x_axis, one, two, half, body, tall), +b: Swept(n, ys, start, x_axis, one, two, half, body, tall)) -> Empty:
  (+g, (+long, (+on, +no))) = hits
  B.clash(step(D.join(xs, ys), start, x_axis, one, two, half, body, tall, long, g),
    move_both(xs, ys, M.body_at(start, x_axis, half, g), M.body_at(start, x_axis, half, last(long, g)), body, tall, passed(long, one, two, half, body, g),
      free(n, xs, start, x_axis, one, two, half, body, tall, long, g, on, a), free(n, ys, start, x_axis, one, two, half, body, tall, long, g, on, b)), no)

def swept.or(-goal: Bool, c: F.One(F.Yes(goal), F.No(goal)), bad: F.No(goal) -> Empty) -> F.Yes(goal):
  match c:
    case Inl{yes}:
      yes
    case Inr{no}:
      Empty.absurd(F.Yes(goal), bad(no))

def swept_both(+n: Nat, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat,
    +a: Swept(n, xs, start, x_axis, one, two, half, body, tall), +b: Swept(n, ys, start, x_axis, one, two, half, body, tall)) -> Swept(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall):
  +all = D.sweep(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall)
  swept.or(all, F.either(all), no => both.no(n, xs, ys, start, x_axis, one, two, half, body, tall, hits(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall, no), a, b))

def two_steps(+n: Nat, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat, +long: Bool, +g: Nat,
    +on: F.Le(last(long, g), n), +all: Swept(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall)) ->
    F.Both(F.Yes(step(xs, start, x_axis, one, two, half, body, tall, long, g)), F.Yes(step(ys, start, x_axis, one, two, half, body, tall, long, g))):
  move_two(xs, ys, M.body_at(start, x_axis, half, g), M.body_at(start, x_axis, half, last(long, g)), body, tall, passed(long, one, two, half, body, g),
    free(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall, long, g, on, all))

def one.no(+n: Nat, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat,
    hits: Hits(n, xs, start, x_axis, one, two, half, body, tall), +all: Swept(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall)) -> Empty:
  (+g, (+long, (+on, +no))) = hits
  B.clash(step(xs, start, x_axis, one, two, half, body, tall, long, g),
    B.first(F.Yes(step(xs, start, x_axis, one, two, half, body, tall, long, g)), F.Yes(step(ys, start, x_axis, one, two, half, body, tall, long, g)), two_steps(n, xs, ys, start, x_axis, one, two, half, body, tall, long, g, on, all)), no)

def other.no(+n: Nat, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat,
    hits: Hits(n, ys, start, x_axis, one, two, half, body, tall), +all: Swept(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall)) -> Empty:
  (+g, (+long, (+on, +no))) = hits
  B.clash(step(ys, start, x_axis, one, two, half, body, tall, long, g),
    B.second(F.Yes(step(xs, start, x_axis, one, two, half, body, tall, long, g)), F.Yes(step(ys, start, x_axis, one, two, half, body, tall, long, g)), two_steps(n, xs, ys, start, x_axis, one, two, half, body, tall, long, g, on, all)), no)

def swept_two(+n: Nat, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat,
    +all: Swept(n, D.join(xs, ys), start, x_axis, one, two, half, body, tall)) -> F.Both(Swept(n, xs, start, x_axis, one, two, half, body, tall), Swept(n, ys, start, x_axis, one, two, half, body, tall)):
  +a = D.sweep(n, xs, start, x_axis, one, two, half, body, tall)
  +b = D.sweep(n, ys, start, x_axis, one, two, half, body, tall)
  (swept.or(a, F.either(a), no => one.no(n, xs, ys, start, x_axis, one, two, half, body, tall, hits(n, xs, start, x_axis, one, two, half, body, tall, no), all)),
    swept.or(b, F.either(b), no => other.no(n, xs, ys, start, x_axis, one, two, half, body, tall, hits(n, ys, start, x_axis, one, two, half, body, tall, no), all)))
