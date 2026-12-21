import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ./api.bend as D
import ./model.bend as M

type RampGateShapeEvent is Data:
  RampGateShapeSpan{left_closed: Bool, right_closed: Bool}
  RampGateShapeTransfer{}
  RampGateShapeArrival{tile: T.TileId}

type RampGateShape is Data:
  RampGateShapeRefused{}
  RampGateShapeForward{events: List<&2, RampGateShapeEvent>}

# A total projection of each actual event. Drop points, not records.
def ramp_gate_shape_event(event: D.RampEvent) -> RampGateShapeEvent:
  match event:
    case D.Span{_, _, left, right}:
      RampGateShapeSpan{left, right}
    case D.Transfer{_, _}:
      RampGateShapeTransfer{}
    case D.Arrival{id, _}:
      RampGateShapeArrival{id}

def ramp_gate_shape_events(events: List<&2, D.RampEvent>) -> List<&2, RampGateShapeEvent>:
  match events:
    case Nil{}:
      Nil{}
    case Con{first, rest}:
      Con{ramp_gate_shape_event(first), ramp_gate_shape_events(rest)}

def ramp_gate_shape_view(result: D.RampResult) -> RampGateShape:
  match result:
    case D.Refused{}:
      RampGateShapeRefused{}
    case D.Forward{events}:
      RampGateShapeForward{ramp_gate_shape_events(events)}

# The independent expected shape, not obtained from gate or the observer.
def ramp_gate_shape_expected(ok: Bool, id: T.TileId) -> RampGateShape:
  match ok:
    case False{}:
      RampGateShapeRefused{}
    case True{}:
      RampGateShapeForward{Con{RampGateShapeSpan{True{}, False{}},
        Con{RampGateShapeTransfer{},
        Con{RampGateShapeSpan{False{}, True{}},
        Con{RampGateShapeArrival{id}, Nil{}}}}}}

# Each argument is the corresponding actual gate argument, not a fixture witness.
def ramp_r6_symbolic_gate_shape(ok: Bool, cell: Nat, unit: Nat, body: Nat,
    x: Nat, z: Nat, landing_z: Nat, te: Nat, ce: Nat, le: Nat, id: T.TileId) ->
  {ramp_gate_shape_view(M.gate(ok, cell, unit, body, x, z, landing_z, te, ce, le, id))
    == ramp_gate_shape_expected(ok, id) : RampGateShape}:
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}
