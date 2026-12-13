import Base
import ./connections.bend as C
import ./plan_spec.bend as S
import ./plan_law.bend as L
import ./plan_floors.bend as F
import ./plan_portals.bend as P
import ./plan_marks.bend as M
import ./plan_crossing.bend as X

def append(xs: List<&2, C.Connection>, ys: List<&2, C.Connection>) -> List<&2, C.Connection>:
  List.append(&2, C.Connection, xs, ys)

def associate(xs: List<&2, C.Connection>, -ys: List<&2, C.Connection>, -tail: List<&2, C.Connection>) ->
    {append(append(xs, ys), tail) == append(xs, append(ys, tail)) : List<&2, C.Connection>}:
  match xs:
    case Nil{}:
      {==}
    case Con{h, t}:
      %associate(t, ys, tail) : {h <> append(append(t, ys), tail) == h <> _ : List<&2, C.Connection>}
      {==}

def prepend(pass: Maybe<&2, C.Crossing>, -a: C.Floor, -b: C.Floor,
    -after: List<&2, C.Connection>, -tail: List<&2, C.Connection>) ->
    {append(C.put_step(a, b, pass, after), tail) ==
      S.prepend(C.Floor.id(a), C.Floor.id(b), pass, append(after, tail)) : List<&2, C.Connection>}:
  match pass:
    case None{}:
      {==}
    case Some{_}:
      {==}

# Keep the accumulator arbitrary: rows precede later rows, and all portal records come last.
def row(+m: C.Plan, +a: C.Floor, bs: List<&2, C.Floor>, +tail: List<&2, C.Connection>) ->
    {append(C.steps_from(m, a, bs), tail) ==
      S.row(C.Plan.reach(m), X.marks(m), a, bs, tail) : List<&2, C.Connection>}:
  match bs:
    case Nil{}:
      {==}
    case Con{+b, +t}:
      -lhs = append(C.steps_from(m, a, b <> t), tail)
      -pass = S.between(C.Plan.reach(m), X.marks(m), S.site(a), S.site(b))
      -after = S.row(C.Plan.reach(m), X.marks(m), a, t, tail)
      %F.id(a) : {lhs == S.prepend(_, S.id(b), pass, after) : List<&2, C.Connection>}
      %F.id(b) : {lhs == S.prepend(C.Floor.id(a), _, pass, after) : List<&2, C.Connection>}
      %X.crossing(m, a, b) : {lhs == S.prepend(C.Floor.id(a), C.Floor.id(b), _, after) : List<&2, C.Connection>}
      %row(m, a, t, tail) : {lhs == S.prepend(C.Floor.id(a), C.Floor.id(b), C.crossing(m, a, b), _) :
        List<&2, C.Connection>}
      prepend(C.crossing(m, a, b), a, b, C.steps_from(m, a, t), tail)

def pairs(+m: C.Plan, as: List<&2, C.Floor>, +tail: List<&2, C.Connection>) ->
    {append(C.steps(m, as), tail) ==
      S.pairs(C.Plan.reach(m), X.marks(m), as, C.Plan.floors(m), tail) : List<&2, C.Connection>}:
  match as:
    case Nil{}:
      {==}
    case Con{+a, +t}:
      -lhs = append(C.steps(m, a <> t), tail)
      %pairs(m, t, tail) : {lhs == S.row(C.Plan.reach(m), X.marks(m), a, C.Plan.floors(m), _) : List<&2, C.Connection>}
      %row(m, a, C.Plan.floors(m), append(C.steps(m, t), tail)) : {lhs == _ : List<&2, C.Connection>}
      associate(C.steps_from(m, a, C.Plan.floors(m)), C.steps(m, t), tail)

def result(-m: C.Plan, ok: Bool) ->
    {L.result(m, ok) == P.output(ok, C.connections(m)) : Maybe<&2, List<&2, C.Connection>>}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def combine(r: Nat, +fs: List<&2, C.Floor>, marks: Maybe<&2, List<&2, S.Mark>>,
    links: Maybe<&2, List<&2, C.Connection>>) -> Maybe<&2, List<&2, C.Connection>>:
  do Maybe<&2, List<&2, C.Connection>>:
    ms : List<&2, S.Mark> <- marks
    tail : List<&2, C.Connection> <- links
    return S.pairs(r, ms, fs, fs, tail)

def checks(edges: Bool, portals: Bool, -r: Nat, -fs: List<&2, C.Floor>,
    -ms: List<&2, S.Mark>, -tail: List<&2, C.Connection>) ->
    {P.output(Bool.and(edges, portals), S.pairs(r, ms, fs, fs, tail)) ==
      combine(r, fs, M.output(edges, ms), P.output(portals, tail)) : Maybe<&2, List<&2, C.Connection>>}:
  match edges portals:
    case False{} _:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

def checked(+r: Nat, +fs: List<&2, C.Floor>, +bs: List<&2, C.Boundary>, +js: List<&2, C.Jump>, ok: Bool) ->
    {L.result(C.Plan{r, fs, bs, js}, Bool.and(ok, Bool.and(C.boundaries_ok(fs, bs), C.jumps_ok(fs, js)))) ==
      S.checked(r, fs, bs, js, ok) : Maybe<&2, List<&2, C.Connection>>}:
  match ok:
    case False{}:
      {==}
    case True{}:
      +edges = C.boundaries_ok(fs, bs)
      +jumps = C.jumps_ok(fs, js)
      -lhs = L.result(C.Plan{r, fs, bs, js}, Bool.and(edges, jumps))
      -ms = M.raw(fs, bs, 1n)
      %M.marks(fs, bs, 1n) : {lhs == combine(r, fs, _, S.portals(fs, js)) : Maybe<&2, List<&2, C.Connection>>}
      %P.portals(fs, js) : {lhs == combine(r, fs, M.output(edges, ms), _) : Maybe<&2, List<&2, C.Connection>>}
      %checks(edges, jumps, r, fs, ms, C.jumps(js)) : {lhs == _ : Maybe<&2, List<&2, C.Connection>>}
      %pairs(C.Plan{r, fs, bs, js}, fs, C.jumps(js)) :
        {lhs == P.output(Bool.and(edges, jumps), _) : Maybe<&2, List<&2, C.Connection>>}
      result(C.Plan{r, fs, bs, js}, Bool.and(edges, jumps))

def L.plan_compilation_equivalence(p):
  match p:
    case C.Plan{r, +fs, bs, js}:
      %F.unique(fs) : {L.compile_plan(p) == S.checked(r, fs, bs, js, _) : Maybe<&2, List<&2, C.Connection>>}
      checked(r, fs, bs, js, C.floors_ok(fs))
