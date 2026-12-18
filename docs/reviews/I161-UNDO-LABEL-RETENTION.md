# Undo retains one revision label per retained snapshot

[PA-E7](https://github.com/TrainerX493/BDRPG/blob/6686a5128b500c3e47ff4831028d74fa8e93cc8d/docs/reviews/2026-12-15-project-audit.md#L74), tracked under [#161](https://github.com/TrainerX493/BDRPG/issues/161), is a private bookkeeping difference, not an observed Undo/Redo failure. The kernel evicted old snapshots at its existing 50-step limit, but Session kept their revision labels. After a changed edit, Session now trims only the old labels in excess of that map's actual retained Undo depth. Existing revision numbering, snapshot order, Redo and saved data are unchanged.

The pre-existing [Floor cap check](I161-UNDO-CAP.md) and [two-map boundary check](I161-HISTORY-READBACK.md) observed publicly reachable history, not private label counts. The extended Floor fixture keeps its old assertions and also checks exact ordered private labels at the cap, on exhaustion, and through Redo and a new branch. The public row at the oldest retained label still contains the original tile and reserved next ID.

## Executed author checks

- Base `d395f0b3f6b21a2daa397a487814e35654b6f953`; local source/test checkpoint `2c5bf851b48f4239d5f871ad37230a894605afda`, tree `0a5335716270327ca6239c07e041e32263f5759c`.
- Rust `1.100.1 (20ddd0171 2026-11-25)` and Cargo `1.100.1 (3acc79c0c 2026-11-05)`. `Cargo.lock` SHA-256 `ca6caa9a48a46a5e47fae38cf809ee08d2c017bf723ebc6205f76ee909ea3313`.
- Native debug, default package configuration, `RUSTFLAGS=-D warnings`, `cargo test --locked --offline -j 1 -p editor-model`, only the selectors below with `-- --exact`. Each ran one test, passed and exited zero.

| Target | Exact selector |
| --- | --- |
| `--lib` | `tests::undo_cap_keeps_the_oldest_retained_revision_across_a_branch` |
| `--lib` | `tests::validated_no_op_keeps_revision_observations_and_redo` |
| `--lib` | `tests::floor_history_retains_ids_across_no_op_rejection_and_branch` |
| `--lib` | `tests::wall_height_branch_clears_only_its_maps_redo` |
| `--test wall_height_saved_baseline` | `changed_wall_height_can_restore_saved_without_clearing_a_dirty_peer` |

Combined raw log SHA-256 `6ab1472c997d707d48d4457102b88b0e854fabfc1c3ad7ca6dc560a37b7bdad4`; per-selector logs and exit statuses are retained privately. Formatting for the three touched Rust files and `git diff --check` also passed.

No before-side run of the extended fixture, heap measurement, live editor run, release or wasm build, or proof check was performed for this patch. This is finite author evidence, not independent sign-off or a claim that all of #161 is complete.

## Executed independent checks

Independent review R1 returned **PASS** on the same source/test checkpoint `2c5bf851b48f4239d5f871ad37230a894605afda` (tree `0a5335716270327ca6239c07e041e32263f5759c`) and the original receipt-only commit `b4e881aa71544b5750ab2fb5d84469b20b45711e`. A separate private Linux checkout and fresh build ran the cap/private-label, peer Redo and disposable Saved-baseline selectors from the table above with Rust/Cargo 1.100.1 and `RUSTFLAGS=-D warnings`. Each ran exactly one test, passed and exited zero.

Independent combined raw-log SHA-256: `e5bbbe50a63d6bdb68399fdde633996505a965b122d2ddfe67a655cf14ae2cd3`. These checks do not cover a before-side run of the extended test, native UI, security behavior, proof checking or heap use. The refresh onto `a67690423a8c8f2b2ce9af225fa80505613d515e` was verified by source and lockfile byte comparison only; it was not a new test run.
