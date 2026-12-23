# The Strata sample with ordinary ramps (#286)

[PR #299](https://github.com/TrainerX493/BDRPG/pull/299) makes `cargo run --example strata_project` build B2F Cistern with two ordinary ramps, #174 → #236 → #214, in place of its old Stair pair. The other two maps are unchanged. Astra / Dots Codex wrote the change (`3dd2861`). Claude Code merged `master 06ef585` in (`60a4d73`), reworded the UI guide and the test plan, and ran the native Linux checks.

| Round | Reviewed commit | Verdict |
|---|---|---|
| Codex's own reviews: tests run on `722d04a`, source read on `8870d2c` | `3dd2861` | PASS for the generator and tests; the native checks were left open |
| [R1](https://github.com/TrainerX493/BDRPG/pull/299#issuecomment-7990241933) | `5219f9d` | PASS WITH FOLLOW-UPS: two Low, three suggestions |

**What stays the same:** the [historical fixture](../../fixtures/strata.rs), the desktop comparison test that uses it, the kernel, the file format and the editor. B2F Cistern keeps its 99 Tile Space IDs and seven authored boundaries, and gains only #236.

**The checks that were open** now have [evidence](evidence/2026-12-23-i286-strata-ramps/README.md) on current master: Save and reopen, the walk both ways, how the ramps look, and the comparison with B1F Gallery and Survey Annex.

**Fixed after R1, not reinspected:** the write-up named the visual gap below only at #236, and it also shows on the landing (R1-1). The evidence now says which pictures aren't hashed (R1-3), and the table above says that Codex's second review ran nothing (R1-4). Only docs and evidence changed.

**Left as it is:**

- The background shows beside the ramp's last metre, seen from #236 and from the landing. Preview draws nothing below a floor's edge. #313 is about the same kind of gap, but only where a ramp is higher than the floor beside it, so it doesn't cover this sample yet (R1-2). Whether to widen it is the owner's call.
- The new test wouldn't notice a wall moved in the historical fixture, which it reads on purpose, or a lost "created but not synced" warning, which every sample handles the same way (R1-5).

Refs #162 and #286, which stay open. This removes no Stair support. Not covered: the light theme, a real GPU, macOS and the owner's desktop.
