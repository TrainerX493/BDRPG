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
