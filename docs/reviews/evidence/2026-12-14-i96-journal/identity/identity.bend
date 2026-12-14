import Base

type Target is Data:
  Tile{id: Nat}
  Boundary{edge: Nat, id: Nat}
  Link{id: Nat}
  Start{id: Nat}

type Problem is Data:
  Rejected{}
  BlockedLink{}
  InvalidStairRun{}
  AbstractStair{}
  ObstructedFloor{}
  StartProblem{}

type Direction is Data:
  NoLink{}
  Neighbor{src: Nat, dst: Nat}
  Transition{id: Nat}

type Identity is Data:
  Identity{kind: Problem, subject: Maybe<&2, Target>, link: Direction}

type Row is Data:
  Row{identity: Identity, related: List<&2, Target>}

type Page is Data:
  Page{owner: Nat, revision: Nat, inspected: Maybe<&2, Target>, rows: List<&2, Row>, filter: Maybe<&2, Problem>}

type Entry is Data:
  Publish{page: Page}
  Choose{row: Nat, related: Maybe<&2, Nat>}

type Status is Data:
  Published{}
  Accepted{}
  NoPage{}
  NoRow{}
  NoRelated{}

type Display is Data:
  Absent{}
  Showing{owner: Nat, revision: Nat, inspected: Maybe<&2, Target>, selected: Maybe<&2, Identity>}

type Observation is Data:
  Observation{status: Status, display: Display}

def same_problem(a: Problem, b: Problem) -> Bool:
  match a b:
    case Rejected{} Rejected{}:
      True{}
    case BlockedLink{} BlockedLink{}:
      True{}
    case InvalidStairRun{} InvalidStairRun{}:
      True{}
    case AbstractStair{} AbstractStair{}:
      True{}
    case ObstructedFloor{} ObstructedFloor{}:
      True{}
    case StartProblem{} StartProblem{}:
      True{}
    case _ _:
      False{}

def same_target(a: Target, b: Target) -> Bool:
  match a b:
    case Tile{x} Tile{y}:
      Nat.is_eq(x, y)
    case Boundary{e, x} Boundary{f, y}:
      Nat.is_eq(e, f) && Nat.is_eq(x, y)
    case Link{x} Link{y}:
      Nat.is_eq(x, y)
    case Start{x} Start{y}:
      Nat.is_eq(x, y)
    case _ _:
      False{}

def same_inspection(a: Maybe<&2, Target>, b: Maybe<&2, Target>) -> Bool:
  match a b:
    case None{} None{}:
      True{}
    case Some{x} Some{y}:
      same_target(x, y)
    case _ _:
      False{}

def same_direction(a: Direction, b: Direction) -> Bool:
  match a b:
    case NoLink{} NoLink{}:
      True{}
    case Neighbor{x, y} Neighbor{u, v}:
      Nat.is_eq(x, u) && Nat.is_eq(y, v)
    case Transition{x} Transition{y}:
      Nat.is_eq(x, y)
    case _ _:
      False{}

def same_identity(a: Identity, b: Identity) -> Bool:
  Identity{p, s, d} = a
  Identity{q, t, e} = b
  same_problem(p, q) && same_inspection(s, t) && same_direction(d, e)

def visible(rows: List<&2, Row>, filter: Maybe<&2, Problem>) -> List<&2, Row>:
  match rows filter:
    case Nil{} _:
      Nil{}
    case all None{}:
      all
    case Con{Row{Identity{+p, s, d}, rel}, rest} Some{+f}:
      List.filter.put(Row, Row{Identity{p, s, d}, rel}, visible(rest, Some{f}), same_problem(p, f))

type Search is Data:
  Exact{wanted: Identity}
  Subject{target: Target}
  Related{target: Target}

def matches(query: Search, key: Identity, related: List<&2, Target>) -> Bool:
  match query key:
    case Exact{wanted} row:
      same_identity(wanted, row)
    case Subject{target} Identity{_, who, _}:
      same_inspection(Some{target}, who)
    case Related{target} _:
      List.contains(~Target, ~same_target, related, target)

def first(rows: List<&2, Row>, +query: Search) -> Maybe<&2, Identity>:
  match rows:
    case Nil{}:
      None{}
    case Con{Row{+key, related}, rest}:
      hit = matches(query, key, related)
      Bool.pick(Maybe<&2, Identity>, hit, Some{key}, first(rest, query))

def fallback(+rows: List<&2, Row>, +target: Target) -> Maybe<&2, Identity>:
  Maybe.or(&2, Identity, first(rows, Subject{target}), first(rows, Related{target}))

# A tab remembers the explicit choice, not the current filtered fallback.
type Slot is Data:
  Slot{owner: Nat, revision: Nat, inspected: Maybe<&2, Target>, key: Identity}

def recall(tabs: List<&2, Slot>, +owner: Nat, +rev: Nat, +who: Maybe<&2, Target>) -> Maybe<&2, Identity>:
  match tabs:
    case Nil{}:
      None{}
    case Con{Slot{m, r, t, k}, rest}:
      valid = Nat.is_eq(m, owner) && Nat.is_eq(r, rev) && same_inspection(t, who)
      Bool.pick(Maybe<&2, Identity>, valid, Some{k}, recall(rest, owner, rev, who))

def forget(tabs: List<&2, Slot>, +owner: Nat) -> List<&2, Slot>:
  match tabs:
    case Nil{}:
      Nil{}
    case Con{Slot{+m, r, t, k}, rest}:
      List.filter.put(Slot, Slot{m, r, t, k}, forget(rest, owner), Bool.not(Nat.is_eq(m, owner)))

def save(choice: Maybe<&2, Identity>, +m: Nat, r: Nat, t: Maybe<&2, Target>, tabs: List<&2, Slot>) -> List<&2, Slot>:
  match choice:
    case None{}:
      forget(tabs, m)
    case Some{Identity{Rejected{}, _, _}}:
      forget(tabs, m)
    case Some{k}:
      Slot{m, r, t, k} <> forget(tabs, m)

type Frame is Data:
  Frame{out: Observation, rows: List<&2, Row>, tabs: List<&2, Slot>}

def publish(page: Page, +tabs: List<&2, Slot>) -> Frame:
  Page{+m, +r, +t, rows, filter} = page
  +shown = visible(rows, filter)
  +prior = recall(tabs, m, r, t)
  hit = Maybe.bind(&2, Identity, Identity, prior, k => first(shown, Exact{k}))
  other = Maybe.bind(&2, Target, Identity, t, x => fallback(shown, x))
  out = {Observation{Published{}, Showing{m, r, t, Maybe.or(&2, Identity, hit, other)}} : Observation}
  Frame{out, shown, save(prior, m, r, t, tabs)}

type Pick is Data:
  Pick{inspected: Maybe<&2, Target>, key: Identity}

def related_pick(t: Maybe<&2, Target>, k: Identity) -> Result<&2, &2, Status, Pick>:
  match t:
    case None{}:
      Fail{NoRelated{}}
    case Some{x}:
      Done{Pick{Some{x}, k}}

def resolve(row: Maybe<&2, Row>, related: Maybe<&2, Nat>) -> Result<&2, &2, Status, Pick>:
  match row related:
    case None{} _:
      Fail{NoRow{}}
    case Some{Row{Identity{p, +s, d}, _}} None{}:
      Done{Pick{s, Identity{p, s, d}}}
    case Some{Row{k, ts}} Some{i}:
      related_pick(List.get(&2, Target, ts, i), k)

def choose(result: Result<&2, &2, Status, Pick>, +m: Nat, +r: Nat, old: Display, rows: List<&2, Row>, tabs: List<&2, Slot>) -> Frame:
  match result:
    case Fail{why}:
      Frame{Observation{why, old}, rows, tabs}
    case Done{Pick{+t, +k}}:
      out = {Observation{Accepted{}, Showing{m, r, t, Some{k}}} : Observation}
      Frame{out, rows, save(Some{k}, m, r, t, tabs)}

def step(entry: Entry, state: Frame) -> Frame:
  match entry state:
    case Publish{page} Frame{_, _, tabs}:
      publish(page, tabs)
    case Choose{_, _} Frame{Observation{_, Absent{}}, rows, tabs}:
      Frame{Observation{NoPage{}, Absent{}}, rows, tabs}
    case Choose{i, related} Frame{Observation{_, Showing{+m, +r, t, k}}, +rows, tabs}:
      result = resolve(List.get(&2, Row, rows, i), related)
      choose(result, m, r, Showing{m, r, t, k}, rows, tabs)

def output(state: Frame) -> Observation:
  Frame{out, _, _} = state
  out

def advance(entries: List<&2, Entry>, state: Frame) -> List<&2, Observation>:
  match entries:
    case Nil{}:
      Nil{}
    case Con{entry, rest}:
      +next = step(entry, state)
      output(next) <> advance(rest, next)

def run(entries: List<&2, Entry>) -> List<&2, Observation>:
  advance(entries, Frame{Observation{NoPage{}, Absent{}}, Nil{}, Nil{}})
