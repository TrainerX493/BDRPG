import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C

def east_state(s: M.Scene) -> M.State:
  M.Scene{frame, _, east, _, _, half, _, _} = s
  M.state(frame, east, half)

def w500_scene() -> M.Scene:
  M.fixture(M.W500{})

def f17() -> M.Frame:
  M.Frame{7n, 11n, 13n, 17n}

def west() -> M.Floor:
  M.Floor{23n, 0n, 0n, 0n}

def east() -> M.Floor:
  M.Floor{61n, 2000n, 0n, 0n}

def canonical_foot() -> C.Point:
  C.Point{3000n, 0n, 1000n}

def east_literal() -> M.State:
  M.State{f17(), 61n, canonical_foot()}

def support_for(+pose: M.State) ->
    {M.supported_stationary(w500_scene(), pose) ==
      M.stationary_supported(M.supported(750n, 1000n, 1800n), pose,
        f17(), west(), east(), 1000n, 2000n, 750n) : Bool}:
  {==}

def select_east(+foot: C.Point, +selector: Bool,
    selected: {selector == False{} : Bool},
    on_east: {M.stationary_on(M.State{f17(), 61n, foot},
      f17(), east(), 1000n, 2000n, 750n) == True{} : Bool}) ->
    {M.stationary_selected(selector, M.State{f17(), 61n, foot},
      f17(), west(), east(), 1000n, 2000n, 750n) == True{} : Bool}:
  %Equal.sym(Bool, selector, False{}, selected) :
    {M.stationary_selected(_, M.State{f17(), 61n, foot},
      f17(), west(), east(), 1000n, 2000n, 750n) == True{} : Bool}
  on_east

def with_gate(+gate: Bool, +pose: M.State, enabled: {gate == True{} : Bool},
    on_enabled: {M.stationary_supported(True{}, pose, f17(), west(), east(),
      1000n, 2000n, 750n) == True{} : Bool}) ->
    {M.stationary_supported(gate, pose, f17(), west(), east(),
      1000n, 2000n, 750n) == True{} : Bool}:
  %Equal.sym(Bool, gate, True{}, enabled) :
    {M.stationary_supported(_, pose, f17(), west(), east(), 1000n, 2000n, 750n)
      == True{} : Bool}
  on_enabled

def on_east_from_parts(+foot: C.Point,
    anchor: {M.stationary_anchor(M.State{f17(), 61n, foot}, f17(), east(), 1000n) == True{} : Bool},
    top: {M.floor_top(east(), foot, 2000n, 750n) == True{} : Bool}) ->
    {M.stationary_on(M.State{f17(), 61n, foot}, f17(), east(), 1000n, 2000n, 750n) ==
      True{} : Bool}:
  a = M.stationary_anchor(M.State{f17(), 61n, foot}, f17(), east(), 1000n)
  t = M.floor_top(east(), foot, 2000n, 750n)
  Equal.trans(Bool,
    M.stationary_on(M.State{f17(), 61n, foot}, f17(), east(), 1000n, 2000n, 750n),
    Bool.and(a, t), True{}, {==},
    Equal.trans(Bool, Bool.and(a, t), Bool.and(True{}, t), True{},
      Equal.cong(Bool, Bool, ok => Bool.and(ok, t), a, True{}, anchor), top))

# Exact scene and actual stored state, conditional on the independently audited
# premises below. In particular, the anchor is not assumed verified by this file.
def w500_east_stationary_support_cut(
    +identity: {east_state(w500_scene()) == east_literal() : M.State},
    anchor: {M.stationary_anchor(east_state(w500_scene()), f17(), east(), 1000n) == True{} : Bool},
    top: {M.floor_top(east(), canonical_foot(), 2000n, 750n) == True{} : Bool},
    body_ok: {M.supported(750n, 1000n, 1800n) == True{} : Bool},
    tile_is_east: {Nat.is_eq(61n, 23n) == False{} : Bool}) ->
    {M.supported_stationary(w500_scene(), east_state(w500_scene())) == True{} : Bool}:
  +at = east_state(w500_scene())
  literal_anchor = Equal.trans(Bool,
    M.stationary_anchor(east_literal(), f17(), east(), 1000n),
    M.stationary_anchor(at, f17(), east(), 1000n), True{},
    Equal.cong(M.State, Bool, s => M.stationary_anchor(s, f17(), east(), 1000n),
      east_literal(), at, Equal.sym(M.State, at, east_literal(), identity)), anchor)
  east_case = select_east(canonical_foot(), Nat.is_eq(61n, 23n), tile_is_east,
    on_east_from_parts(canonical_foot(), literal_anchor, top))
  enabled_at = Equal.trans(Bool,
    M.stationary_supported(True{}, at, f17(), west(), east(), 1000n, 2000n, 750n),
    M.stationary_supported(True{}, east_literal(), f17(), west(), east(), 1000n, 2000n, 750n),
    True{},
    Equal.cong(M.State, Bool,
      s => M.stationary_supported(True{}, s, f17(), west(), east(), 1000n, 2000n, 750n),
      at, east_literal(), identity),
    east_case)
  Equal.trans(Bool, M.supported_stationary(w500_scene(), at),
    M.stationary_supported(M.supported(750n, 1000n, 1800n), at,
      f17(), west(), east(), 1000n, 2000n, 750n), True{},
    support_for(at), with_gate(M.supported(750n, 1000n, 1800n), at, body_ok, enabled_at))
