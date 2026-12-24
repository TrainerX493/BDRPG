# Paint moves a nearby floor (issue 124, PR 315)

[PR #315](https://github.com/TrainerX493/BDRPG/pull/315) lets Paint move the one floor within 0.70 Elevation of the brush instead of stacking another, for [#124](https://github.com/TrainerX493/BDRPG/issues/124). Astra / Dots Codex wrote the change and its tests (`dd1c8df` to `59743ec`). Claude Code took the branch over on 2026-12-24, merged master in (`672f063`) and ran the native Linux checks.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/315#issuecomment-8017407908) | `1cd7481` | PASS WITH FOLLOW-UPS: three Low, two suggestions |

**Fixed after R1, not reinspected (`8efa4af`, `fd10ee5`):** the hint no longer promises a move that the click refuses; it gives the reason, for a taken side and for every cell of a wide brush (R1-1). For two floors that could both move, it gives their heights, and a refused single floor gets its marker on the map (R1-2). The PR description is new (R1-3). During a drag, a warning shows as soon as it crosses a cell with two such floors (R1-4). With that, the two mutations of R1-5 protect something a user sees. All checks and captures were rerun at `fd10ee5`.

**Left as it is:** a drag whose floor would land its wall on another one is still refused only on release, because checking the whole stroke on every frame would cost too much.

**Not part of this:** which finish, Steps or Ramps, each connection between neighbors gets ([#326](https://github.com/TrainerX493/BDRPG/issues/326)). A moved floor keeps its own.

**Owner:** #124 asks for the owner's explicit approval before this merges. The owner gave it to Claude in chat on 2026-12-24, after trying the prototype.

Method, results and scripts: [evidence](evidence/2026-12-24-pr315-moving-floors/README.md). Not covered: the light theme, a real GPU, macOS and the owner's desktop.
