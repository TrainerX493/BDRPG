# #126 ordinary elevation admission and bounded #162 evidence

Scope: ordinary cardinal neighbors join through 0.7 toolbar Elevation, inclusive, without a separate placement tool. Actual support transfer, wall overrides, physical clearance and legacy stair riser limits remain separate. No signed law, historical proof input, tracked map or format changed. This is not a closure of #162, and does not retire legacy Stair.

Tested source: master base `dbfc7c8916afab7bbc8b425808128bed6f8e5773`, integrated tree `0e23e9e206810c26f6d4f834c14f337393244041`, patch SHA-256 `f4c3439a781cd0826176d9641d18b9e270dd3b13b09e4e2af22363cea4039c56`. Rust 1.100.1, offline and one guarded build at a time. Release binary SHA-256: `0da97c8f8f67618354bf11bf52af5385562c3e43a86c246171d73083b0fdcb47`.

## Executed verification

- Root and Desktop formatting and root all-target type check passed. The ordinary routes, retained lower-allowance controls, old flight/headroom guards, current and historical migration comparisons, and fractional support transfer passed in the 329-test Rust workspace. Workspace receipt SHA-256 `a00aefa7120dee1d65f53e9a7cb91f60cb087402a194f5adb7cdc35d17e841bd`. The later Desktop-only test corrections left all workspace inputs unchanged.
- Desktop release all-target type checks passed in default and remote modes. Linux release verification against the final candidate passed all 418 default-feature release tests, 12 input batching cases, and the isolated folder picker. Both intentional picker faults were rejected. Linux verification receipt SHA-256 `39e4dd6ab6114b6e275dcfb6d2e4ea783c1fb1ec75c33eddd26df7074a6b8c4a`.
- Exact actual ramp-side change of support was 268.75 mm in a fixed fixture: refusal at a 268 mm physical allowance and success at 269 mm, bidirectionally, with the same ordinary-neighbor graph. It is not a general proof about arbitrary ramps or collisions.

## Native Preview on the exact release

Private headless Sway, Intel Iris Xe, disposable current-format fixture (SHA-256 `309e7afc2c1ff69935d12835c825e171bbfebdea555f40e1d5f4a7ec65805ec8`). The screenshots record the actual Preview Tile Space, North facing and revision 0 after each press:

| Fixture | Normal Up, Up, Down, Down or refusal |
|---|---|
| Steps 0.0 → 0.3 → 1.0 | 11 → 37 → 92 → 37 → 11 |
| Ramps 0.0 → 0.3 → 1.0 | 111 → 137 → 192 → 137 → 111 |
| Steps 0.0 → 0.7 → 1.0 | 211 → 237 → 292 → 237 → 211 |
| Ramps 0.0 → 0.7 → 1.0 | 311 → 337 → 392 → 337 → 311 |
| Direct 0.0 → 1.0 | 411 → 411, reason: “North: elevation difference exceeds step limit” |

Case 1 completed in the first private session. The second case was not attempted there because the observer did not read the Play button. Cases 2–5 were separately run after direct visual confirmation of Play. The fixture remained byte-identical and both editor/compositor sessions were reaped. Native receipts: `13bf890fd0fda71892fb5deab5620da9b98c21ebe510e956dd3d573b83e1002d` and `535ef0d5c1859e639f5a812f9024276442f5cbb35d8b7ef39cec355957fe9631`. This does not cover a physical monitor or touchpad, Lantern Abbey migration, or other #162 acceptance cases.

[Disposable native fixture](evidence/2026-12-22-i126-ordinary-elevation/fixture.json).

## Independent review

- Static review found stale historical expectations when default admission widened and a missing distinction between an empty direction and a painted floor beyond the limit. Reinspection passed the scoped changes: historic assertions keep explicit lower-policy controls, actual existing flight behavior is preserved independently, and the refusal explanation does not replace genuine authored-wall or physical-clearance feedback.
- Final Desktop compatibility correction was independently reconstructed on the exact base and found to affect test code only. The old headroom, teleport and stair assertions remain substantive; the unchanged release binary and the final full Linux result are recorded above.
- Independent guarded repeat on the exact tested tree: 8/8 graded contact, 1/1 fractional support transfer, 4/4 ordinary elevation routes, and 10/10 Desktop Preview live tests (23/23). Receipt SHA-256 `fc14cc6b93b7b5497fd4b906327cf5ed7bc4586bc966aa3487ca3f3a36ea3933`.
- The independent reviewer also checked the hashes and visual contents of the 28 captured frames, actual Tile Space sequence, changed step/ramp foregrounds and refusal message. Return captures match the corresponding earlier views. This scoped PASS does not replace Abbey appearance and migration verification or the remaining #162 work.
