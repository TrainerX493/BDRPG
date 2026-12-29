## R1 renderer source review: PASS

Reviewed exact PR #398 head `fbfc846d2d5a31f4bc5355efeb257c113b4598b1`.

**Findings: 0 Critical, High, Medium or Low.**

- The isometric basis is orthonormal, correctly oriented above southeast, and projects each metric world axis with equal foreshortening of √(2/3).
- Eight-corner fitting conservatively encloses the actual geometry. Cardinal projection and fitting paths remain unchanged.
- Existing depth, clipping, ramp checker and subpixel rendering paths are reused.
- Independently checked the asymmetric fit extents, coincident near/far floor ordering, ramp intersection formula, and literal step, doorway and wall sample coordinates against the compiled geometry source.

**Recommended controls:** independently remove eight-corner fitting, reverse depth selection, flatten the ramp or obstruct the actual door gap, and ignore the manual camera center only in the Isometric projection. The latter specifically tests the strengthened isometric anchor coverage without failing a legacy cardinal case first.

No compile, test, native execution, modification or merge was performed. Those verification gates remain outstanding.

<details><summary>Fresh independent Max reviewer brief</summary>
Review exact renderer source, projection basis, signed mixed-corner fit, depth/clipping/real ramp-step-door-wall literals, test correctness and intended-failure controls, cardinal parity. Source only, no execution or writes.
</details>
