import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../wall-height-160/approved/apply_port.bend as P
import ../wall-height-160/approved/apply_subject.bend as B3
import ./books.bend as B
import ./composition.bend as S
import ./proof-step-invariants.bend as I
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-map-relation.bend as M
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F

# Exactly the ordinary mathematical embedding fixed in D2. No real editor
# actions, adapter behavior, or production callback order are inferred here.
def delivered_offer(key: Nat, requested: Nat) -> P.Offer:
  P.HeldOffer{P.MapAddress{0n, key}, 0n, 0n, requested}

def eligible_in_fixed_model(+key: Nat, +height: Nat) ->
    {Bool.and(B3.same_offer(delivered_offer(key, height), delivered_offer(key, height)),
      B3.all_live(delivered_offer(key, height), [P.LiveOffer{delivered_offer(key, height)}])) ==
      True{} : Bool}:
  -same = B3.same_offer(delivered_offer(key, height), delivered_offer(key, height))
  Equal.cong(Bool, Bool, bit => Bool.and(bit, Bool.and(bit, True{})), same, True{}, I.both_self(key, height))

def CanonicalCompare(-key: Nat, -h: U32, -before: P.Snapshot, -values: List<&2, Nat>) -> Type:
  {S.settled_height(key, h, before, values) ==
    B3.eligible_result(Nat.is_eq(U32.to_nat(h), B3.prior_height(before)),
      delivered_offer(key, U32.to_nat(h)), before, 49n) : P.Observation}

def compare_enabled(+key: Nat, +h: U32, +before: P.Snapshot, +values: List<&2, Nat>,
    listed: {B3.in_values(U32.to_nat(h), values) == True{} : Bool}) ->
    CanonicalCompare(key, h, before, values):
  +height = U32.to_nat(h)
  +offer = {delivered_offer(key, height) : P.Offer}
  -ok = B3.in_values(height, values)
  -owned = Bool.and(B3.same_offer(offer, offer), B3.all_live(offer, [P.LiveOffer{offer}]))
  Equal.trans(P.Observation, B3.resolve(owned, ok, offer, before, 49n),
    B3.resolve(True{}, ok, offer, before, 49n), B3.resolve(True{}, True{}, offer, before, 49n),
    Equal.cong(Bool, P.Observation, fact => B3.resolve(fact, ok, offer, before, 49n),
      owned, True{}, eligible_in_fixed_model(key, height)),
    Equal.cong(Bool, P.Observation, fact => B3.resolve(True{}, fact, offer, before, 49n),
      ok, True{}, listed))

def observed_height_equal(+key: Nat, +h: U32, +before: P.Snapshot, +values: List<&2, Nat>,
    listed: {B3.in_values(U32.to_nat(h), values) == True{} : Bool},
    equal: {Nat.is_eq(U32.to_nat(h), B3.prior_height(before)) == True{} : Bool}) ->
    {S.observed_height(S.settled_height(key, h, before, values)) ==
      Some{S.NoWrite{delivered_offer(key, U32.to_nat(h))}} : Maybe<&2, S.HeightObservation>}:
  -offer = delivered_offer(key, U32.to_nat(h))
  -is_same = Nat.is_eq(U32.to_nat(h), B3.prior_height(before))
  -obs = B3.eligible_result(is_same, offer, before, 49n)
  Equal.trans(Maybe<&2, S.HeightObservation>, S.observed_height(S.settled_height(key, h, before, values)),
    S.observed_height(obs), Some{S.NoWrite{offer}},
    Equal.cong(P.Observation, Maybe<&2, S.HeightObservation>, S.observed_height,
      S.settled_height(key, h, before, values), obs, compare_enabled(key, h, before, values, listed)),
    Equal.cong(Bool, Maybe<&2, S.HeightObservation>, x => S.observed_height(B3.eligible_result(x, offer, before, 49n)),
      is_same, True{}, equal))

def observed_height_changed(+key: Nat, +h: U32, +before: P.Snapshot, +values: List<&2, Nat>,
    listed: {B3.in_values(U32.to_nat(h), values) == True{} : Bool},
    changed: {Nat.is_eq(U32.to_nat(h), B3.prior_height(before)) == False{} : Bool}) ->
    {S.observed_height(S.settled_height(key, h, before, values)) ==
      Some{S.Wrote{delivered_offer(key, U32.to_nat(h)), delivered_offer(key, U32.to_nat(h)),
        B3.committed(before, U32.to_nat(h), 49n)}} : Maybe<&2, S.HeightObservation>}:
  -offer = delivered_offer(key, U32.to_nat(h))
  -is_same = Nat.is_eq(U32.to_nat(h), B3.prior_height(before))
  -obs = B3.eligible_result(is_same, offer, before, 49n)
  Equal.trans(Maybe<&2, S.HeightObservation>, S.observed_height(S.settled_height(key, h, before, values)),
    S.observed_height(obs), Some{S.Wrote{offer, offer, B3.committed(before, U32.to_nat(h), 49n)}},
    Equal.cong(P.Observation, Maybe<&2, S.HeightObservation>, S.observed_height,
      S.settled_height(key, h, before, values), obs, compare_enabled(key, h, before, values, listed)),
    Equal.cong(Bool, Maybe<&2, S.HeightObservation>, x => S.observed_height(B3.eligible_result(x, offer, before, 49n)),
      is_same, False{}, changed))

def current_pair(cell: G.PairedMap) -> H.FramePair:
  G.PairedCell{_, _, _, now, _, _, _, _} = cell
  now

def b3_raw(frame: H.FramePair) -> Nat:
  H.AlignedFrame{_, l, _, _} = frame
  l

def paired_issued(cell: G.PairedMap) -> List<&2, A.IssuedPair>:
  G.PairedCell{_, _, _, _, _, _, items, _} = cell
  items

def new_left(cell: G.PairedMap) -> Nat:
  G.PairedCell{_, _, _, frame, _, _, items, _} = cell
  1n+B3.upper_bound(A.raw_ledgers(items, True{}), b3_raw(frame))

# A relational witness to actual returned frames, not an operating rule.
def changed_pair(+cell: G.PairedMap, h: U32, +reference_ordinal: Nat) -> G.PairedMap:
  G.PairedCell{k, d, allowed, prev, past, _, issued, _} = cell
  +fresh = new_left(cell)
  G.PairedCell{k, d, allowed, H.AlignedFrame{h, fresh, reference_ordinal, reference_ordinal},
    List.take(&2, H.FramePair, prev <> past, 50n), Nil{},
    A.SameIssuance{fresh, reference_ordinal} <> issued, True{}}

def changed_book_matches(+cell: G.PairedMap, +h: U32, +reference_ordinal: Nat) ->
    {G.book_of(changed_pair(cell, h, reference_ordinal)) ==
      B3.committed(G.book_of(cell), U32.to_nat(h), 49n) : P.Snapshot}:
  match cell:
    case G.PairedCell{_, _, _, H.AlignedFrame{+hn, +rn, +refn, +idn}, +past, _, +issued, _}:
      +old = {H.AlignedFrame{hn, rn, refn, idn} : H.FramePair}
      +fresh : Nat = 1n+B3.upper_bound(A.raw_ledgers(issued, True{}), rn)
      +new = {H.AlignedFrame{h, fresh, reference_ordinal, reference_ordinal} : H.FramePair}
      Equal.cong(List<&2, P.UndoEntry>, P.Snapshot,
        retained => P.Book{U32.to_nat(h), fresh, fresh <> A.raw_ledgers(issued, True{}),
          retained, Nil{}, True{}, P.Protected{Nil{}, Nil{}}},
        H.past_deltas(List.take(&2, H.FramePair, old <> past, 50n), new),
        List.take(&2, P.UndoEntry, H.past_deltas(old <> past, new), 50n),
        H.past_prefix_commutes(50n, old <> past, new))

def cursor_cap_commutes(+cap: Nat, +frames: List<&2, H.FramePair>) ->
    {G.cursor_frames(List.take(&2, H.FramePair, frames, cap)) ==
      List.take(&2, C.CursorFrame, G.cursor_frames(frames), cap) : List<&2, C.CursorFrame>}:
  match cap frames:
    case 0n Nil{}:
      {==}
    case 0n _ <> _:
      {==}
    case 1n+n Nil{}:
      {==}
    case 1n+n +head <> +tail:
      Equal.cong(List<&2, C.CursorFrame>, List<&2, C.CursorFrame>, more => G.cursor_frame(head) <> more,
        G.cursor_frames(List.take(&2, H.FramePair, tail, n)),
        List.take(&2, C.CursorFrame, G.cursor_frames(tail), n),
        cursor_cap_commutes(n, tail))

def reference_changed_matches(+cell: G.PairedMap, +height: U32, +serial: Nat,
    valid: {C.height_v1(C.cursor_door(G.cursor_of(cell)), height) == True{} : Bool},
    diff: {U32.is_eq(C.cursor_height(G.cursor_of(cell)), height) == False{} : Bool}) ->
    {C.expected_target(G.cursor_of(cell), C.BoundHeight{height, serial, serial}) ==
      C.target_reply(C.HeightChanged{}, G.cursor_of(changed_pair(cell, height, serial))) : C.TargetEffect}:
  match cell:
    case G.PairedCell{+key, +door, _, +now, +past, _, _, _}:
      +this = G.cursor_of(cell)
      -ok = C.height_v1(door, height)
      -same = U32.is_eq(C.cursor_height(this), height)
      -reply = C.target_reply(C.HeightChanged{}, G.cursor_of(changed_pair(cell, height, serial)))
      %Equal.sym(Bool, ok, True{}, valid) : {C.height_decision(this, height, serial, serial, _, same) == reply : C.TargetEffect}
      %Equal.sym(Bool, same, False{}, diff) : {C.height_decision(this, height, serial, serial, True{}, _) == reply : C.TargetEffect}
      Equal.cong(List<&2, C.CursorFrame>, C.TargetEffect,
        retained => C.target_reply(C.HeightChanged{},
          C.MapCursor{key, door, retained, C.HeightFrame{serial, serial, height}, Nil{}}),
        List.take(&2, C.CursorFrame, G.cursor_frame(now) <> G.cursor_frames(past), 50n),
        G.cursor_frames(List.take(&2, H.FramePair, now <> past, 50n)),
        Equal.sym(List<&2, C.CursorFrame>, G.cursor_frames(List.take(&2, H.FramePair, now <> past, 50n)),
          List.take(&2, C.CursorFrame, G.cursor_frames(now <> past), 50n),
          cursor_cap_commutes(50n, now <> past)))

def reference_equal_matches(+cell: G.PairedMap, +height: U32, +serial: Nat,
    valid: {C.height_v1(C.cursor_door(G.cursor_of(cell)), height) == True{} : Bool},
    equal: {U32.is_eq(C.cursor_height(G.cursor_of(cell)), height) == True{} : Bool}) ->
    {C.expected_target(G.cursor_of(cell), C.BoundHeight{height, serial, serial}) ==
      C.target_reply(C.SameHeight{}, G.cursor_of(cell)) : C.TargetEffect}:
  +this = G.cursor_of(cell)
  -ok = C.height_v1(C.cursor_door(this), height)
  -same = U32.is_eq(C.cursor_height(this), height)
  -reply = C.target_reply(C.SameHeight{}, this)
  %Equal.sym(Bool, ok, True{}, valid) : {C.height_decision(this, height, serial, serial, _, same) == reply : C.TargetEffect}
  %Equal.sym(Bool, same, True{}, equal) : {C.height_decision(this, height, serial, serial, True{}, _) == reply : C.TargetEffect}
  {==}
