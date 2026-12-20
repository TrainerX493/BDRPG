import Base
import ./port.bend as P
import ./reference.bend as R
import ./subject.bend as S

# Independent exact Nat geometry. No bit offsets, authored IDs, lookup,
# permissions or implementation results enter this arithmetic bridge.
type AxisClass is Data:
  Same{}
  Dec{}
  Inc{}
  Far{}

type AxisFacts is Data:
  Facts{same: Bool, dec: Bool, inc: Bool, gap0: Bool, gap1: Bool}

type Directions is Data:
  Directions{west: Bool, east: Bool, north: Bool, south: Bool}

def classify(a: Nat, b: Nat) -> AxisClass:
  match a b:
    case 0n 0n:
      Same{}
    case 0n 1n:
      Inc{}
    case 0n 2n+_:
      Far{}
    case 1n 0n:
      Dec{}
    case 2n+_ 0n:
      Far{}
    case 1n+p 1n+q:
      classify(p, q)

def class_facts(c: AxisClass) -> AxisFacts:
  match c:
    case Same{}:
      Facts{True{}, False{}, False{}, True{}, False{}}
    case Dec{}:
      Facts{False{}, True{}, False{}, False{}, True{}}
    case Inc{}:
      Facts{False{}, False{}, True{}, False{}, True{}}
    case Far{}:
      Facts{False{}, False{}, False{}, False{}, False{}}

def facts(+a: Nat, +b: Nat) -> AxisFacts:
  Facts{Nat.is_eq(a, b), Nat.is_eq(a, 1n+b), Nat.is_eq(1n+a, b),
    Nat.is_eq(R.gap(a, b), 0n), Nat.is_eq(R.gap(a, b), 1n)}

def reflect(a: Nat, b: Nat) -> {facts(a, b) == class_facts(classify(a, b)) : AxisFacts}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n:
      {==}
    case 0n 2n+_:
      {==}
    case 1n 0n:
      {==}
    case 2n+_ 0n:
      {==}
    case 1n+p 1n+q:
      reflect(p, q)

def combine(x: AxisFacts, z: AxisFacts) -> Directions:
  Facts{+xe, xw, xr, _, _} = x
  Facts{+ze, zn, zs, _, _} = z
  Directions{Bool.and(xw, ze), Bool.and(xr, ze), Bool.and(xe, zn), Bool.and(xe, zs)}

def distance_fact(x: AxisFacts, z: AxisFacts) -> Bool:
  Facts{_, _, _, x0, x1} = x
  Facts{_, _, _, z0, z1} = z
  Bool.or(Bool.and(x0, z1), Bool.and(x1, z0))

def fold_guards(ds: Directions, +row: P.Entry, tail: List<&2, P.Entry>) -> List<&2, P.Entry>:
  Directions{w, e, n, s} = ds
  S.keep_entry(w, row, S.keep_entry(e, row, S.keep_entry(n, row, S.keep_entry(s, row, tail))))

# The sixteen cases are four abstract axis classes, not a fixture corpus.
# This ensures the row can be emitted once or not at all.
def class_row(x: AxisClass, z: AxisClass, row: P.Entry, tail: List<&2, P.Entry>) ->
    {fold_guards(combine(class_facts(x), class_facts(z)), row, tail) ==
      S.keep_entry(distance_fact(class_facts(x), class_facts(z)), row, tail) :
      List<&2, P.Entry>}:
  match x z:
    case Same{} Same{}:
      {==}
    case Same{} Dec{}:
      {==}
    case Same{} Inc{}:
      {==}
    case Same{} Far{}:
      {==}
    case Dec{} Same{}:
      {==}
    case Dec{} Dec{}:
      {==}
    case Dec{} Inc{}:
      {==}
    case Dec{} Far{}:
      {==}
    case Inc{} Same{}:
      {==}
    case Inc{} Dec{}:
      {==}
    case Inc{} Inc{}:
      {==}
    case Inc{} Far{}:
      {==}
    case Far{} Same{}:
      {==}
    case Far{} Dec{}:
      {==}
    case Far{} Inc{}:
      {==}
    case Far{} Far{}:
      {==}

def all_classes(+ax: Nat, +bx: Nat, +az: Nat, +bz: Nat, row: P.Entry, tail: List<&2, P.Entry>) ->
    {fold_guards(combine(facts(ax, bx), facts(az, bz)), row, tail) ==
      S.keep_entry(distance_fact(facts(ax, bx), facts(az, bz)), row, tail) :
      List<&2, P.Entry>}:
  %Equal.sym(AxisFacts, facts(ax, bx), class_facts(classify(ax, bx)), reflect(ax, bx)) :
    {fold_guards(combine(_, facts(az, bz)), row, tail) ==
      S.keep_entry(distance_fact(_, facts(az, bz)), row, tail) : List<&2, P.Entry>}
  %Equal.sym(AxisFacts, facts(az, bz), class_facts(classify(az, bz)), reflect(az, bz)) :
    {fold_guards(combine(class_facts(classify(ax, bx)), _), row, tail) ==
      S.keep_entry(distance_fact(class_facts(classify(ax, bx)), _), row, tail) : List<&2, P.Entry>}
  class_row(classify(ax, bx), classify(az, bz), row, tail)

def or_false(b: Bool) -> {Bool.or(b, False{}) == b : Bool}:
  match b:
    case False{}:
      {==}
    case True{}:
      {==}

def sum_one(x: Nat, y: Nat) ->
    {Nat.is_eq(Nat.add(x, y), 1n) ==
      Bool.or(Bool.and(Nat.is_eq(x, 0n), Nat.is_eq(y, 1n)),
              Bool.and(Nat.is_eq(x, 1n), Nat.is_eq(y, 0n))) : Bool}:
  match x:
    case 0n:
      Equal.sym(Bool, Bool.or(Nat.is_eq(y, 1n), False{}), Nat.is_eq(y, 1n),
        or_false(Nat.is_eq(y, 1n)))
    case 1n:
      {==}
    case 2n+_:
      {==}

def exact_row(+ax: Nat, +bx: Nat, +az: Nat, +bz: Nat, +row: P.Entry,
    +tail: List<&2, P.Entry>) ->
    {fold_guards(combine(facts(ax, bx), facts(az, bz)), row, tail) ==
      S.keep_entry(Nat.is_eq(Nat.add(R.gap(ax, bx), R.gap(az, bz)), 1n), row, tail) :
      List<&2, P.Entry>}:
  +gx = R.gap(ax, bx)
  +gz = R.gap(az, bz)
  %Equal.sym(Bool, Nat.is_eq(Nat.add(gx, gz), 1n),
      Bool.or(Bool.and(Nat.is_eq(gx, 0n), Nat.is_eq(gz, 1n)),
              Bool.and(Nat.is_eq(gx, 1n), Nat.is_eq(gz, 0n))), sum_one(gx, gz)) :
    {fold_guards(combine(facts(ax, bx), facts(az, bz)), row, tail) ==
      S.keep_entry(_, row, tail) : List<&2, P.Entry>}
  all_classes(ax, bx, az, bz, row, tail)
