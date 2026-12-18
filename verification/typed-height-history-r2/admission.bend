import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ./common.bend as O

# The permitted height lists follow the given seed roster order, one list per map.
# This is a canonical encoding of fixed finite allowed sets, not a new edit rule.
def has_height(values: List<&2, U32>, +h: U32) -> Bool:
  match values:
    case Nil{}:
      False{}
    case value <> rest:
      Bool.or(U32.is_eq(value, h), has_height(rest, h))

def valid_values(values: List<&2, U32>, +door: U32) -> Bool:
  match values:
    case Nil{}:
      True{}
    case +value <> tail:
      Bool.and(U32.is_lt(door, value),
        Bool.and(U32.is_le(value, 100000), valid_values(tail, door)))

def valid_sets(roster: List<&2, K.SeedMap>, sets: List<&2, O.AllowedMap>) -> Bool:
  match roster sets:
    case Nil{} Nil{}:
      True{}
    case K.InitMap{k, door, h} <> rest O.Allowed{owner, +values} <> remaining:
      Bool.and(Nat.is_eq(k, owner),
        Bool.and(has_height(values, h),
          Bool.and(valid_values(values, door), valid_sets(rest, remaining))))
    case _ _:
      False{}

def permitted(sets: List<&2, O.AllowedMap>, +key: Nat, +h: U32) -> Bool:
  match sets:
    case Nil{}:
      False{}
    case O.Allowed{owner, values} <> tail:
      Bool.or(Bool.and(Nat.is_eq(owner, key), has_height(values, h)), permitted(tail, key, h))

def admits_values(inputs: List<&2, K.Input>, +sets: List<&2, O.AllowedMap>) -> Bool:
  match inputs:
    case Nil{}:
      True{}
    case K.AlreadyActive{key, K.TypedHeight{h}} <> rest:
      Bool.and(permitted(sets, key, h), admits_values(rest, sets))
    case _ <> rest:
      admits_values(rest, sets)

# K.admitted independently admits the seed, known Open and explicit current-map target.
# The extra checks are on given seed/sets/inputs only. Neither operand is imported.
def admitted(+seed: K.Seed, +sets: List<&2, O.AllowedMap>, +inputs: List<&2, K.Input>) -> Bool:
  K.InitSession{_, roster} = seed
  Bool.and(K.admitted(seed, inputs),
    Bool.and(valid_sets(roster, sets), admits_values(inputs, sets)))
