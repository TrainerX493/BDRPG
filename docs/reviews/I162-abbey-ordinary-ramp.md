# Lantern Abbey's current generated sample uses an ordinary ramp

Refs [#162](https://github.com/TrainerX493/BDRPG/issues/162) and [#286](https://github.com/TrainerX493/BDRPG/issues/286), neither closed. This changes the current sample, not the editor, the signed laws, or the historical Stair fixtures. New samples use a fresh marked graded folder. Existing folders are not replaced.

| Review | Pinned source and verdict |
|---|---|
| Generator and actual preview, reinspection on current master | Base 161eb942008304df0c11c6f75928e3dd3b191586, staged source tree 757d226e93d41777b7fe14c8092ce5aadc44edd9, SHA-256 e2b76e43343b867bb8057d23832ab4a9b3f0ce629c22a227fa5d1b29cfc3680d. [Independent bounded PASS and exact receipts](https://github.com/TrainerX493/BDRPG/blob/44c84619263bfbceb3154702bf1d08323075007a/branch-codex-162-abbey-ordinary-ramp/independent-review.md). |

The fresh output preserves all 158 Tile Spaces, 196 boundary records, the door and intentional openings. The ordinary approach crosses #196 to #173 and back without legacy Stair transitions. Author and independent generator/CLI tests and actual Preview passed; the Smooth-off control failed at the asserted missing Smooth flag after compiling. The bound Save/reopen case was exercised in the focused tests; native Play on the generated file was read-only. Small dark slivers are visible along the ramp sides. The standard 82-frame scripted take also passed, separately from actual input.

[Original captures, exact fixture, and route summaries](https://github.com/TrainerX493/BDRPG/tree/44c84619263bfbceb3154702bf1d08323075007a/branch-codex-162-abbey-ordinary-ramp).
