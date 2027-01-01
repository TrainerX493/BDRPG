# #382 — actual mixed-owner numeric opening investigation

**Investigation only**, on exact master `061a103838f2ec7fe470fb7b27e3b6b3783a0945`. The retained conservative #261 owner decision is unchanged; no product code, saved schema, authoring rule, production policy or implementation PR. Test-only isolated scratch instrumentation, not an OS-driven IME test, exercises the real primary Bevy WindowEvent + typed producer and pinned stock/ordered input adapter, and independently constructed ordered egui controls in the actual full editor routing harness. Observations verify the adapter's exact event vector and no interruption before the real UI, inspect actual numeric focus/draft and earlier Find query, and compare full Dungeon/revision/history before deliberate edits. Floor first paint is also checked against a fresh single ordinary stroke's entire Dungeon, with old floors and boundaries preserved.

## Actual result

Both raw and independently ordered arms agree exactly throughout. Default wall starts 1.2 (3000mm); floor starts 0.0. Nonempty standalone IME prefix `9`, fresh opening click press/release, then distinct suffix `1.5` or `0.63`. In wall there is no second visible editable owner under the modal; in floor the existing visible Outliner Find field is genuinely focused for the prior-owner cases. All settled target fields focus, no authoring or revision change occurs before deliberate Apply/Enter/paint.

| Schedule | Wall (unowned prefix) | Floor (no old owner) | Floor (prior Find) |
|---|---|---|---|
| Suffix only after opening click | 1.5, Apply 3750mm | .63, deliberate paint .63 | Find empty, .63, deliberate paint .63 |
| Prefix only before click | 1.2, Apply disabled | 0.0, deliberate paint 0.0 | Find `9`, 0.0, deliberate paint 0.0 |
| **Prefix + click/release + suffix in one batch** | **1.2, Apply disabled** | **0.0, deliberate paint 0.0** | **Find `90.63`, 0.0, deliberate paint 0.0** |
| Split all three updates or split prefix then opening/suffix | 1.5, Apply 3750mm | .63, deliberate paint .63 | Find `9`, .63, deliberate paint .63 |
| Additional competing secondary press/release in same batch | 1.2, no Apply; fresh recovery 1.5 | 0.0, fresh recovery .63 | Find `90.63`, 0.0; fresh recovery .63 |

Every deliberate successful Apply or fresh paint is exactly one transaction; disabled wall Apply is not clicked. Ambiguous negative captures show no model/history/selection/palette retarget from the mixed gesture, followed by separately fresh recovery. Do not conflate a deliberate paint using visibly unchanged elevation with an automatic or unauthorized model edit. The verified, otherwise ordinary mixed opening loses the later valid numeric suffix; with real prior Find, the earlier text field additionally consumes that suffix out of ownership order. This is new measured evidence of the previously source-derived limitation, not an assumed OS IME reproduction or a regression claim against a historical binary.

## Provenance and reproduction

- Original scratch patch: [original-scratch.patch](original-scratch.patch), SHA `d5554f2e45ec908e6b63cf9f3b842126289d683cefbbe62974268ce47354bcde`. Exact one pinned guarded cold release test command completed in 426.34s, exit101: **wall named test PASS** (12 arms), floor fixture alone failed before mixed target input because literal accessible `Floor` did not include the right key hint. [Actual normalized wall observations and original floor setup failure](wall-observations.txt).
- One independently reviewed narrowly authorized floor-only follow-up corrected only the scratch button lookup to actual `Floor` + its real keymap hint, as pinned egui concatenates button text atoms. [Corrected scratch patch](corrected-floor-scratch.patch), SHA `09579b31df0eedc0907e76025c18ee47a6ef7f00f760809354eab0b52a534c9b`. Same normally initialized target, distinct new actual compiled test artifact, original actual executable independently preserved. Exact floor-only guarded command completed in 44.35s, exit0, **all 24 floor arms PASS**. [Actual normalized floor observations](floor-observations.txt). No repeated wall execution.
- [Exact compact receipt](receipt.json) records both command scopes, source/actual compiled artifact/log/marker/build-stamp hashes, resource floors and terminal results. All private originals preserved. No extra local execution or full verification gate; this is evidence for a behavior question, not integration-ready production code.

To reproduce in a disposable clean worktree of the base above, apply the original or corrected test-only patch as appropriate. Use repository pinned ordinary locked/offline Rust and normal resource/serial guards, and run only the matching named release test (see receipt). Do not apply either patch as production implementation.

## Owner choice for later work (not yet approved)

- Keep the current conservative rule: same documented limitation, no authoring rule change.
- Recommended narrow candidate: only a genuinely verified fresh opening with clearly owned post-release standalone IME Commit and either a proven prior Find text owner or no editable owner. Preserve an earlier owner's prefix (Find `9`) and don't allow it to reach the new field; reserve just the later valid suffix (new numeric 1.5 or .63). Reject ambiguous gesture/focus, prior live composition, intervening Tab/Escape/other actions, map/prompt/session change and unrelated ownership. Validate against split and raw controls, no general reorder or same-owner interrupted-composition change.
- Broader keyboard/pointer ownership segmentation across other field types/lifecycles would need independent product scope and safety review. Do not assume it from these observations.

No policy change has been authorized by #382 or this report.
