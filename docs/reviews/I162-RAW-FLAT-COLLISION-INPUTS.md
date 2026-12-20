# Raw collision inputs for a coplanar flat walk

[#175](https://github.com/TrainerX493/BDRPG/pull/175) checked the route that ordinary callers see. The public route and landing can remain correct while the engine emits the wrong support surface or sends a different path to the collision query. This test-only observer records the actual ordinary flat-slab arguments at insertion and the foot endpoints passed to the collision segment queries. The same compiled object supplies the earlier public standing, route, permission and destination checks in both directions.

The two slab bounds, typed authored floor IDs and foot endpoints are calculated independently from tile coordinates and physical dimensions; they are not recovered from the compiled output. The default root debug executable passed the one selected test. Two separate unshipped controls run the unchanged test against individually built binaries:

- Raise only the actual swept path by 25 mm. Both public walks still land, and the raw standing points still match. The sweep receipt rejects −728 mm instead of the authored −753 mm.
- Omit only Floor #31 from flat collision insertion. The authored floor and both public walks still exist and land; the receipt detects one emitted slab instead of two.

The controls are intentional, not defects known to exist in the unmodified engine. The receipt observes raw arguments handed to collision, not indexed retention, native rendering, permission for arbitrary routes, or a Bend proof. In this two-floor fixture both directed coordinate pairs are unique; that does not establish LinkId-tagged sweep correspondence in the general case. [#162](https://github.com/TrainerX493/BDRPG/issues/162) remains open.
