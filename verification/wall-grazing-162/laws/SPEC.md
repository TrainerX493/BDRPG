# Wall grazing: two fixed model cases (#162)

These are two closed snapshots of the same small flat cardinal layout.
Each floor is a 2 m square. West Tile Space 23 and East Tile Space 61 share
their east–west boundary. One authored wall runs along the south edge of
the east floor, not across the shared walking edge. The wall is 3 m tall.
The actor has a 1.5 m-wide horizontal footprint (0.75 m radius in the
model) and is 1.8 m high. The exact finite fixed-point case uses the
contact model referenced by the immutable sources for first contact and
distinguishes obstruction from a usable floor-top pose.

Positions below are the authored/model translation in millimetres.
West starts at (1000,0,1000); East's centre is (3000,0,1000).
The offered route has actual directed key Neighbor(23,61), and the
return in the successful case uses actual Neighbor(61,23).

- **W500, 0.50 m wall thickness:** the outbound Walk commits Tile Space 61
  at the East centre in frame (world 7, map 11, revision 13, snapshot 17).
  That pose is Standable. The reverse Walk consumes that returned state
  and commits the full original West frame, Tile Space 23, and starting
  position. The wall face and the square footprint meet at 1750 mm
  without penetration. The result is OutAndBack with both directed Walks
  and the intervening Standable result.
- **W600, 0.60 m wall thickness:** the wall face is at 1700 mm, so
  the square footprint overlaps it laterally by 50 mm once the footprint
  reaches the wall’s span. The Walk is rejected. The model reports the first
  obstruction’s entry 250 mm along the attempted leg, at leg 0, rank 0,
  wall tag 83. Halted contains the blocked outbound key Neighbor(23,61).
  The player does not advance: the complete West state is retained, and
  no standing or return step follows. That state is frame (7,11,13,19),
  Tile Space 23, and position (1000,0,1000).

The bound is only these two declared snapshots and their stated cardinal
path, not all wall thicknesses, footprints, geometries, routes,
continuous trajectories, or authored maps. No general support/clearance
law or production Rust/editor correspondence is specified.
