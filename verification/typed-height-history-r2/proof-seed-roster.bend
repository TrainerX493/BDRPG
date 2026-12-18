import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ./common.bend as O
import ./admission.bend as D
import ./composition.bend as S
import ./reference.bend as R
import ./proof-cursor-map.bend as G
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-step-invariants.bend as I

# A relational witness for initial rows, not a replacement initializer.
def initial_pair(key: Nat, door: U32, h: U32, vals: List<&2, U32>) -> G.PairedMap:
  G.PairedCell{key, door, vals, H.AlignedFrame{h, 0n, 0n, 0n},
    Nil{}, Nil{}, [A.SameIssuance{0n, 0n}], False{}}

def paired_seeds(roster: List<&2, K.SeedMap>, sets: List<&2, O.AllowedMap>) ->
    List<&2, G.PairedMap>:
  match roster sets:
    case K.InitMap{k, d, h} <> tail O.Allowed{_, vals} <> rest:
      initial_pair(k, d, h, vals) <> paired_seeds(tail, rest)
    case _ _:
      Nil{}

def tail_is_valid(+same_owner: Bool, +has_initial: Bool, +heights_valid: Bool, -tail_valid: Bool,
    given: {Bool.and(same_owner, Bool.and(has_initial, Bool.and(heights_valid, tail_valid))) ==
      True{} : Bool}) -> {tail_valid == True{} : Bool}:
  match same_owner has_initial heights_valid:
    case True{} True{} True{}:
      given
    case False{} _ _:
      I.bool_clash({tail_valid == True{} : Bool}, given)
    case True{} False{} _:
      I.bool_clash({tail_valid == True{} : Bool}, given)
    case True{} True{} False{}:
      I.bool_clash({tail_valid == True{} : Bool}, given)

def SeedSheets(-roster: List<&2, K.SeedMap>, -sets: List<&2, O.AllowedMap>) -> Type:
  {S.seed_sheets(roster, sets) ==
    Some{K.map_data(G.PairedMap, S.Sheet, cell => G.sheet_of(cell), paired_seeds(roster, sets))} :
    Maybe<&2, List<&2, S.Sheet>>}

def prepend_sheet(head: S.Sheet, more: Maybe<&2, List<&2, S.Sheet>>) ->
    Maybe<&2, List<&2, S.Sheet>>:
  do Maybe<&2, List<&2, S.Sheet>>:
    tail : List<&2, S.Sheet> <- more
    return head <> tail

def sheets_from_paired_seeds(+roster: List<&2, K.SeedMap>, +sets: List<&2, O.AllowedMap>,
    good: {D.valid_sets(roster, sets) == True{} : Bool}) -> SeedSheets(roster, sets):
  match roster sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash(SeedSheets(roster, sets), good)
    case _ <> _ Nil{}:
      I.bool_clash(SeedSheets(roster, sets), good)
    case K.InitMap{+k, +d, +h} <> +tail O.Allowed{+owner, +vals} <> +rest:
      -head = G.sheet_of(initial_pair(k, d, h, vals))
      Equal.cong(Maybe<&2, List<&2, S.Sheet>>, Maybe<&2, List<&2, S.Sheet>>,
        more => prepend_sheet(head, more), S.seed_sheets(tail, rest),
        Some{K.map_data(G.PairedMap, S.Sheet, cell => G.sheet_of(cell), paired_seeds(tail, rest))},
        sheets_from_paired_seeds(tail, rest,
          tail_is_valid(Nat.is_eq(k, owner), D.has_height(vals, h),
            D.valid_values(vals, d), D.valid_sets(tail, rest), good)))

def SeedCursors(-roster: List<&2, K.SeedMap>, -sets: List<&2, O.AllowedMap>) -> Type:
  {Q.seed_rows(K.map_data(K.SeedMap, Q.InitialCursorMap, R183.seed_map, roster)) ==
    K.map_data(G.PairedMap, C.CursorMap, G.cursor_of, paired_seeds(roster, sets)) :
    List<&2, C.CursorMap>}

def cursors_from_paired_seeds(+roster: List<&2, K.SeedMap>, +sets: List<&2, O.AllowedMap>,
    good: {D.valid_sets(roster, sets) == True{} : Bool}) -> SeedCursors(roster, sets):
  match roster sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash(SeedCursors(roster, sets), good)
    case _ <> _ Nil{}:
      I.bool_clash(SeedCursors(roster, sets), good)
    case K.InitMap{+k, +d, +h} <> +tail O.Allowed{+owner, +vals} <> +rest:
      -head = G.cursor_of(initial_pair(k, d, h, vals))
      Equal.cong(List<&2, C.CursorMap>, List<&2, C.CursorMap>, more => head <> more,
        Q.seed_rows(K.map_data(K.SeedMap, Q.InitialCursorMap, R183.seed_map, tail)),
        K.map_data(G.PairedMap, C.CursorMap, G.cursor_of, paired_seeds(tail, rest)),
        cursors_from_paired_seeds(tail, rest,
          tail_is_valid(Nat.is_eq(k, owner), D.has_height(vals, h),
            D.valid_values(vals, d), D.valid_sets(tail, rest), good)))

def SeedGhosts(-roster: List<&2, K.SeedMap>, -sets: List<&2, O.AllowedMap>) -> Type:
  {R.seed_bookkeeping(K.map_data(C.CursorMap, K.MapView, m => R183.map_view(C.readback_map(m)),
      K.map_data(G.PairedMap, C.CursorMap, G.cursor_of, paired_seeds(roster, sets)))) ==
    K.map_data(G.PairedMap, R.Ghost, G.ghost_of, paired_seeds(roster, sets)) :
    List<&2, R.Ghost>}

def ghosts_from_paired_seeds(+roster: List<&2, K.SeedMap>, +sets: List<&2, O.AllowedMap>,
    good: {D.valid_sets(roster, sets) == True{} : Bool}) -> SeedGhosts(roster, sets):
  match roster sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash(SeedGhosts(roster, sets), good)
    case _ <> _ Nil{}:
      I.bool_clash(SeedGhosts(roster, sets), good)
    case K.InitMap{+k, +d, +h} <> +tail O.Allowed{+owner, +vals} <> +rest:
      -head = G.ghost_of(initial_pair(k, d, h, vals))
      Equal.cong(List<&2, R.Ghost>, List<&2, R.Ghost>, more => head <> more,
        R.seed_bookkeeping(K.map_data(C.CursorMap, K.MapView, m => R183.map_view(C.readback_map(m)),
          K.map_data(G.PairedMap, C.CursorMap, G.cursor_of, paired_seeds(tail, rest)))),
        K.map_data(G.PairedMap, R.Ghost, G.ghost_of, paired_seeds(tail, rest)),
        ghosts_from_paired_seeds(tail, rest,
          tail_is_valid(Nat.is_eq(k, owner), D.has_height(vals, h),
            D.valid_values(vals, d), D.valid_sets(tail, rest), good)))
