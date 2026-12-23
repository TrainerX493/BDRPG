# The Strata sample with ordinary ramps (#286)

[PR #299](https://github.com/TrainerX493/BDRPG/pull/299) makes `cargo run --example strata_project` build B2F Cistern with two ordinary ramps, #174 → #236 → #214, in place of its old Stair pair. The other two maps are unchanged. Astra / Dots Codex wrote the change (`3dd2861`). Claude Code merged `master 06ef585` in (`60a4d73`), reworded the UI guide and the test plan, and ran the native Linux checks.

| Round | Reviewed commit | Verdict |
|---|---|---|
| Codex's own review, on `722d04a` and `8870d2c` | `3dd2861` | PASS for the generator and tests; the native checks were left open |
| R1 | pending | |

**What stays the same:** the [historical fixture](../../fixtures/strata.rs), the desktop comparison test that uses it, the kernel, the file format and the editor. B2F Cistern keeps its 99 Tile Space IDs and seven authored boundaries, and gains only #236.

**The checks that were open** now have [evidence](evidence/2026-12-23-i286-strata-ramps/README.md) on current master: Save and reopen, the walk both ways, how the ramps look, and the comparison with B1F Gallery and Survey Annex.

**Left as it is:** halfway up, at #236, the background shows under the edge of the landing on both sides of the ramp. Preview draws nothing below a raised floor. #313 holds the same question for Culvert Crossing.

Refs #162 and #286, which stay open. This removes no Stair support. Not covered: the light theme, a real GPU, macOS and the owner's desktop.
