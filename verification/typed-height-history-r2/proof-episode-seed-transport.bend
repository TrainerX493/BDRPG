import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ./common.bend as O
import ./composition.bend as S
import ./reference.bend as R
import ./admission.bend as D
import ./proof-step-invariants.bend as I
import ./proof-cursor-map.bend as G
import ./proof-roster-site.bend as Z
import ./proof-seed-roster.bend as Seed

# Explicit equality codomains for use inside the dependent episode proof.
# Keep the earlier independently verified seed support unchanged.
def sheets_eq(+rows:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    admissible:{D.valid_sets(rows,sets)==True{}:Bool}) ->
    {S.seed_sheets(rows,sets)==Some{Z.sheets(Seed.paired_seeds(rows,sets))}:Maybe<&2,List<&2,S.Sheet>>}:
  match rows sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash({S.seed_sheets(rows,sets)==Some{Z.sheets(Seed.paired_seeds(rows,sets))}:Maybe<&2,List<&2,S.Sheet>>},admissible)
    case _ <> _ Nil{}:
      I.bool_clash({S.seed_sheets(rows,sets)==Some{Z.sheets(Seed.paired_seeds(rows,sets))}:Maybe<&2,List<&2,S.Sheet>>},admissible)
    case K.InitMap{+k,+d,+h} <> +tail O.Allowed{+owner,+vals} <> +rest:
      -head=G.sheet_of(Seed.initial_pair(k,d,h,vals))
      Equal.cong(Maybe<&2,List<&2,S.Sheet>>,Maybe<&2,List<&2,S.Sheet>>,more=>Seed.prepend_sheet(head,more),
        S.seed_sheets(tail,rest),Some{Z.sheets(Seed.paired_seeds(tail,rest))},
        sheets_eq(tail,rest,Seed.tail_is_valid(Nat.is_eq(k,owner),D.has_height(vals,h),D.valid_values(vals,d),
          D.valid_sets(tail,rest),admissible)))

def cursors_eq(+rows:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    admissible:{D.valid_sets(rows,sets)==True{}:Bool}) ->
    {Q.seed_rows(K.map_data(K.SeedMap,Q.InitialCursorMap,R183.seed_map,rows))==
      Z.cursors(Seed.paired_seeds(rows,sets)):List<&2,C.CursorMap>}:
  match rows sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash({Q.seed_rows(K.map_data(K.SeedMap,Q.InitialCursorMap,R183.seed_map,rows))==
        Z.cursors(Seed.paired_seeds(rows,sets)):List<&2,C.CursorMap>},admissible)
    case _ <> _ Nil{}:
      I.bool_clash({Q.seed_rows(K.map_data(K.SeedMap,Q.InitialCursorMap,R183.seed_map,rows))==
        Z.cursors(Seed.paired_seeds(rows,sets)):List<&2,C.CursorMap>},admissible)
    case K.InitMap{+k,+d,+h} <> +tail O.Allowed{+owner,+vals} <> +rest:
      -head=G.cursor_of(Seed.initial_pair(k,d,h,vals))
      Equal.cong(List<&2,C.CursorMap>,List<&2,C.CursorMap>,more=>head<>more,
        Q.seed_rows(K.map_data(K.SeedMap,Q.InitialCursorMap,R183.seed_map,tail)),Z.cursors(Seed.paired_seeds(tail,rest)),
        cursors_eq(tail,rest,Seed.tail_is_valid(Nat.is_eq(k,owner),D.has_height(vals,h),D.valid_values(vals,d),
          D.valid_sets(tail,rest),admissible)))

def raw_map(m:C.CursorMap) -> K.MapView:
  R183.map_view(C.readback_map(m))

def initial_raw_maps(rows:List<&2,G.PairedMap>) -> List<&2,K.MapView>:
  K.map_data(C.CursorMap,K.MapView,raw_map,Z.cursors(rows))

def ghosts_eq(+rows:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    admissible:{D.valid_sets(rows,sets)==True{}:Bool}) ->
    {R.seed_bookkeeping(initial_raw_maps(Seed.paired_seeds(rows,sets)))==
      Z.ghosts(Seed.paired_seeds(rows,sets)):List<&2,R.Ghost>}:
  match rows sets:
    case Nil{} Nil{}:
      {==}
    case Nil{} _ <> _:
      I.bool_clash({R.seed_bookkeeping(initial_raw_maps(Seed.paired_seeds(rows,sets)))==
        Z.ghosts(Seed.paired_seeds(rows,sets)):List<&2,R.Ghost>},admissible)
    case _ <> _ Nil{}:
      I.bool_clash({R.seed_bookkeeping(initial_raw_maps(Seed.paired_seeds(rows,sets)))==
        Z.ghosts(Seed.paired_seeds(rows,sets)):List<&2,R.Ghost>},admissible)
    case K.InitMap{+k,+d,+h} <> +tail O.Allowed{+owner,+vals} <> +rest:
      -head=G.ghost_of(Seed.initial_pair(k,d,h,vals))
      Equal.cong(List<&2,R.Ghost>,List<&2,R.Ghost>,more=>head<>more,
        R.seed_bookkeeping(initial_raw_maps(Seed.paired_seeds(tail,rest))),Z.ghosts(Seed.paired_seeds(tail,rest)),
        ghosts_eq(tail,rest,Seed.tail_is_valid(Nat.is_eq(k,owner),D.has_height(vals,h),D.valid_values(vals,d),
          D.valid_sets(tail,rest),admissible)))
