import Base
import ./port.bend as K

# Grammar only. Neither implementation, its observations, nor any accepted
# result appears in this admission predicate.
def same_map(x: K.MapKey, y: K.MapKey) -> Bool:
  match x y:
    case K.A{} K.A{}:
      True{}
    case K.B{} K.B{}:
      True{}
    case _ _:
      False{}

def tile_of(profile: K.Profile, map: K.MapKey, +tile: U32) -> Bool:
  match profile map:
    case K.Disjoint{} K.A{}:
      Bool.or(U32.is_eq(tile, 7), U32.is_eq(tile, 9))
    case K.Shared18{} K.A{}:
      Bool.or(U32.is_eq(tile, 7), U32.is_eq(tile, 18))
    case _ K.B{}:
      Bool.or(U32.is_eq(tile, 16), U32.is_eq(tile, 18))

def height_arg(+mm: U32) -> Bool:
  Bool.or(U32.is_eq(mm, 3000), Bool.or(U32.is_eq(mm, 3375),
    Bool.or(U32.is_eq(mm, 3550), Bool.or(U32.is_eq(mm, 3860), U32.is_eq(mm, 100001)))))

def typed_arguments(profile: K.Profile, target: K.MapKey, op: K.Operation) -> Bool:
  match op:
    case K.Height{mm}:
      height_arg(mm)
    case K.SetStart{id}:
      tile_of(profile, target, id)
    case K.SetFacing{id, _}:
      tile_of(profile, target, id)
    case K.Undo{}:
      True{}
    case K.Redo{}:
      True{}

def planned_tape(inputs: List<&2, K.Request>, +profile: K.Profile, +opened: K.MapKey) -> Bool:
  match inputs:
    case Nil{}:
      True{}
    case K.Open{destination} <> rest:
      planned_tape(rest, profile, destination)
    case K.Intended{+target, operation} <> rest:
      Bool.and(same_map(opened, target),
        Bool.and(typed_arguments(profile, target, operation), planned_tape(rest, profile, opened)))

def admitted(profile: K.Profile, initial: K.MapKey, +inputs: List<&2, K.Request>) -> Bool:
  Bool.and(Nat.is_le(List.length(&2, K.Request, inputs), 24n),
    planned_tape(inputs, profile, initial))
