import Base
import ../painted-map-162/proof.bend as Q
import ./statements.bend as S
import ./parts/doors.bend as D
import ./parts/rules.bend as R
import ./parts/share.bend as H

# The proofs of the three laws. The steps are in parts/, and PM1's proof closes PM1's laws, which
# they use.

def S.ways_are_open_where_the_player_fits(plan, doors, s, ahead, size, sound):
  D.ways(plan, doors, s, ahead, size, sound)

def S.plain_doors_are_open_by_size(plan, doors, s, ahead, size, sound, tall, level):
  R.plain(plan, doors, s, ahead, size, sound, tall, level)

def S.ramps_shut_no_door_with_a_share_to_spare(plan, doors, s, ahead, size, slim, joined, climb, climbs, passes):
  H.ways(plan, doors, s, ahead, size, slim, joined, climb, climbs, passes)
