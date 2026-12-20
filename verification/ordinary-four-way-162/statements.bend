import Base
import ./port.bend as P
import ./reference.bend as R
import ./subject.bend as S
import ./witnesses.bend as W

# These are declarations only. The typed equalities in the observations
# are structural, not another use of the subject's boolean comparators.
def TileEquality(-a: P.TileId, -b: P.TileId) -> Type:
  Pair(
    ({P.same_tile(a, b) == True{} : Bool} -> {a == b : P.TileId}),
    ({a == b : P.TileId} -> {P.same_tile(a, b) == True{} : Bool}))

def SiteEquality(-a: P.Site, -b: P.Site) -> Type:
  Pair(
    ({P.same_site(a, b) == True{} : Bool} -> {a == b : P.Site}),
    ({a == b : P.Site} -> {P.same_site(a, b) == True{} : Bool}))

def KeyEquality(-a: P.Key, -b: P.Key) -> Type:
  Pair(
    ({P.same_key(a, b) == True{} : Bool} -> {a == b : P.Key}),
    ({a == b : P.Key} -> {P.same_key(a, b) == True{} : Bool}))

law exact_tile_identity:
  for a: P.TileId
  for b: P.TileId
  TileEquality(a, b)

law exact_site_identity:
  for a: P.Site
  for b: P.Site
  SiteEquality(a, b)

law exact_neighbor_key:
  for a: P.Key
  for b: P.Key
  KeyEquality(a, b)

def TableDuty(-fs: List<&2, P.Floor>, -key: P.Key) -> Type:
  {P.admitted_map(fs) == True{} : Bool} ->
    {S.entries_at(S.compile(fs), key) == R.entries(fs, key) : List<&2, P.Entry>}

def StepDuty(-fs: List<&2, P.Floor>, -c: P.TileId, -key: P.Key) -> Type:
  {P.admitted_current(fs, c) == True{} : Bool} ->
    R.Allows(R.step_requirement(fs, c, key), S.follow(S.compile(fs), c, key))

law exact_walk_table:
  for fs: List<&2, P.Floor>
  for key: P.Key
  TableDuty(fs, key)

law committed_preview_step:
  for fs: List<&2, P.Floor>
  for current: P.TileId
  for requested: P.Key
  StepDuty(fs, current, requested)

# These are literal, non-vacuity obligations on the approved example
# maps, not a run or a replacement for the universal declarations.
law elbow_progress:
  Pair(
    {P.admitted_map(W.elbow()) == True{} : Bool},
    Pair(
      {W.elbow_out() == [P.Landed{W.join_id()}, P.Landed{W.north_id()}] :
        List<&2, P.Step>},
      {W.elbow_return() == [P.Landed{W.join_id()}, P.Landed{W.west_id()}] :
        List<&2, P.Step>}))

law elbow_refusals:
  Pair(
    {S.follow(S.compile(W.elbow()), W.west_id(), W.shortcut()) ==
      P.MissingLink{W.shortcut(), W.west_id()} : P.Step},
    {S.follow(S.compile(W.elbow()), W.west_id(),
        P.Neighbor{W.join_id(), W.west_id()}) ==
      P.WrongOrigin{W.west_id()} : P.Step})

law end_boundary:
  Pair(
    {P.admitted_map(W.ends()) == True{} : Bool},
    Pair(
      {S.follow(S.compile(W.ends()), W.small_id(10n),
          P.Neighbor{W.small_id(10n), W.small_id(20n)}) ==
        P.Landed{W.small_id(20n)} : P.Step},
      Pair(
        {S.entries_at(S.compile(W.ends()), W.wrap_request()) == Nil{} :
          List<&2, P.Entry>},
        {S.follow(S.compile(W.ends()), W.small_id(20n), W.wrap_request()) ==
          P.MissingLink{W.wrap_request(), W.small_id(20n)} : P.Step})))

law end_both_faults:
  Pair(
    {R.step_requirement(W.ends(), W.small_id(20n), W.unknown_request()) ==
      R.BothFaults{W.unknown_request(), W.small_id(20n)} : R.Requirement},
    R.Allows(R.BothFaults{W.unknown_request(), W.small_id(20n)},
      S.follow(S.compile(W.ends()), W.small_id(20n), W.unknown_request())))
