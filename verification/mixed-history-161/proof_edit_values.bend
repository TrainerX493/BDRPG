import Base
import ./source/port.bend as K
import ./source/admission.bend as D
import ./source/subject.bend as S
import ./source/reference.bend as R
import ./proof_logic.bend as L
import ./proof_words.bend as W
import ./proof_carrier.bend as P
import ./proof_edit_bridge.bend as E

def height_compare(+tag: K.Payload, +data: P.Values, +mm: U32) ->
    {R.authored_equal(P.authored(tag, data), P.authored(tag, E.raised(data, mm))) ==
      U32.is_eq(E.wall(data), mm) : Bool}:
  match data:
    case P.Mutable{+h, +id, +dir}:
      +same = {U32.is_eq(h, mm) : Bool}
      -heading = Nat.is_eq(R.side_ordinal(dir), R.side_ordinal(dir))
      %Equal.sym(Bool, U32.is_eq(id, id), True{}, W.u32_refl(id)) :
        {Bool.and(same, Bool.and(_, heading)) == same : Bool}
      %Equal.sym(Bool, heading, True{}, W.heading_refl(dir)) :
        {Bool.and(same, _) == same : Bool}
      L.and_true_right(same)

def same_assign(+same: Bool, +dir: K.Facing) ->
    {Bool.and(same, Nat.is_eq(R.side_ordinal(dir),
      R.side_ordinal(R.direction_after_assignment(same, dir)))) == same : Bool}:
  match same:
    case False{}:
      {==}
    case True{}:
      W.heading_refl(dir)

def assignment_compare(+tag: K.Payload, +data: P.Values, +tile: U32, +same: Bool,
    chosen: {U32.is_eq(E.start(data), tile) == same : Bool}) ->
    {R.authored_equal(P.authored(tag, data), P.authored(tag, E.assigned(data, tile))) ==
      same : Bool}:
  match data:
    case P.Mutable{+h, +id, +direction}:
      -id_check = U32.is_eq(id, tile)
      -old_heading = R.side_ordinal(direction)
      -base_heading = R.side_ordinal(R.direction_after_assignment(id_check, direction))
      -known_heading = R.side_ordinal(R.direction_after_assignment(same, direction))
      %Equal.sym(Bool, U32.is_eq(h, h), True{}, W.u32_refl(h)) :
        {Bool.and(_, Bool.and(id_check, Nat.is_eq(old_heading, base_heading))) == same : Bool}
      Equal.trans(Bool, Bool.and(id_check, Nat.is_eq(old_heading, base_heading)),
        Bool.and(same, Nat.is_eq(old_heading, known_heading)), same,
        Equal.cong(Bool, Bool, bit => Bool.and(bit,
          Nat.is_eq(old_heading, R.side_ordinal(R.direction_after_assignment(bit, direction)))),
          id_check, same, chosen), same_assign(same, direction))

def facing_compare(+tag: K.Payload, +data: P.Values, +wanted: K.Facing) ->
    {R.authored_equal(P.authored(tag, data), P.authored(tag, E.turned(data, wanted))) ==
      S.same_direction(E.face(data), wanted) : Bool}:
  match data:
    case P.Mutable{+h, +id, +direction}:
      -n = Nat.is_eq(R.side_ordinal(direction), R.side_ordinal(wanted))
      -s = S.same_direction(direction, wanted)
      %Equal.sym(Bool, U32.is_eq(h, h), True{}, W.u32_refl(h)) :
        {Bool.and(_, Bool.and(U32.is_eq(id, id), n)) == s : Bool}
      %Equal.sym(Bool, U32.is_eq(id, id), True{}, W.u32_refl(id)) :
        {Bool.and(_, n) == s : Bool}
      Equal.sym(Bool, s, n, W.directions_agree(direction, wanted))

def height_ready(+same: Bool, +tag: K.Payload, +next: P.Values) ->
    {S.height_decision(True{}, same, P.authored(tag, next)) == E.choice(same, tag, next) : S.Draft}:
  match same:
    case True{}:
      {==}
    case False{}:
      {==}

def height_invalid(same: Bool, proposed: K.Authored) ->
    {S.height_decision(False{}, same, proposed) == S.Keep{K.OutOfRange{}} : S.Draft}:
  match same:
    case True{}:
      {==}
    case False{}:
      {==}

def subject_height_yes(+tag: K.Payload, +data: P.Values, +mm: U32, +same: Bool,
    valid: {W.valid_height(mm) == True{} : Bool}, old: {U32.is_eq(E.wall(data), mm) == same : Bool}) ->
    {E.subject_draft(tag, data, E.Wall{mm}) == E.choice(same, tag, E.raised(data, mm)) : S.Draft}:
  match data:
    case P.Mutable{+h, +id, +direction}:
      +new = {E.raised(data, mm) : P.Values}
      -p = P.authored(tag, new)
      -old_check = U32.is_eq(h, mm)
      %Equal.sym(Bool, W.valid_height(mm), True{}, valid) :
        {S.height_decision(_, old_check, p) == E.choice(same, tag, new) : S.Draft}
      %Equal.sym(Bool, old_check, same, old) :
        {S.height_decision(True{}, _, p) == E.choice(same, tag, new) : S.Draft}
      height_ready(same, tag, new)

def subject_height_no(+tag: K.Payload, +data: P.Values, +mm: U32,
    invalid: {W.valid_height(mm) == False{} : Bool}) ->
    {E.subject_draft(tag, data, E.Wall{mm}) == S.Keep{K.OutOfRange{}} : S.Draft}:
  match data:
    case P.Mutable{+h, +id, +facing}:
      +p = {P.authored(tag, E.raised(data, mm)) : K.Authored}
      +same = {U32.is_eq(h, mm) : Bool}
      %Equal.sym(Bool, W.valid_height(mm), False{}, invalid) :
        {S.height_decision(_, same, p) == S.Keep{K.OutOfRange{}} : S.Draft}
      height_invalid(same, p)

def ref_height_yes(+tag: K.Payload, +data: P.Values, +mm: U32,
    e: {U32.is_eq(mm, 100001) == False{} : Bool}) ->
    {E.reference_plan(tag, data, E.Wall{mm}) == R.Rewrite{P.authored(tag, E.raised(data, mm))} : R.Plan}:
  -p = P.authored(tag, E.raised(data, mm))
  %Equal.sym(Bool, U32.is_eq(mm, 100001), False{}, e) :
    {R.height_projection(_, p) == R.Rewrite{p} : R.Plan}
  {==}

def ref_height_no(+tag: K.Payload, +data: P.Values, +mm: U32,
    e: {U32.is_eq(mm, 100001) == True{} : Bool}) ->
    {E.reference_plan(tag, data, E.Wall{mm}) == R.Preserve{K.OutOfRange{}} : R.Plan}:
  %Equal.sym(Bool, U32.is_eq(mm, 100001), True{}, e) :
    {R.height_projection(_, P.authored(tag, E.raised(data, mm))) == R.Preserve{K.OutOfRange{}} : R.Plan}
  {==}

def height_case(+tall: Bool, +tag: K.Payload, +history: P.History,
    +key: K.MapKey, +ordinal: Nat, +mm: U32,
    bound: {U32.is_eq(mm, 100001) == tall : Bool},
    valid: {W.valid_height(mm) == Bool.not(tall) : Bool}) ->
    P.Witness(tag, history, key, ordinal, K.Height{mm}):
  match tall:
    case True{}:
      +data = {P.current_values(history) : P.Values}
      E.quiet(tag, history, key, ordinal, E.Wall{mm}, K.OutOfRange{},
        subject_height_no(tag, data, mm, valid), ref_height_no(tag, data, mm, bound))
    case False{}:
      +data = {P.current_values(history) : P.Values}
      +same = {U32.is_eq(E.wall(data), mm) : Bool}
      E.rewrite(same, tag, history, key, ordinal, E.Wall{mm}, E.raised(data, mm),
        subject_height_yes(tag, data, mm, same, valid, {==}),
        ref_height_yes(tag, data, mm, bound), height_compare(tag, data, mm))

def height_witness(+tag: K.Payload, +history: P.History, +key: K.MapKey,
    +ordinal: Nat, +mm: U32, admitted: {D.height_arg(mm) == True{} : Bool}) ->
    P.Witness(tag, history, key, ordinal, K.Height{mm}):
  height_case(U32.is_eq(mm, 100001), tag, history, key, ordinal, mm, {==},
    W.admitted_height(mm, admitted))

def assigned_same(-tag: K.Payload, -h: U32, -tile: U32, -direction: K.Facing,
    -guard: Bool, -same: Bool) -> Type:
  {S.start_decision(True{}, guard, tile, P.authored(tag, P.Mutable{h, tile, K.North{}})) ==
    E.choice(same, tag, P.Mutable{h, tile, R.direction_after_assignment(guard, direction)}) : S.Draft}

def assignment_ready(+same: Bool, tag: K.Payload, h: U32, tile: U32, direction: K.Facing) ->
    assigned_same(tag, h, tile, direction, same, same):
  match same:
    case False{}:
      {==}
    case True{}:
      {==}

def subject_assignment(+tag: K.Payload, +data: P.Values, +tile: U32, +same: Bool,
    known: {S.local_tile(tag, tile) == True{} : Bool},
    e: {U32.is_eq(E.start(data), tile) == same : Bool}) ->
    {E.subject_draft(tag, data, E.Assign{tile}) == E.choice(same, tag, E.assigned(data, tile)) : S.Draft}:
  match data:
    case P.Mutable{+h, +id, +direction}:
      -same0 = U32.is_eq(id, tile)
      -north = P.authored(tag, P.Mutable{h, tile, K.North{}})
      %Equal.sym(Bool, S.local_tile(tag, tile), True{}, known) :
        {S.start_decision(_, same0, tile, north) == E.choice(same, tag, E.assigned(data, tile)) : S.Draft}
      %Equal.sym(Bool, same0, same, e) :
        assigned_same(tag, h, tile, direction, _, same)
      assignment_ready(same, tag, h, tile, direction)

def map_contains(+profile: K.Profile, +key: K.MapKey, +id: U32,
    admitted: {D.tile_of(profile, key, id) == True{} : Bool}) ->
    {S.local_tile(P.payload(profile, key), id) == True{} : Bool}:
  Equal.trans(Bool, S.local_tile(P.payload(profile, key), id), D.tile_of(profile, key, id), True{},
    P.local_tile_agrees(profile, key, id), admitted)

def assignment_witness(+profile: K.Profile, +history: P.History, +key: K.MapKey,
    +ordinal: Nat, +tile: U32, admitted: {D.tile_of(profile, key, tile) == True{} : Bool}) ->
    P.Witness(P.payload(profile, key), history, key, ordinal, K.SetStart{tile}):
  +tag = {P.payload(profile, key) : K.Payload}
  +data = {P.current_values(history) : P.Values}
  +same = {U32.is_eq(E.start(data), tile) : Bool}
  E.rewrite(same, tag, history, key, ordinal, E.Assign{tile}, E.assigned(data, tile),
    subject_assignment(tag, data, tile, same, map_contains(profile, key, tile, admitted), {==}),
    {==}, assignment_compare(tag, data, tile, same, {==}))

def face_choice(at_start: Bool, same: Bool, tag: K.Payload, next: P.Values, id: U32) -> S.Draft:
  match at_start:
    case False{}:
      S.Keep{K.NotStart{id}}
    case True{}:
      E.choice(same, tag, next)

def face_ready(+at_start: Bool, +same: Bool, +tag: K.Payload, +next: P.Values, +id: U32) ->
    {S.facing_decision(True{}, at_start, same, id, P.authored(tag, next)) ==
      face_choice(at_start, same, tag, next, id) : S.Draft}:
  match at_start same:
    case False{} _:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

def subject_facing(+tag: K.Payload, +data: P.Values, +tile: U32, +desired: K.Facing,
    +at_start: Bool, +same: Bool, known: {S.local_tile(tag, tile) == True{} : Bool},
    there: {U32.is_eq(E.start(data), tile) == at_start : Bool},
    same_face: {S.same_direction(E.face(data), desired) == same : Bool}) ->
    {E.subject_draft(tag, data, E.Turn{tile, desired}) ==
      face_choice(at_start, same, tag, E.turned(data, desired), tile) : S.Draft}:
  match data:
    case P.Mutable{+h, +id, +dir}:
      +next = {E.turned(data, desired) : P.Values}
      -p = P.authored(tag, next)
      -at0 = U32.is_eq(id, tile)
      -same0 = S.same_direction(dir, desired)
      -result = face_choice(at_start, same, tag, next, tile)
      %Equal.sym(Bool, S.local_tile(tag, tile), True{}, known) :
        {S.facing_decision(_, at0, same0, tile, p) == result : S.Draft}
      %Equal.sym(Bool, at0, at_start, there) :
        {S.facing_decision(True{}, _, same0, tile, p) == result : S.Draft}
      %Equal.sym(Bool, same0, same, same_face) :
        {S.facing_decision(True{}, at_start, _, tile, p) == result : S.Draft}
      face_ready(at_start, same, tag, next, tile)

def ref_face_yes(+tag: K.Payload, +data: P.Values, +id: U32, +desired: K.Facing,
    at_start: {U32.is_eq(E.start(data), id) == True{} : Bool}) ->
    {E.reference_plan(tag, data, E.Turn{id, desired}) ==
      R.Rewrite{P.authored(tag, E.turned(data, desired))} : R.Plan}:
  -p = P.authored(tag, E.turned(data, desired))
  %Equal.sym(Bool, U32.is_eq(E.start(data), id), True{}, at_start) :
    {R.heading_projection(_, id, p) == R.Rewrite{p} : R.Plan}
  {==}

def ref_face_no(+tag: K.Payload, +data: P.Values, +id: U32, +desired: K.Facing,
    at_start: {U32.is_eq(E.start(data), id) == False{} : Bool}) ->
    {E.reference_plan(tag, data, E.Turn{id, desired}) == R.Preserve{K.NotStart{id}} : R.Plan}:
  -p = P.authored(tag, E.turned(data, desired))
  %Equal.sym(Bool, U32.is_eq(E.start(data), id), False{}, at_start) :
    {R.heading_projection(_, id, p) == R.Preserve{K.NotStart{id}} : R.Plan}
  {==}

def facing_at(+at: Bool, +tag: K.Payload, +history: P.History,
    +key: K.MapKey, +ordinal: Nat, +tile: U32, +desired: K.Facing,
    known: {S.local_tile(tag, tile) == True{} : Bool},
    on_subject: {U32.is_eq(E.start(P.current_values(history)), tile) == at : Bool},
    on_reference: {U32.is_eq(E.start(P.current_values(history)), tile) == at : Bool}) ->
    P.Witness(tag, history, key, ordinal, K.SetFacing{tile, desired}):
  match at:
    case False{}:
      +data = {P.current_values(history) : P.Values}
      E.quiet(tag, history, key, ordinal, E.Turn{tile, desired}, K.NotStart{tile},
        subject_facing(tag, data, tile, desired, False{}, S.same_direction(E.face(data), desired),
          known, on_subject, {==}), ref_face_no(tag, data, tile, desired, on_reference))
    case True{}:
      +data = {P.current_values(history) : P.Values}
      +same = {S.same_direction(E.face(data), desired) : Bool}
      E.rewrite(same, tag, history, key, ordinal, E.Turn{tile, desired}, E.turned(data, desired),
        subject_facing(tag, data, tile, desired, True{}, same, known, on_subject, {==}),
        ref_face_yes(tag, data, tile, desired, on_reference), facing_compare(tag, data, desired))

def facing_witness(+profile: K.Profile, +history: P.History, +key: K.MapKey,
    +ordinal: Nat, +tile: U32, +desired: K.Facing,
    admitted: {D.tile_of(profile, key, tile) == True{} : Bool}) ->
    P.Witness(P.payload(profile, key), history, key, ordinal, K.SetFacing{tile, desired}):
  facing_at(U32.is_eq(E.start(P.current_values(history)), tile), P.payload(profile, key),
    history, key, ordinal, tile, desired, map_contains(profile, key, tile, admitted), {==}, {==})
