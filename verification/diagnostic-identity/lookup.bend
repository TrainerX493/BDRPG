import Base
import ./identity.bend as M
import ./identity_spec.bend as S
import ./codes.bend as C

def shift(b: Nat, -i: Nat) -> {1n+Nat.add(b, i) == Nat.add(b, 1n+i) : Nat}:
  match b:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, 1n+Nat.add(p, i), Nat.add(p, 1n+i), shift(p, i))

def offset(b: Nat, -i: Nat) ->
    {Nat.is_eq(i, 0n) == Nat.is_eq(Nat.add(b, i), b) : Bool}:
  match b:
    case 0n:
      {==}
    case 1n+p:
      offset(p, i)

def Lookup(-rows: List<&2, M.Row>, -f: Maybe<&2, M.Problem>, -i: Nat, -b: Nat) -> Type:
  {List.get(&2, M.Row, M.visible(rows, f), i) == S.at(rows, f, Nat.add(b, i), b) : Maybe<&2, M.Row>}

def step(keep: Bool, i: Nat, +b: Nat, -head: M.Row, -rest: List<&2, M.Row>, -f: Maybe<&2, M.Problem>,
    next: @j:Nat -> @before:Nat -> Lookup(rest, f, j, before)) ->
    {List.get(&2, M.Row, List.filter.put(M.Row, head, M.visible(rest, f), keep), i) ==
      Bool.pick(Maybe<&2, M.Row>, Bool.and(keep, Nat.is_eq(i, 0n)), Some{head},
        S.at(rest, f, Nat.add(b, i), Bool.pick(Nat, keep, 1n+b, b))) : Maybe<&2, M.Row>}:
  match keep i:
    case False{} _:
      next(i, b)
    case True{} 0n:
      {==}
    case True{} 1n+j:
      %shift(b, j) : {List.get(&2, M.Row, M.visible(rest, f), j) == S.at(rest, f, _, 1n+b) : Maybe<&2, M.Row>}
      next(j, 1n+b)

# b counts visible predecessors, i counts remaining visible rows to skip.
def lookup(rows: List<&2, M.Row>, +f: Maybe<&2, M.Problem>, +i: Nat, +b: Nat) -> Lookup(rows, f, i, b):
  match rows:
    case Nil{}:
      %C.empty(f) : {List.get(&2, M.Row, _, i) == None{} : Maybe<&2, M.Row>}
      {==}
    case Con{M.Row{M.Identity{+p, s, d}, rel}, +rest}:
      -h = {M.Row{M.Identity{p, s, d}, rel} : M.Row}
      -keep = S.offered(f, p)
      -shown = List.filter.put(M.Row, h, M.visible(rest, f), keep)
      %Equal.sym(List<&2, M.Row>, M.visible(h <> rest, f), shown, C.visible(p, s, d, rel, rest, f)) :
        {List.get(&2, M.Row, _, i) == S.at(rows, f, Nat.add(b, i), b) : Maybe<&2, M.Row>}
      %offset(b, i) : {List.get(&2, M.Row, shown, i) ==
        Bool.pick(Maybe<&2, M.Row>, Bool.and(keep, _), Some{h},
          S.at(rest, f, Nat.add(b, i), Bool.pick(Nat, keep, 1n+b, b))) : Maybe<&2, M.Row>}
      step(S.offered(f, p), i, b, h, rest, f, j => before => lookup(rest, f, j, before))

def event(result: Result<&2, &2, M.Status, M.Pick>, m: Nat, r: Nat) -> S.Fact:
  match result:
    case Fail{why}:
      S.Refusal{why}
    case Done{M.Pick{t, k}}:
      S.Picked{m, r, t, k}

def related(ts: List<&2, M.Target>, i: Nat, -k: M.Identity, -m: Nat, -r: Nat) ->
    {event(M.related_pick(List.get(&2, M.Target, ts, i), k), m, r) ==
      S.inspect(List.drop(&2, M.Target, ts, i), m, r, k) : S.Fact}:
  match ts i:
    case Nil{} _:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{_, rest} 1n+j:
      related(rest, j, k, m, r)

def record(row: Maybe<&2, M.Row>, rel: Maybe<&2, Nat>, -m: Nat, -r: Nat) ->
    {event(M.resolve(row, rel), m, r) == S.record(row, rel, m, r) : S.Fact}:
  match row rel:
    case None{} _:
      {==}
    case Some{M.Row{M.Identity{_, _, _}, _}} None{}:
      {==}
    case Some{M.Row{M.Identity{p, s, d}, ts}} Some{i}:
      related(ts, i, M.Identity{p, s, d}, m, r)
