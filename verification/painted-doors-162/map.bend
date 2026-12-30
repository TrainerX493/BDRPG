import Base
import ../painted-map-162/map.bend as P

# The doors on a painted map (PM1's map.bend). They are a list of their own, so a door changes
# nothing about the tiles, walls and finishes there.

# A door painted on this side of this tile. Its frame stands on the floor of that tile and is
# `top` high. In the frame is a doorway, `room` high. That height counts from the higher of the
# two tiles that the door joins, whichever of them it is painted on.
type Door is Data:
  Door{spot: P.Spot, side: P.Side, room: Nat, top: Nat}

# Half a tile is `half` steps long. The body reaches `body` steps to each side of its center, and
# is `tall` high. A doorway reaches `wide` steps to each side of its middle, which is the middle
# of the tile's side. A frame is as thick as a wall: `thick` steps to each side of the edge
# between the two tiles.
type Size is Data:
  Size{half: Nat, body: Nat, tall: Nat, wide: Nat, thick: Nat}
