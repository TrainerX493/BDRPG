# R1 resolution · Stage 1 P1 kernel stabilization

Review: [R1-stage1-kernel.md](R1-stage1-kernel.md) on `3ed9832` (verdict CHANGES REQUIRED, no Critical/High). Corrections are on branch `stabilize/p1-checkpoint-recovery`.

| Finding | Severity | Resolution |
|---|---|---|
| M1 unbounded stair flights | Medium | Fixed. `Dimensions::validate` bounds every length to `MAX_DIMENSION_MM` (100 000) and requires `step_mm ≥ 1`; loads go through the same check. `stair_flight` rejects more than `MAX_STAIR_RISERS` (1024) before allocating. Tests: `dimensions_reject_unbounded_or_zero_lengths`, `stair_flights_are_capped_at_the_maximum_riser_count` (exactly 1024 succeeds, 1025 and 100 000 are `InvalidStairRun` within 5 s). |
| M2 compile scaling | Medium | Deferred with evidence as audit row A13. No editor recompiles per edit yet (P2); the reviewer's numbers and a completion criterion are recorded. |
| M3 positional v1 regression | Medium | Fixed. `MapRecords.spatial` defaults to absent; the migration version probe mirrors the manifest's field order and skips unneeded fields, so named and positional manifests are understood. Tests: `positional_v1_opens_backs_up_and_saves_in_named_form` (fails without the fix), `positional_v2_manifest_is_replaced_without_a_backup`. |
| M4 exterior walls block stairs | Medium | Deferred as a design decision (audit A14). Current behavior is documented in ARCHITECTURE.md and pinned by `generated_exterior_walls_block_a_stair_until_both_edges_are_opened`. |
| M5 contradictory docs | Medium | Fixed in DESIGN-DECISIONS.md (0.20 m walls, stair records), ARCHITECTURE.md (graph links come from authored records; stair run rules, support gap, exterior walls), ROADMAP.md (P1 status). The DATA-MODEL positional claim is true again after M3. |
| L1–L3, S1, S2 | Low/Suggestion | Deferred to audit A15. |
| L4 walk.rs formatting | Low | Fixed: long match arms split so rustfmt formats them; no source line in src/tests/examples/fixtures exceeds 100 columns except one format string in examples/history_cost.rs. |
| L5 missing regression tests | Low | Partly addressed by the M1/M3/M4 tests; remaining cases listed in the R1 report are a follow-up ticket. |

## R1b reinspection and follow-up

[R1b](R1b-reinspection.md) on `141f95a`: **PASS WITH FOLLOW-UPS**. M1, M3, M5 and L4 resolved; M2, M4 and the Low deferrals accepted. New findings and their resolution:

| Finding | Severity | Resolution |
|---|---|---|
| N1 per-map stair cost | Medium | Fixed and reinspected by R1c (100 coincident capped flights: 116.5 s → 0.089 s). Superseded in detail by the R1c F1/F2 correction below. |
| N2 untested load guards | Low | Fixed; R1c mutation-tested both guards. `malformed_spatial_payloads_are_rejected_on_open` covers `elevation_mm` 100 001, `step_mm` 0, `spatial` null and absent in a v2 map. |
| N3 untracked L5 | Low | Tracked as audit A16 with a per-case completion criterion. |
| D1 stale specialist evidence | Low | Spatial bullet marked historical; desktop bullet updated with the 2026-12-05 window evidence. |
| D2 ROADMAP P1 | Low | Lists all open P1 rows and a next acceptance check. |
| D3 DATA-MODEL bounds, A15 criteria | Low | Bounds and derived stair limits documented; A15 has a completion criterion. |
| S1 A14 deadline | Suggestion | Adopted: the decision is required before P2 stair authoring ships. |
| S2 positional round-trip test | Suggestion | Recorded in A16. |
| S3 version-2 message | Suggestion | Deferred (A15 scope). |

## R1c reinspection and follow-up

[R1c](R1c-reinspection.md) on `9794096`: **PASS WITH FOLLOW-UPS** (N1, N2 resolved; one new Medium).

| Finding | Severity | Resolution |
|---|---|---|
| F1 budget rejects valid stairs silently | Medium | Fixed. Budget exhaustion reports a distinct `Obstruction::StairBudgetExceeded`; geometric failures keep `InvalidStairRun`. Capacity (about 341 one-storey flights at defaults), ordering and non-local displacement are documented in ARCHITECTURE.md, DATA-MODEL.md and A13. Making separate flights scale (index or bounding-box pre-filter) and limiting the budget to overlapping flights is A13's completion criterion. |
| F2 first-fit misdescribed | Low | Replaced with a prefix rule: after the first valid run that does not fit, every later enabled run is refused. Pinned by `stair_budget_uses_a_prefix_rule_in_transition_order` (an invalid run spends nothing; a later 24-riser run that would fit is refused). |
| F3 over-budget flights fully derived | Suggestion | Fixed. Validation and sizing (`stair_plan`) precede construction; an over-budget plan is refused before allocation. |
| F4 A13 understated the sweep term | Low | A13 reworded with R1c's measurements and the persistence/compatibility note. |
| F5 tracking wording | Low | A03 cites the budget and its review state; A16 enumerates R1 L5's malformed payloads and the positional v2 case; S3 added to A15; TEST-PLAN cites R1c. |
| F6 `is_err()` only | Suggestion | Fixed. The load-guard test asserts `InvalidDimensions` or "unsupported cardinal version 2". |
