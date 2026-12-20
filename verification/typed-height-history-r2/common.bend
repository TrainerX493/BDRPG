import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K

# Only the neutral typed observation and its revision representation are shared.
type AllowedMap is Data:
  Allowed{key: Nat, heights: List<&2, U32>}

type Label is Data:
  AtCommit{map: Nat, issued_index: Nat}

type Point is Data:
  AtHeight{mm: Nat, revision: Label}

type Edge is Data:
  FromTo{older: Point, newer: Point}

type MapView is Data:
  ObservedMap{key: Nat, now: Point, past: List<&2, Edge>, future: List<&2, Edge>,
    can_undo: Bool, can_redo: Bool, issued: List<&2, Label>}

type View is Data:
  Viewed{active: Nat, maps: List<&2, MapView>}

type ObservedTypedCommandResult is Data:
  AtMap{actual: Nat, status: K.Status}

type Row is Data:
  ObservedRow{requested: K.Input, before: View, actual: ObservedTypedCommandResult, after: View}

type Episode is Data:
  ObservedEpisode{initial: View, rows: List<&2, Row>}

def member(issued: List<&2, Nat>, +revision: Nat) -> Bool:
  match issued:
    case Nil{}:
      False{}
    case next <> rest:
      Bool.or(Nat.is_eq(next, revision), member(rest, revision))

def same_raw_list(left: List<&2, Nat>, right: List<&2, Nat>) -> Bool:
  match left right:
    case Nil{} Nil{}:
      True{}
    case a <> a_tail b <> b_tail:
      Bool.and(Nat.is_eq(a, b), same_raw_list(a_tail, b_tail))
    case _ _:
      False{}

def prefer_label(hit: Bool, label: Label, rest: Maybe<&2, Label>) -> Maybe<&2, Label>:
  match hit:
    case True{}:
      Some{label}
    case False{}:
      rest

# A prepended issuance cannot renumber an older label: its suffix is unchanged.
def label(issued: List<&2, Nat>, +key: Nat, +revision: Nat) -> Maybe<&2, Label>:
  match issued:
    case Nil{}:
      None{}
    case head <> +tail:
      prefer_label(Nat.is_eq(head, revision),
        AtCommit{key, List.length(&2, Nat, tail)}, label(tail, key, revision))

def tags(issued: List<&2, Nat>, +key: Nat) -> List<&2, Label>:
  match issued:
    case Nil{}:
      Nil{}
    case _ <> +tail:
      AtCommit{key, List.length(&2, Nat, tail)} <> tags(tail, key)

def point(mm: Nat, key: Nat, raw: Nat, issued: List<&2, Nat>) -> Maybe<&2, Point>:
  do Maybe<&2, Point>:
    revision : Label <- label(issued, key, raw)
    return AtHeight{mm, revision}
