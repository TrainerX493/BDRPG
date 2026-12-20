import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../wall-height-160/approved/apply_port.bend as P
import ../wall-height-160/approved/apply_subject.bend as B3
import ./common.bend as O
import ./books.bend as B

type Sheet is Data:
  WithBook{key: Nat, allowed: List<&2, Nat>, book: P.Snapshot}

type World is Data:
  Current{active: Nat, sheets: List<&2, Sheet>}

type Turn is Data:
  Advanced{next: World, actual: O.ObservedTypedCommandResult}

type HeightObservation is Data:
  NoWrite{reported_owner: P.Offer}
  Wrote{reported_owner: P.Offer, commit_owner: P.Offer, after: P.Snapshot}

def key_of(row: Sheet) -> Nat:
  WithBook{key, _, _} = row
  key

def pick(hit: Bool, row: Sheet, later: Maybe<&2, Sheet>) -> Maybe<&2, Sheet>:
  match hit:
    case True{}:
      Some{row}
    case False{}:
      later

def find_sheet(rows: List<&2, Sheet>, +owner: Nat) -> Maybe<&2, Sheet>:
  match rows:
    case Nil{}:
      None{}
    case +row <> tail:
      pick(Nat.is_eq(key_of(row), owner), row, find_sheet(tail, owner))

def keep_or_set(hit: Bool, row: Sheet, book: P.Snapshot) -> Sheet:
  match hit row:
    case True{} WithBook{k, allowed, _}:
      WithBook{k, allowed, book}
    case False{} same:
      same

def replace(rows: List<&2, Sheet>, +owner: Nat, +book: P.Snapshot) -> List<&2, Sheet>:
  match rows:
    case Nil{}:
      Nil{}
    case +row <> tail:
      keep_or_set(Nat.is_eq(key_of(row), owner), row, book) <> replace(tail, owner, book)

def heights(values: List<&2, U32>) -> List<&2, Nat>:
  match values:
    case Nil{}:
      Nil{}
    case head <> tail:
      U32.to_nat(head) <> heights(tail)

def seed_sheets(roster: List<&2, K.SeedMap>, sets: List<&2, O.AllowedMap>) ->
    Maybe<&2, List<&2, Sheet>>:
  match roster sets:
    case Nil{} Nil{}:
      Some{Nil{}}
    case K.InitMap{k, _, h} <> tail O.Allowed{_, values} <> remaining:
      do Maybe<&2, List<&2, Sheet>>:
        rest : List<&2, Sheet> <- seed_sheets(tail, remaining)
        return WithBook{k, heights(values),
          P.Book{U32.to_nat(h), 0n, [0n], Nil{}, Nil{}, False{}, P.Protected{Nil{}, Nil{}}}} <> rest
    case _ _:
      None{}

def init(seed: K.Seed, sets: List<&2, O.AllowedMap>) -> Maybe<&2, World>:
  K.InitSession{active, roster} = seed
  do Maybe<&2, World>:
    sheets : List<&2, Sheet> <- seed_sheets(roster, sets)
    return Current{active, sheets}

def view_sheets(rows: List<&2, Sheet>) -> Maybe<&2, List<&2, O.MapView>>:
  match rows:
    case Nil{}:
      Some{Nil{}}
    case WithBook{k, _, book} <> tail:
      do Maybe<&2, List<&2, O.MapView>>:
        head : O.MapView <- B.view_book(k, book)
        rest : List<&2, O.MapView> <- view_sheets(tail)
        return head <> rest

def view(world: World) -> Maybe<&2, O.View>:
  Current{active, sheets} = world
  do Maybe<&2, O.View>:
    maps : List<&2, O.MapView> <- view_sheets(sheets)
    return O.Viewed{active, maps}

# Embedding of the stipulated ordinary, already-delivered mathematical case.
# The single project and binding fields here are abstract constants, not input.
def settled_height(key: Nat, h: U32, book: P.Snapshot, allowed: List<&2, Nat>) -> P.Observation:
  +offer = {P.HeldOffer{P.MapAddress{0n, key}, 0n, 0n, U32.to_nat(h)} : P.Offer}
  B3.evaluate(P.OneOffer{offer, book, True{}, allowed,
    P.Delivered{offer}, [P.LiveOffer{offer}], 49n})

def read_effects(effects: List<&2, P.ApplyEffect>) -> Maybe<&2, HeightObservation>:
  match effects:
    case P.Report{report, P.NoChange{}} <> Nil{}:
      Some{NoWrite{report}}
    case P.Write{commit, P.Commit{}, after} <> P.Report{report, P.Changed{}} <> Nil{}:
      Some{Wrote{report, commit, after}}
    case _:
      None{}

def observed_height(raw: P.Observation) -> Maybe<&2, HeightObservation>:
  P.Readback{_, _, effects} = raw
  read_effects(effects)

def project_owner(address: P.Address) -> Maybe<&2, Nat>:
  match address:
    case P.MapAddress{0n, map}:
      Some{map}
    case _:
      None{}

def owner(offer: P.Offer) -> Maybe<&2, Nat>:
  P.HeldOffer{address, _, _, _} = offer
  project_owner(address)

def update_if_known(ok: Bool, +reported: Nat, after: P.Snapshot, world: World) -> Maybe<&2, Turn>:
  match ok world:
    case True{} Current{active, +sheets}:
      do Maybe<&2, Turn>:
        present : Sheet <- find_sheet(sheets, reported)
        return Advanced{Current{active, replace(sheets, reported, after)}, O.AtMap{reported, K.Changed{}}}
    case False{} _:
      None{}

def take_commit(+reported: Nat, written: Nat, prior: P.Snapshot, +after: P.Snapshot,
    world: World) -> Maybe<&2, Turn>:
  update_if_known(Bool.and(Nat.is_eq(reported, written), B.new_issuance(prior, after)),
    reported, after, world)

def take_height(observed: Maybe<&2, HeightObservation>, prior: P.Snapshot, world: World) ->
    Maybe<&2, Turn>:
  match observed:
    case Some{NoWrite{report}}:
      do Maybe<&2, Turn>:
        actual : Nat <- owner(report)
        return Advanced{world, O.AtMap{actual, K.UnchangedHeight{}}}
    case Some{Wrote{report, commit, after}}:
      do Maybe<&2, Turn>:
        actual : Nat <- owner(report)
        written : Nat <- owner(commit)
        next : Turn <- take_commit(actual, written, prior, after, world)
        return next
    case None{}:
      None{}

def take_move(moved: Maybe<&2, B.MovedBook>, +key: Nat, world: World) -> Maybe<&2, Turn>:
  match moved world:
    case Some{B.Moved{result, next}} Current{active, sheets}:
      Some{Advanced{Current{active, replace(sheets, key, next)}, O.AtMap{key, result}}}
    case None{} _:
      None{}

def use_sheet(sheet: Maybe<&2, Sheet>, edit: K.Edit, world: World) -> Maybe<&2, Turn>:
  match sheet edit:
    case Some{WithBook{k, allowed, +book}} K.TypedHeight{h}:
      take_height(observed_height(settled_height(k, h, book, allowed)), book, world)
    case Some{WithBook{k, _, book}} K.TypedUndo{}:
      take_move(B.history(True{}, book), k, world)
    case Some{WithBook{k, _, book}} K.TypedRedo{}:
      take_move(B.history(False{}, book), k, world)
    case None{} _:
      None{}

def bound_action(matches: Bool, edit: K.Edit, world: World) -> Maybe<&2, Turn>:
  match matches world:
    case True{} Current{+active, +sheets}:
      use_sheet(find_sheet(sheets, active), edit, Current{active, sheets})
    case False{} _:
      None{}

def use_open(found: Maybe<&2, Sheet>, sheets: List<&2, Sheet>) -> Maybe<&2, Turn>:
  match found:
    case Some{WithBook{+key, _, _}}:
      Some{Advanced{Current{key, sheets}, O.AtMap{key, K.Opened{}}}}
    case None{}:
      None{}

def advance(input: K.Input, world: World) -> Maybe<&2, Turn>:
  match input world:
    case K.SettledOpen{to} Current{_, +sheets}:
      use_open(find_sheet(sheets, to), sheets)
    case K.AlreadyActive{intended, edit} Current{+actual, sheets}:
      bound_action(Nat.is_eq(intended, actual), edit, Current{actual, sheets})

def next_world(turn: Maybe<&2, Turn>) -> Maybe<&2, World>:
  match turn:
    case Some{Advanced{next, _}}:
      Some{next}
    case None{}:
      None{}

def observe_turn(turn: Maybe<&2, Turn>, input: K.Input, before: World) -> Maybe<&2, O.Row>:
  match turn:
    case Some{Advanced{after, actual}}:
      do Maybe<&2, O.Row>:
        old : O.View <- view(before)
        new : O.View <- view(after)
        return O.ObservedRow{input, old, actual, new}
    case None{}:
      None{}

def join_row(row: Maybe<&2, O.Row>, tail: Maybe<&2, List<&2, O.Row>>) ->
    Maybe<&2, List<&2, O.Row>>:
  match row tail:
    case Some{head} Some{rest}:
      Some{head <> rest}
    case _ _:
      None{}

def rows(inputs: List<&2, K.Input>, world: Maybe<&2, World>) -> Maybe<&2, List<&2, O.Row>>:
  match inputs world:
    case Nil{} Some{_}:
      Some{Nil{}}
    case +input <> tail Some{+before}:
      +turn = {advance(input, before) : Maybe<&2, Turn>}
      join_row(observe_turn(turn, input, before), rows(tail, next_world(turn)))
    case _ _:
      None{}

def episode_from(initial: Maybe<&2, World>, inputs: List<&2, K.Input>) -> Maybe<&2, O.Episode>:
  match initial:
    case Some{+first}:
      do Maybe<&2, O.Episode>:
        opening : O.View <- view(first)
        history : List<&2, O.Row> <- rows(inputs, Some{first})
        return O.ObservedEpisode{opening, history}
    case None{}:
      None{}

def episode(seed: K.Seed, sets: List<&2, O.AllowedMap>, inputs: List<&2, K.Input>) ->
    Maybe<&2, O.Episode>:
  episode_from(init(seed, sets), inputs)
