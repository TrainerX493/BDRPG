import Base
import ../connections.bend as C
import ./policy.bend as P

# Literal authored graph projections from #288 v3 map 1, map 3 and map 5.
# Coordinates: north decreases z. Levels are exact ticks (.01 toolbar units).
def floor(id: Nat, z: Nat, ticks: Nat) -> C.Floor:
  C.Floor{id, C.Pos{0n}, C.Pos{z}, C.Pos{ticks}}

def steps03() -> List<&2, C.Floor>:
  [floor(11n, 2n, 0n), floor(37n, 1n, 30n), floor(92n, 0n, 100n)]

def steps07() -> List<&2, C.Floor>:
  [floor(211n, 2n, 0n), floor(237n, 1n, 70n), floor(292n, 0n, 100n)]

def direct10() -> List<&2, C.Floor>:
  [floor(411n, 1n, 0n), floor(492n, 0n, 100n)]

# All expected connections are independently listed in authored floor order;
# a missing graph (None) must not pass as an empty graph (Some Nil).
def ord_chain03() ->
  {P.ordinary_default(steps03(), Nil{}) ==
   Some{[C.Connection{11n, 37n, C.OnFoot{}}, C.Connection{37n, 11n, C.OnFoot{}},
     C.Connection{37n, 92n, C.OnFoot{}}, C.Connection{92n, 37n, C.OnFoot{}}]} :
   Maybe<&2, List<&2, C.Connection>>}:
  {==}

def ord_chain07() ->
  {P.ordinary_default(steps07(), Nil{}) ==
   Some{[C.Connection{211n, 237n, C.OnFoot{}}, C.Connection{237n, 211n, C.OnFoot{}},
     C.Connection{237n, 292n, C.OnFoot{}}, C.Connection{292n, 237n, C.OnFoot{}}]} :
   Maybe<&2, List<&2, C.Connection>>}:
  {==}

def ord_direct10_refused() ->
  {P.ordinary_default(direct10(), Nil{}) == Some{Nil{}} : Maybe<&2, List<&2, C.Connection>>}:
  {==}

# One admitted saved tick above policy; #288 Rust already checks +/-71.
def ord_above_cap_refused() ->
  {P.ordinary_default([floor(211n, 2n, 0n), floor(237n, 1n, 71n)], Nil{}) ==
   Some{Nil{}} : Maybe<&2, List<&2, C.Connection>>}:
  {==}

# A wall on either relevant level face prevents the affected edge in both
# directions; the other (clear) pair in the same plan must still join.
def ord_lower_wall() ->
  {P.ordinary_default(steps07(), [C.Boundary{211n, C.North{}, C.Wall{}}]) ==
   Some{[C.Connection{237n, 292n, C.OnFoot{}}, C.Connection{292n, 237n, C.OnFoot{}}]} :
   Maybe<&2, List<&2, C.Connection>>}:
  {==}

def ord_upper_wall() ->
  {P.ordinary_default(steps07(), [C.Boundary{237n, C.South{}, C.Wall{}}]) ==
   Some{[C.Connection{237n, 292n, C.OnFoot{}}, C.Connection{292n, 237n, C.OnFoot{}}]} :
   Maybe<&2, List<&2, C.Connection>>}:
  {==}

# Historical explicitly selected .10-toolbar graph allowance, in this NEW tick
# projection. This is not the default and is not the legacy adapter's unit.
def ord_explicit_lower() ->
  {P.ordinary_at(10n, steps03(), Nil{}) == Some{Nil{}} : Maybe<&2, List<&2, C.Connection>>}:
  {==}
