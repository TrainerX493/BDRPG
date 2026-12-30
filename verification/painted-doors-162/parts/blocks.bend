import Base
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/jump.bend as J
import ../../painted-map-162/parts/under.bend as U
import ../subject.bend as D
import ./bits.bend as B

# What it takes for a part of a frame to be in the body's way.

def Six(+a: Bool, +b: Bool, +c: Bool, +d: Bool, +e: Bool, +f: Bool) -> Data:
  F.Both(F.Both(F.Yes(a), F.Yes(b)), F.Both(F.Both(F.Yes(c), F.Yes(d)), F.Both(F.Yes(e), F.Yes(f))))

def six(a: Bool, b: Bool, c: Bool, d: Bool, e: Bool, f: Bool, yes: F.Yes(a && b && c && d && e && f)) -> Six(a, b, c, d, e, f):
  match a b c d e:
    case True{} True{} True{} True{} True{}:
      ((Unit{}, Unit{}), ((Unit{}, Unit{}), (Unit{}, yes)))
    case False{} b c d e:
      Empty.absurd(Six(False{}, b, c, d, e, f), yes)
    case True{} False{} c d e:
      Empty.absurd(Six(True{}, False{}, c, d, e, f), yes)
    case True{} True{} False{} d e:
      Empty.absurd(Six(True{}, True{}, False{}, d, e, f), yes)
    case True{} True{} True{} False{} e:
      Empty.absurd(Six(True{}, True{}, True{}, False{}, e, f), yes)
    case True{} True{} True{} True{} False{}:
      Empty.absurd(Six(True{}, True{}, True{}, True{}, False{}, f), yes)

def all_six(+a: Bool, +b: Bool, +c: Bool, +d: Bool, +e: Bool, +f: Bool, all: Six(a, b, c, d, e, f)) -> F.Yes(a && b && c && d && e && f):
  ((ya, yb), ((yc, yd), (ye, yf))) = all
  B.and_yes(a && b && c && d && e, f, B.and_yes(a && b && c && d, e, B.and_yes(a && b && c, d, B.and_yes(a && b, c, B.and_yes(a, b, ya, yb), yc), yd), ye), yf)

def lt(+a: Nat, +b: Nat, yes: F.Yes(Nat.is_lt(a, b))) -> B.Lt(a, b):
  J.lt(a, b, yes)

def to_lt(+a: Nat, +b: Nat, yes: B.Lt(a, b)) -> F.Yes(Nat.is_lt(a, b)):
  J.to_lt(a, b, yes)

# Two stretches along one line, the block's from `lo` to `hi` and the body's around `c` to `d`,
# share more than an end.
def Share(+lo: Nat, +hi: Nat, +c: Nat, +d: Nat, +body: Nat) -> Data:
  F.Both(B.Lt(lo, Nat.add(d, body)), B.Lt(c, Nat.add(hi, body)))

# The block from `low` to `top` is between the feet and the head.
def Level(+feet: Nat, +head: Nat, +low: Nat, +top: Nat) -> Data:
  F.Both(B.Lt(feet, top), B.Lt(low, head))

def lts(+a: Nat, +b: Nat, +c: Nat, +d: Nat, +e: Nat, +f: Nat, +g: Nat, +h: Nat, +i: Nat, +j: Nat, +k: Nat, +l: Nat,
    all: Six(Nat.is_lt(a, b), Nat.is_lt(c, d), Nat.is_lt(e, f), Nat.is_lt(g, h), Nat.is_lt(i, j), Nat.is_lt(k, l))) ->
    F.Both(F.Both(B.Lt(a, b), B.Lt(c, d)), F.Both(F.Both(B.Lt(e, f), B.Lt(g, h)), F.Both(B.Lt(i, j), B.Lt(k, l)))):
  ((ya, yb), ((yc, yd), (ye, yf))) = all
  ((lt(a, b, ya), lt(c, d, yb)), ((lt(e, f, yc), lt(g, h, yd)), (lt(i, j, ye), lt(k, l, yf))))

def to_lts(+a: Nat, +b: Nat, +c: Nat, +d: Nat, +e: Nat, +f: Nat, +g: Nat, +h: Nat, +i: Nat, +j: Nat, +k: Nat, +l: Nat,
    all: F.Both(F.Both(B.Lt(a, b), B.Lt(c, d)), F.Both(F.Both(B.Lt(e, f), B.Lt(g, h)), F.Both(B.Lt(i, j), B.Lt(k, l))))) ->
    Six(Nat.is_lt(a, b), Nat.is_lt(c, d), Nat.is_lt(e, f), Nat.is_lt(g, h), Nat.is_lt(i, j), Nat.is_lt(k, l)):
  ((ya, yb), ((yc, yd), (ye, yf))) = all
  ((to_lt(a, b, ya), to_lt(c, d, yb)), ((to_lt(e, f, yc), to_lt(g, h, yd)), (to_lt(i, j, ye), to_lt(k, l, yf))))

# A block that isn't missed shares room with the body east to west, north to south and in height.
def hit(+west: Nat, +east: Nat, +north: Nat, +south: Nat, +low: Nat, +top: Nat, +x: Nat, +z: Nat, +u: Nat, +v: Nat, +body: Nat, +feet: Nat, +head: Nat,
    no: F.No(D.misses(D.Block{west, east, north, south, low, top}, P.Spot{x, z}, P.Spot{u, v}, body, feet, head))) ->
    F.Both(Share(west, east, x, u, body), F.Both(Share(north, south, z, v, body), Level(feet, head, low, top))):
  +b1 = Nat.is_lt(west, Nat.add(u, body))
  +b2 = Nat.is_lt(x, Nat.add(east, body))
  +b3 = Nat.is_lt(north, Nat.add(v, body))
  +b4 = Nat.is_lt(z, Nat.add(south, body))
  +b5 = Nat.is_lt(feet, top)
  +b6 = Nat.is_lt(low, head)
  lts(west, Nat.add(u, body), x, Nat.add(east, body), north, Nat.add(v, body), z, Nat.add(south, body), feet, top, low, head,
    six(b1, b2, b3, b4, b5, b6, B.not_not(b1 && b2 && b3 && b4 && b5 && b6, no)))

def missed(+west: Nat, +east: Nat, +north: Nat, +south: Nat, +low: Nat, +top: Nat, +x: Nat, +z: Nat, +u: Nat, +v: Nat, +body: Nat, +feet: Nat, +head: Nat,
    yes: F.Yes(D.misses(D.Block{west, east, north, south, low, top}, P.Spot{x, z}, P.Spot{u, v}, body, feet, head)),
    all: F.Both(Share(west, east, x, u, body), F.Both(Share(north, south, z, v, body), Level(feet, head, low, top)))) -> Empty:
  +b1 = Nat.is_lt(west, Nat.add(u, body))
  +b2 = Nat.is_lt(x, Nat.add(east, body))
  +b3 = Nat.is_lt(north, Nat.add(v, body))
  +b4 = Nat.is_lt(z, Nat.add(south, body))
  +b5 = Nat.is_lt(feet, top)
  +b6 = Nat.is_lt(low, head)
  +b = b1 && b2 && b3 && b4 && b5 && b6
  B.clash(Bool.not(b), yes, B.no_not(b, all_six(b1, b2, b3, b4, b5, b6, to_lts(west, Nat.add(u, body), x, Nat.add(east, body), north, Nat.add(v, body), z, Nat.add(south, body), feet, top, low, head, all))))

# ---------------- One section of a frame ----------------

# The section stands at `x`, `z` and goes south from there, or else east. The body moves from `c`
# to `d` along x, with its middle at `m`, or else along z.
def Flat(x_axis: Bool, south: Bool, +x: Nat, +z: Nat, +thick: Nat, +from: Nat, +to: Nat, +c: Nat, +d: Nat, +m: Nat, +body: Nat) -> Data:
  match x_axis south:
    case True{} True{}:
      F.Both(Share(Nat.sub(x, thick), Nat.add(x, thick), c, d, body), Share(Nat.add(z, from), Nat.add(z, to), m, m, body))
    case False{} False{}:
      F.Both(Share(Nat.sub(z, thick), Nat.add(z, thick), c, d, body), Share(Nat.add(x, from), Nat.add(x, to), m, m, body))
    case True{} False{}:
      F.Both(Share(Nat.add(x, from), Nat.add(x, to), c, d, body), Share(Nat.sub(z, thick), Nat.add(z, thick), m, m, body))
    case False{} True{}:
      F.Both(Share(Nat.add(z, from), Nat.add(z, to), c, d, body), Share(Nat.sub(x, thick), Nat.add(x, thick), m, m, body))

def turned(-a: Data, -b: Data, -c: Data, all: F.Both(a, F.Both(b, c))) -> F.Both(b, F.Both(a, c)):
  (one, (two, more)) = all
  (two, (one, more))

def grouped(-a: Data, -b: Data, -c: Data, all: F.Both(a, F.Both(b, c))) -> F.Both(F.Both(a, b), c):
  (one, (two, more)) = all
  ((one, two), more)

def spread(-a: Data, -b: Data, -c: Data, all: F.Both(F.Both(a, b), c)) -> F.Both(a, F.Both(b, c)):
  ((one, two), more) = all
  (one, (two, more))

def Section(x_axis: Bool, south: Bool, +x: Nat, +z: Nat, +thick: Nat, +from: Nat, +to: Nat, +low: Nat, +top: Nat, +c: Nat, +d: Nat, +m: Nat, +body: Nat, +feet: Nat, +head: Nat) -> Data:
  F.Both(Flat(x_axis, south, x, z, thick, from, to, c, d, m, body), Level(feet, head, low, top))

# A list of one block, or of none.
def Kept(+b: Bool, +block: D.Block) -> List<&2, D.Block>:
  Bool.pick(List<&2, D.Block>, b, [block], Nil{})

def last_no(b: Bool, no: F.No(b && True{})) -> F.No(b):
  match b:
    case True{}:
      no
    case False{}:
      Unit{}

def first_yes(b: Bool, yes: F.Yes(b && True{})) -> F.Yes(b):
  match b:
    case True{}:
      Unit{}
    case False{}:
      yes

def kept_hit(b: Bool, +block: D.Block, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat, no: F.No(D.misses_all(Kept(b, block), from, to, body, feet, head))) ->
    F.Both(F.Yes(b), F.No(D.misses(block, from, to, body, feet, head))):
  match b:
    case True{}:
      (Unit{}, last_no(D.misses(block, from, to, body, feet, head), no))
    case False{}:
      Empty.absurd(F.Both(F.Yes(False{}), F.No(D.misses(block, from, to, body, feet, head))), no)

def kept_missed(b: Bool, +block: D.Block, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat, there: F.Yes(b), yes: F.Yes(D.misses_all(Kept(b, block), from, to, body, feet, head))) ->
    F.Yes(D.misses(block, from, to, body, feet, head)):
  match b:
    case True{}:
      first_yes(D.misses(block, from, to, body, feet, head), yes)
    case False{}:
      Empty.absurd(F.Yes(D.misses(block, from, to, body, feet, head)), there)

def with_less(+low: Nat, +top: Nat, -a: Data, -b: Data, both: F.Both(F.Yes(Nat.is_lt(low, top)), a), f: a -> b) -> F.Both(B.Lt(low, top), b):
  (less, one) = both
  (lt(low, top, less), f(one))

# A section that isn't missed is there and shares room with the body.
def section_hit(x_axis: Bool, south: Bool, +x: Nat, +z: Nat, +thick: Nat, +from: Nat, +to: Nat, +low: Nat, +top: Nat, +c: Nat, +d: Nat, +m: Nat, +body: Nat, +feet: Nat, +head: Nat,
    no: F.No(D.misses_all(D.section(south, P.Spot{x, z}, thick, from, to, low, top), U.spot(x_axis, c, m), U.spot(x_axis, d, m), body, feet, head))) ->
    F.Both(B.Lt(low, top), Section(x_axis, south, x, z, thick, from, to, low, top, c, d, m, body, feet, head)):
  match x_axis south:
    case True{} True{}:
      +w = Nat.sub(x, thick)
      +e = Nat.add(x, thick)
      +n = Nat.add(z, from)
      +s = Nat.add(z, to)
      +block = {D.Block{w, e, n, s, low, top} : D.Block}
      with_less(low, top, F.No(D.misses(block, P.Spot{c, m}, P.Spot{d, m}, body, feet, head)), Section(True{}, True{}, x, z, thick, from, to, low, top, c, d, m, body, feet, head),
        kept_hit(Nat.is_lt(low, top), block, P.Spot{c, m}, P.Spot{d, m}, body, feet, head, no),
        no => grouped(Share(w, e, c, d, body), Share(n, s, m, m, body), Level(feet, head, low, top), hit(w, e, n, s, low, top, c, m, d, m, body, feet, head, no)))
    case True{} False{}:
      +w = Nat.add(x, from)
      +e = Nat.add(x, to)
      +n = Nat.sub(z, thick)
      +s = Nat.add(z, thick)
      +block = {D.Block{w, e, n, s, low, top} : D.Block}
      with_less(low, top, F.No(D.misses(block, P.Spot{c, m}, P.Spot{d, m}, body, feet, head)), Section(True{}, False{}, x, z, thick, from, to, low, top, c, d, m, body, feet, head),
        kept_hit(Nat.is_lt(low, top), block, P.Spot{c, m}, P.Spot{d, m}, body, feet, head, no),
        no => grouped(Share(w, e, c, d, body), Share(n, s, m, m, body), Level(feet, head, low, top), hit(w, e, n, s, low, top, c, m, d, m, body, feet, head, no)))
    case False{} True{}:
      +w = Nat.sub(x, thick)
      +e = Nat.add(x, thick)
      +n = Nat.add(z, from)
      +s = Nat.add(z, to)
      +block = {D.Block{w, e, n, s, low, top} : D.Block}
      with_less(low, top, F.No(D.misses(block, P.Spot{m, c}, P.Spot{m, d}, body, feet, head)), Section(False{}, True{}, x, z, thick, from, to, low, top, c, d, m, body, feet, head),
        kept_hit(Nat.is_lt(low, top), block, P.Spot{m, c}, P.Spot{m, d}, body, feet, head, no),
        no => grouped(Share(n, s, c, d, body), Share(w, e, m, m, body), Level(feet, head, low, top),
          turned(Share(w, e, m, m, body), Share(n, s, c, d, body), Level(feet, head, low, top), hit(w, e, n, s, low, top, m, c, m, d, body, feet, head, no))))
    case False{} False{}:
      +w = Nat.add(x, from)
      +e = Nat.add(x, to)
      +n = Nat.sub(z, thick)
      +s = Nat.add(z, thick)
      +block = {D.Block{w, e, n, s, low, top} : D.Block}
      with_less(low, top, F.No(D.misses(block, P.Spot{m, c}, P.Spot{m, d}, body, feet, head)), Section(False{}, False{}, x, z, thick, from, to, low, top, c, d, m, body, feet, head),
        kept_hit(Nat.is_lt(low, top), block, P.Spot{m, c}, P.Spot{m, d}, body, feet, head, no),
        no => grouped(Share(n, s, c, d, body), Share(w, e, m, m, body), Level(feet, head, low, top),
          turned(Share(w, e, m, m, body), Share(n, s, c, d, body), Level(feet, head, low, top), hit(w, e, n, s, low, top, m, c, m, d, body, feet, head, no))))

# One across the way that is there and shares room isn't missed.
def section_met(x_axis: Bool, +x: Nat, +z: Nat, +thick: Nat, +from: Nat, +to: Nat, +low: Nat, +top: Nat, +c: Nat, +d: Nat, +m: Nat, +body: Nat, +feet: Nat, +head: Nat, +less: B.Lt(low, top),
    yes: F.Yes(D.misses_all(D.section(x_axis, P.Spot{x, z}, thick, from, to, low, top), U.spot(x_axis, c, m), U.spot(x_axis, d, m), body, feet, head)),
    all: Section(x_axis, x_axis, x, z, thick, from, to, low, top, c, d, m, body, feet, head)) -> Empty:
  match x_axis:
    case True{}:
      +w = Nat.sub(x, thick)
      +e = Nat.add(x, thick)
      +n = Nat.add(z, from)
      +s = Nat.add(z, to)
      missed(w, e, n, s, low, top, c, m, d, m, body, feet, head,
        kept_missed(Nat.is_lt(low, top), D.Block{w, e, n, s, low, top}, P.Spot{c, m}, P.Spot{d, m}, body, feet, head, to_lt(low, top, less), yes),
        spread(Share(w, e, c, d, body), Share(n, s, m, m, body), Level(feet, head, low, top), all))
    case False{}:
      +w = Nat.add(x, from)
      +e = Nat.add(x, to)
      +n = Nat.sub(z, thick)
      +s = Nat.add(z, thick)
      missed(w, e, n, s, low, top, m, c, m, d, body, feet, head,
        kept_missed(Nat.is_lt(low, top), D.Block{w, e, n, s, low, top}, P.Spot{m, c}, P.Spot{m, d}, body, feet, head, to_lt(low, top, less), yes),
        turned(Share(n, s, c, d, body), Share(w, e, m, m, body), Level(feet, head, low, top), spread(Share(n, s, c, d, body), Share(w, e, m, m, body), Level(feet, head, low, top), all)))
