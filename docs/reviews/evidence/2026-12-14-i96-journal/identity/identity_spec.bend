import Base
import ./identity.bend as M

# Typed codes are self-delimiting. A neighbour's two fields are ordered.
def kind(p: M.Problem) -> Nat:
  match p:
    case M.Rejected{}:
      0n
    case M.BlockedLink{}:
      1n
    case M.InvalidStairRun{}:
      2n
    case M.AbstractStair{}:
      3n
    case M.ObstructedFloor{}:
      4n
    case M.StartProblem{}:
      5n

def object(t: Maybe<&2, M.Target>) -> List<&2, Nat>:
  match t:
    case None{}:
      [0n]
    case Some{M.Tile{id}}:
      [1n, id]
    case Some{M.Boundary{edge, id}}:
      [2n, edge, id]
    case Some{M.Link{id}}:
      [3n, id]
    case Some{M.Start{id}}:
      [4n, id]

def direction(d: M.Direction) -> List<&2, Nat>:
  match d:
    case M.NoLink{}:
      [0n]
    case M.Neighbor{a, b}:
      [1n, a, b]
    case M.Transition{id}:
      [2n, id]

def code(key: M.Identity) -> List<&2, Nat>:
  M.Identity{p, t, d} = key
  kind(p) <> List.append(&2, Nat, object(t), direction(d))

def equal(xs: List<&2, Nat>, ys: List<&2, Nat>) -> Bool:
  match xs ys:
    case Nil{} Nil{}:
      True{}
    case Con{x, xt} Con{y, yt}:
      Nat.is_eq(x, y) && equal(xt, yt)
    case _ _:
      False{}

def offered(filter: Maybe<&2, M.Problem>, p: M.Problem) -> Bool:
  match filter:
    case None{}:
      True{}
    case Some{f}:
      Nat.is_eq(kind(f), kind(p))

# Count visible predecessors directly in the published catalogue.
def at(rows: List<&2, M.Row>, +filter: Maybe<&2, M.Problem>, +ordinal: Nat, +before: Nat) -> Maybe<&2, M.Row>:
  match rows:
    case Nil{}:
      None{}
    case Con{M.Row{M.Identity{+p, t, d}, rel}, rest}:
      +yes = offered(filter, p)
      hit = yes && Nat.is_eq(ordinal, before)
      row = {M.Row{M.Identity{p, t, d}, rel} : M.Row}
      later = at(rest, filter, ordinal, Bool.pick(Nat, yes, 1n+before, before))
      Bool.pick(Maybe<&2, M.Row>, hit, Some{row}, later)

# Facts preserve the full prefix, not a display, chosen row number or per-map cache.
type Fact is Data:
  Listing{page: M.Page}
  Picked{owner: Nat, revision: Nat, inspected: Maybe<&2, M.Target>, key: M.Identity}
  Refusal{why: M.Status}

def latest(past: List<&2, Fact>) -> Maybe<&2, M.Page>:
  match past:
    case Nil{}:
      None{}
    case Con{Listing{page}, _}:
      Some{page}
    case Con{_, rest}:
      latest(rest)

def inspect(ts: List<&2, M.Target>, m: Nat, r: Nat, k: M.Identity) -> Fact:
  match ts:
    case Nil{}:
      Refusal{M.NoRelated{}}
    case Con{t, _}:
      Picked{m, r, Some{t}, k}

def record(row: Maybe<&2, M.Row>, rel: Maybe<&2, Nat>, m: Nat, r: Nat) -> Fact:
  match row rel:
    case None{} _:
      Refusal{M.NoRow{}}
    case Some{M.Row{M.Identity{p, +t, d}, _}} None{}:
      Picked{m, r, t, M.Identity{p, t, d}}
    case Some{M.Row{k, ts}} Some{i}:
      inspect(List.drop(&2, M.Target, ts, i), m, r, k)

def resolve(page: Maybe<&2, M.Page>, i: Nat, j: Maybe<&2, Nat>) -> Fact:
  match page:
    case None{}:
      Refusal{M.NoPage{}}
    case Some{M.Page{m, r, _, rows, filter}}:
      record(at(rows, filter, i, 0n), j, m, r)

def fact(entry: M.Entry, past: List<&2, Fact>) -> Fact:
  match entry:
    case M.Publish{page}:
      Listing{page}
    case M.Choose{i, j}:
      resolve(latest(past), i, j)

# A different revision or inspection on this map cuts off all older choices.
def preference(past: List<&2, Fact>, +m: Nat, +r: Nat, +who: List<&2, Nat>) -> Maybe<&2, M.Identity>:
  match past:
    case Nil{}:
      None{}
    case Con{Refusal{_}, rest}:
      preference(rest, m, r, who)
    case Con{Listing{M.Page{a, b, t, _, _}}, rest}:
      changed = Nat.is_ne(r, b) || Bool.not(equal(who, object(t)))
      older = preference(rest, m, r, who)
      Bool.pick(Maybe<&2, M.Identity>, Nat.is_eq(m, a) && changed, None{}, older)
    case Con{Picked{a, b, t, M.Identity{+p, s, d}}, rest}:
      eligible = Nat.is_ne(kind(p), 0n) && Nat.is_eq(r, b) && equal(who, object(t))
      this = Bool.pick(Maybe<&2, M.Identity>, eligible, Some{M.Identity{p, s, d}}, None{})
      Bool.pick(Maybe<&2, M.Identity>, Nat.is_eq(m, a), this, preference(rest, m, r, who))

def pinned(prior: Maybe<&2, M.Identity>, key: M.Identity) -> Bool:
  match prior:
    case None{}:
      False{}
    case Some{wanted}:
      equal(code(wanted), code(key))

def mentions(ts: List<&2, M.Target>, +who: List<&2, Nat>) -> Bool:
  match ts:
    case Nil{}:
      False{}
    case Con{t, rest}:
      equal(object(Some{t}), who) || mentions(rest, who)

def priority(row: M.Row, filter: Maybe<&2, M.Problem>, +t: Maybe<&2, M.Target>, prior: Maybe<&2, M.Identity>) -> Nat:
  M.Row{M.Identity{+p, +s, d}, rel} = row
  preferred = pinned(prior, M.Identity{p, s, d})
  subject = Maybe.is_some(&2, M.Target, t) && equal(object(t), object(s))
  related = Bool.pick(Nat, mentions(rel, object(t)), 1n, 0n)
  score = Bool.pick(Nat, preferred, 3n, Bool.pick(Nat, subject, 2n, related))
  Bool.pick(Nat, offered(filter, p), score, 0n)

type Best is Data:
  Best{value: Nat, selected: Maybe<&2, M.Identity>}

def better(+value: Nat, key: M.Identity, tail: Best) -> Best:
  Best{+other, selected} = tail
  wins = Nat.is_gt(value, 0n) && Nat.is_ge(value, other)
  Bool.pick(Best, wins, Best{value, Some{key}}, Best{other, selected})

def rank(rows: List<&2, M.Row>, +filter: Maybe<&2, M.Problem>, +t: Maybe<&2, M.Target>, +prior: Maybe<&2, M.Identity>) -> Best:
  match rows:
    case Nil{}:
      Best{0n, None{}}
    case Con{M.Row{+key, rel}, rest}:
      value = priority(M.Row{key, rel}, filter, t, prior)
      better(value, key, rank(rest, filter, t, prior))

def selection(best: Best) -> Maybe<&2, M.Identity>:
  Best{_, selected} = best
  selected

def display(prefix: List<&2, Fact>) -> M.Display:
  match prefix:
    case Nil{}:
      M.Absent{}
    case Con{Refusal{_}, rest}:
      display(rest)
    case Con{Picked{m, r, t, key}, _}:
      M.Showing{m, r, t, Some{key}}
    case Con{Listing{M.Page{+m, +r, +t, rows, filter}}, rest}:
      prior = preference(rest, m, r, object(t))
      M.Showing{m, r, t, selection(rank(rows, filter, t, prior))}

def status(event: Fact) -> M.Status:
  match event:
    case Listing{_}:
      M.Published{}
    case Picked{_, _, _, _}:
      M.Accepted{}
    case Refusal{why}:
      why

def prefixes(entries: List<&2, M.Entry>, +past: List<&2, Fact>) -> List<&2, M.Observation>:
  match entries:
    case Nil{}:
      Nil{}
    case Con{entry, rest}:
      +current = fact(entry, past)
      +prefix = {current <> past : List<&2, Fact>}
      M.Observation{status(current), display(prefix)} <> prefixes(rest, prefix)

def exact(entries: List<&2, M.Entry>) -> List<&2, M.Observation>:
  prefixes(entries, Nil{})
