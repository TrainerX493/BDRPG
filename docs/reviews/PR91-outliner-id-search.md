# Outliner Find by ID · PR #91

[PR #91](https://github.com/TrainerX493/BDRPG/pull/91) adds an editor-only Find field. Search by a row's own ID. Filtering can hide a selection, but it cannot make a selection, edit the map, or activate a brush shortcut. This is a slice of [P2](https://github.com/TrainerX493/BDRPG/issues/28), not P2 acceptance. There is no separate search issue to close.

## Independent review

| Round | Reviewed head or trial | Verdict | Disposition |
|---|---|---|---|
| [R91](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7690872729) | `e6c6e99` | PASS WITH FOLLOW-UPS | Corrected the build record and tested clearing to a distant selection and changing maps. |
| [R91b](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7691387021) | `91da01a` | CHANGES REQUIRED | Narrowed the row test to buttons. Preview also displayed the Start text. |
| [R91c](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7692493419) | `71ec97a` | PASS WITH FOLLOW-UPS | The original [evidence and tests](evidence/2026-12-14-outliner-id-search/README.md) remain historical. Search result text received a local contrast correction. |
| [R2](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7713924476) | `d137606` | CHANGES REQUIRED | [Catch the first digit before shortcut dispatch and restore hint contrast.](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7714090694) |
| [R2b](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7714263842) | `bbed670` | CHANGES REQUIRED | [Place the caret before handling new text, stop shortcut leakage and reject excess digits rather than matching a prefix.](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7714389853) |
| [R2c](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7714525896) | `e33ae42` | CHANGES REQUIRED | [Keep split double-clicks from reversing or replacing a digit, clear undo state when leaving an inventory, and repaint the first glyph without the hint.](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7750586497) |
| [R2d](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7750969219) | `04afbf5` | CHANGES REQUIRED | [Replace the original word consistently across redraws, expose rows in a compact Project panel, and distinguish original from current evidence.](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7751540247) |
| [R2e](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7751909875) | `63e9707` | PASS WITH FOLLOW-UPS | [Both behavior fixes confirmed. Label the original captures; defer a possible allocation improvement.](https://github.com/TrainerX493/BDRPG/pull/91#issuecomment-7751922404) |

## Reproduction and limits

- Current comparison: master `73e5bbe0662d4e1e230820d14bc85f2b4829ea5b`, reviewed head `63e97078aa9e416ff2c55d67b838dc15b0f68547`, tree `6c1b11bd09704832d984e34ae30336d56ba5ff06`. Both [desktop](https://github.com/TrainerX493/BDRPG/actions/runs/49658810809) and [workspace](https://github.com/TrainerX493/BDRPG/actions/runs/49658810774) PR jobs checked out trial `7534290eb438cd739bb71b5accbd40d343f68b76` with that same tree. Both matching push checks passed.
- [Earlier captures](https://github.com/TrainerX493/BDRPG/tree/72035e0c850454aa41e715712a210d50fdf3c9bf/branch-local-pr91-review), [earlier implementation checks](evidence/2026-12-15-outliner-id-search/r2d/implementation/README.md) and [independent replay](evidence/2026-12-15-outliner-id-search/r2d/reviewer/README.md) preserve R2d, including reproductions of the earlier order and reset regressions.
- [R2e implementation checks](evidence/2026-12-15-outliner-id-search/r2e/implementation/README.md) and [independent replay](evidence/2026-12-15-outliner-id-search/r2e/reviewer/README.md). The stock copy test now locates the focused destination input. Find made the prior global text-field selector ambiguous behind the dialog. No copy behavior or assertion changed.
- [Paired native captures](https://github.com/TrainerX493/BDRPG/tree/e16090053ec003b556a210147cc00097ef1c8e79/branch-local-pr91-review-r2e) at 1280×720 1× and 1366×768 1.5×. The dark Outliner accepts `01`, filters to four object kinds, and leaves Tile Space #2 selected until a deliberate choice. Dark and light Map List stills cover startup only. The timed native `12` check ran once per scale. Deterministic input tests, not physical timings, distinguish the double-click and intervening-redraw cases. Test-harness CPU times are not native latency.
- R2d-L2: the original README now distinguishes the record through `71ec97a` from later changes to Find and `shortcuts.rs`. This documentation label was not in the code review. R2e-S1: exact misses on dense maps still reserve full-list capacity. No material stall was demonstrated. Profile before changing allocation, and preserve heading totals and Clear revealing a distant selection. No Critical, High or Medium finding remains.

Checkpoint: `checkpoint/pr91-outliner-id-search`. The integration record changes only review documentation and replay files. The original branch and evidence retain their history.
