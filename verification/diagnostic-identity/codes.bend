import Base
import ./identity.bend as M
import ./identity_spec.bend as S

def symmetric(a: Nat, b: Nat) -> {Nat.is_eq(a, b) == Nat.is_eq(b, a) : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      symmetric(p, q)

def cases(-P: M.Problem -> Type, p: M.Problem, a: P(M.Rejected{}), b: P(M.BlockedLink{}),
    c: P(M.InvalidStairRun{}), d: P(M.AbstractStair{}), e: P(M.ObstructedFloor{}), f: P(M.StartProblem{})) -> P(p):
  match p:
    case M.Rejected{}:
      a
    case M.BlockedLink{}:
      b
    case M.InvalidStairRun{}:
      c
    case M.AbstractStair{}:
      d
    case M.ObstructedFloor{}:
      e
    case M.StartProblem{}:
      f

def KindEq(-a: M.Problem, b: M.Problem) -> Type:
  {M.same_problem(a, b) == Nat.is_eq(S.kind(a), S.kind(b)) : Bool}

def kind(a: M.Problem, b: M.Problem) -> KindEq(a, b):
  match a:
    case M.Rejected{}:
      cases(KindEq(a), b, {==}, {==}, {==}, {==}, {==}, {==})
    case M.BlockedLink{}:
      cases(KindEq(a), b, {==}, {==}, {==}, {==}, {==}, {==})
    case M.InvalidStairRun{}:
      cases(KindEq(a), b, {==}, {==}, {==}, {==}, {==}, {==})
    case M.AbstractStair{}:
      cases(KindEq(a), b, {==}, {==}, {==}, {==}, {==}, {==})
    case M.ObstructedFloor{}:
      cases(KindEq(a), b, {==}, {==}, {==}, {==}, {==}, {==})
    case M.StartProblem{}:
      cases(KindEq(a), b, {==}, {==}, {==}, {==}, {==}, {==})

def and_true(a: Bool) -> {Bool.and(a, True{}) == a : Bool}:
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def associate(a: Bool, -b: Bool, -c: Bool) ->
    {Bool.and(Bool.and(a, b), c) == Bool.and(a, Bool.and(b, c)) : Bool}:
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def direction(a: M.Direction, b: M.Direction) ->
    {S.equal(S.direction(a), S.direction(b)) == M.same_direction(a, b) : Bool}:
  match a b:
    case M.NoLink{} M.NoLink{}:
      {==}
    case M.NoLink{} M.Neighbor{u, v}:
      {==}
    case M.NoLink{} M.Transition{y}:
      {==}
    case M.Neighbor{x, y} M.NoLink{}:
      {==}
    case M.Neighbor{x, y} M.Neighbor{u, v}:
      %and_true(Nat.is_eq(y, v)) : {S.equal(S.direction(a), S.direction(b)) == Bool.and(Nat.is_eq(x, u), _) : Bool}
      {==}
    case M.Neighbor{_, _} M.Transition{_}:
      {==}
    case M.Transition{x} M.NoLink{}:
      {==}
    case M.Transition{x} M.Neighbor{u, v}:
      {==}
    case M.Transition{x} M.Transition{y}:
      and_true(Nat.is_eq(x, y))

# The target tags delimit the prefix even when the rest of the code is nonempty.
def prefix(a: Maybe<&2, M.Target>, b: Maybe<&2, M.Target>, -xs: List<&2, Nat>, -ys: List<&2, Nat>) ->
    {Bool.and(M.same_inspection(a, b), S.equal(xs, ys)) ==
     S.equal(List.append(&2, Nat, S.object(a), xs), List.append(&2, Nat, S.object(b), ys)) : Bool}:
  match a b:
    case None{} None{}:
      {==}
    case None{} Some{M.Tile{y}}:
      {==}
    case None{} Some{M.Boundary{f, y}}:
      {==}
    case None{} Some{M.Link{y}}:
      {==}
    case None{} Some{M.Start{y}}:
      {==}
    case Some{M.Tile{x}} None{}:
      {==}
    case Some{M.Tile{x}} Some{M.Tile{y}}:
      {==}
    case Some{M.Tile{x}} Some{M.Boundary{f, y}}:
      {==}
    case Some{M.Tile{x}} Some{M.Link{y}}:
      {==}
    case Some{M.Tile{x}} Some{M.Start{y}}:
      {==}
    case Some{M.Boundary{e, x}} None{}:
      {==}
    case Some{M.Boundary{e, x}} Some{M.Tile{y}}:
      {==}
    case Some{M.Boundary{e, x}} Some{M.Boundary{f, y}}:
      associate(Nat.is_eq(e, f), Nat.is_eq(x, y), S.equal(xs, ys))
    case Some{M.Boundary{e, x}} Some{M.Link{y}}:
      {==}
    case Some{M.Boundary{e, x}} Some{M.Start{y}}:
      {==}
    case Some{M.Link{x}} None{}:
      {==}
    case Some{M.Link{x}} Some{M.Tile{y}}:
      {==}
    case Some{M.Link{x}} Some{M.Boundary{f, y}}:
      {==}
    case Some{M.Link{x}} Some{M.Link{y}}:
      {==}
    case Some{M.Link{x}} Some{M.Start{y}}:
      {==}
    case Some{M.Start{x}} None{}:
      {==}
    case Some{M.Start{x}} Some{M.Tile{y}}:
      {==}
    case Some{M.Start{x}} Some{M.Boundary{f, y}}:
      {==}
    case Some{M.Start{x}} Some{M.Link{y}}:
      {==}
    case Some{M.Start{x}} Some{M.Start{y}}:
      {==}

def empty_tail(t: Maybe<&2, M.Target>) ->
    {List.append(&2, Nat, S.object(t), Nil{}) == S.object(t) : List<&2, Nat>}:
  match t:
    case None{}:
      {==}
    case Some{M.Tile{_}}:
      {==}
    case Some{M.Boundary{_, _}}:
      {==}
    case Some{M.Link{_}}:
      {==}
    case Some{M.Start{_}}:
      {==}

def inspection(+a: Maybe<&2, M.Target>, +b: Maybe<&2, M.Target>) ->
    {M.same_inspection(a, b) == S.equal(S.object(a), S.object(b)) : Bool}:
  -lhs = M.same_inspection(a, b)
  %empty_tail(a) : {lhs == S.equal(_, S.object(b)) : Bool}
  %empty_tail(b) : {lhs == S.equal(List.append(&2, Nat, S.object(a), Nil{}), _) : Bool}
  Equal.trans(Bool, lhs, Bool.and(lhs, True{}),
    S.equal(List.append(&2, Nat, S.object(a), Nil{}), List.append(&2, Nat, S.object(b), Nil{})),
    Equal.sym(Bool, Bool.and(lhs, True{}), lhs, and_true(M.same_inspection(a, b))), prefix(a, b, Nil{}, Nil{}))

def identity(a: M.Identity, b: M.Identity) ->
    {M.same_identity(a, b) == S.equal(S.code(a), S.code(b)) : Bool}:
  match a b:
    case M.Identity{+p, +s, +d} M.Identity{+q, +t, +e}:
      -lhs = M.same_identity(a, b)
      %kind(p, q) : {lhs == Bool.and(_, S.equal(List.append(&2, Nat, S.object(s), S.direction(d)),
        List.append(&2, Nat, S.object(t), S.direction(e)))) : Bool}
      %prefix(s, t, S.direction(d), S.direction(e)) : {lhs == Bool.and(M.same_problem(p, q), _) : Bool}
      %Equal.sym(Bool, S.equal(S.direction(d), S.direction(e)), M.same_direction(d, e), direction(d, e)) :
        {lhs == Bool.and(M.same_problem(p, q), Bool.and(M.same_inspection(s, t), _)) : Bool}
      associate(M.same_problem(p, q), M.same_inspection(s, t), M.same_direction(d, e))

def visible(+p: M.Problem, -s: Maybe<&2, M.Target>, -d: M.Direction, -rel: List<&2, M.Target>,
    rest: List<&2, M.Row>, filter: Maybe<&2, M.Problem>) ->
    {M.visible(M.Row{M.Identity{p, s, d}, rel} <> rest, filter) ==
      List.filter.put(M.Row, M.Row{M.Identity{p, s, d}, rel}, M.visible(rest, filter), S.offered(filter, p)) :
      List<&2, M.Row>}:
  match rest filter:
    case Nil{} None{}:
      {==}
    case Con{M.Row{M.Identity{_, _, _}, _}, _} None{}:
      {==}
    case _ Some{+f}:
      -h = {M.Row{M.Identity{p, s, d}, rel} : M.Row}
      %symmetric(S.kind(p), S.kind(f)) :
        {M.visible(h <> rest, filter) == List.filter.put(M.Row, h, M.visible(rest, filter), _) : List<&2, M.Row>}
      %kind(p, f) :
        {M.visible(h <> rest, filter) == List.filter.put(M.Row, h, M.visible(rest, filter), _) : List<&2, M.Row>}
      {==}

def empty(f: Maybe<&2, M.Problem>) -> {Nil{} == M.visible(Nil{}, f) : List<&2, M.Row>}:
  match f:
    case None{}:
      {==}
    case Some{_}:
      {==}
