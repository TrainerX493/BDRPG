# Ordinary graded floors: earlier failures and corrections

[PR #111](https://github.com/TrainerX493/BDRPG/pull/111) covers the requested tenth-level floors, the stepped/smooth choice and a create-only first save for data that needs cardinal v3. It does not close the editor roadmap. No new proof claim follows from these Rust and desktop checks.

## First review

Candidate [8927b57b](https://github.com/TrainerX493/BDRPG/commit/8927b57b695cff70c757e132d9d7af97ec0837b5) on a553bb85, tree `6d8a5aa042e55fd5ed1c91bdaaa71c7055a3e00b`. [Pinned captures, blank source and 55-frame replay](https://github.com/TrainerX493/BDRPG/tree/0282dd43aec8196b3a1f3a63beb767dafec05e8d/branch-p4-ordinary-graded-floors). Hosted [workspace](https://github.com/TrainerX493/BDRPG/actions/runs/49407931038) and [editor](https://github.com/TrainerX493/BDRPG/actions/runs/49407931060) checked out baa11f0d, the expected trial tree. The independent review found three blockers even though the ordinary suites passed.

| Review | Finding | Required control |
| --- | --- | --- |
| [Kernel · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7716045576) | K1 High: roundoff could block a just-fitting route or allow a real overlap. | Both directions and translated origins, including a tiny positive overlap at X = 2,147,483,645. |
| [Kernel](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7716045576) | K2 High: a proposed ramp could obstruct an existing flight at its arrival or interior. | Check the actual swept space in both orientations. Distinguish a clear underpass from a low overhead tread. |
| [Editor · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7716183985) | UI-1 High: the first click after typing an elevation could paint or fill at the previous height, even with a warning. | Check Floor and Fill directly after typing, without Enter. The reported height is not proof of the actual tile. |
| [Project · pass with follow-ups](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7716029152) | S1 Medium: a protected v3 header was called unreadable. S2 Low: a long folder spelling could fit but not fit its manifest. | Pure v3 refusal classification; verify the entered path works for the complete filename before publication. |

## Second review

Candidate [b8a474c](https://github.com/TrainerX493/BDRPG/commit/b8a474cdf9f19573587e54a246f96527f400d4f3), tree `19919823a18860db8ceb5cfa33133cda61848115` on the same base. [Answer to R1](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7717071295) and [111 archived evidence files](https://github.com/TrainerX493/BDRPG/tree/7f0ab37d5ad5e443a1184f64739165073f565b09/pr-111). The first implementation had two short rises and a real flat over the middle floor. The revised requirement was a continuous equal-rise incline through the three authored centers, supported poses throughout, and straight tops on both generated walls in either finish. Neither height, floor ID nor collision can be inferred from color.

| Review | Resolved | Remaining |
| --- | --- | --- |
| [Kernel · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7717277784) | K1, K2. Checked 288 roof cases, 144 flight cases and 23,120 footprint samples. | K1b High: profiled travel could arrive at a flat tile that the ordinary solver said could not be occupied. The reverse error allowed a tiny overlap. Synthetic custom surfaces, not a demonstrated desktop failure. |
| [Project · pass](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7717288717) | S1 and S2. The known format stays protected. The new copy reopened at a 4,095-byte manifest path. Longer paths failed before encoding. | No storage finding. A failed final parent sync can leave a complete copy with unconfirmed durability. No power-loss or later-save result. |
| [Editor · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7717347474) | UI-1. Verified authored Floor and Fill heights at both scales. Eight Preview regions matched; the live approach and scripted stops agreed. | UI-2 Medium: Up and Down adjusted the previous value when a typed height had not been committed. TEST-1 Medium: the tape test treated object-key order as motion data. |

The local default gates passed. The [hosted workspace](https://github.com/TrainerX493/BDRPG/actions/runs/49416837340) passed at trial `e7492d6d`, but the hosted editor failed [on that trial](https://github.com/TrainerX493/BDRPG/actions/runs/49416837385) and [on push](https://github.com/TrainerX493/BDRPG/actions/runs/49416826947) at the same regression assertion. [The pair of independent tapes](r1b/ui/README.txt) reproduces both hashes with a change in object-key order alone.

The centered approach did not settle the wall-to-floor contact. The next visual check also had to inspect both seams obliquely, restore two alternating floor colors and keep the same inclined plane.

## Third candidate

Candidate [5679293a](https://github.com/TrainerX493/BDRPG/commit/5679293a65d02e9c6f0bb827dcc42a39bdfb783e), tree `5fe0985a7bd86c188aa1aeeb49bfe994092ed749`, on the same base. [Answer to R1b](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7717959195) and [the 35 matched pairs](https://github.com/TrainerX493/BDRPG/tree/9cd3ec06b4815c4616c8fa468f91f7f4886279ab/pr-111) include the earlier failed checks, two-color ramp contacts from both directions and the first-copy result.

All four [hosted job checkouts](r1c/hosted.json) passed. The push checked out `5679293a` and the PR jobs used `37746cc0`, whose parents were exactly `a553bb85` and `5679293a` and whose tree matched the candidate. The [legacy regression](r1c/editor.md) now ignores only object-key order. This does not change production serialization or imply that the original failed jobs passed.

- [Kernel · pass](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7718117862) confirmed standing and movement agree on the affected stops, including the old R1b seam reproducer and all 216 new seam maps.
- [Scene · pass with follow-ups](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7718180573) confirmed both former 75 mm wedges are gone. SC-1 Low: a shared projected wall edge could still show individual floor-colored pixels. The exact centered texture samples and mirrored controls are in [the replay](r1c/independent-scene/README.md).
- [Editor · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7718383391) verified the earlier typed controls and both legacy tapes. UI-3 Medium: typing 3.1, pressing Up, selecting all, then typing 6.0 could leave 6.1 instead of 6.0. [The 96-case input replay](r1c/independent-ui/README.md) separates update timing from event order. This is an actual visible and authored data difference, not a discrepancy between the field and the map.

## Fourth candidate

Candidate [73958d1a](https://github.com/TrainerX493/BDRPG/commit/73958d1ac9c7d2cc64c04b100cf22e28165a8de9), tree `a9f3835f00066bd7c50b2553aaae4805c2b273a4`. [Answer to R1c](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7719025209) and [53 matched pairs](https://github.com/TrainerX493/BDRPG/tree/f79e6db28991926675b06968ef21c87769b61904/pr-111). Download each of the two new report folders in full for local viewing. They refer to the same PNGs as the PR, without duplicate inline copies.

- [Scene · pass](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7719039892). The shared wall and floor edge was covered in every case where the earlier oracle reported a hole. The [independent comparison](r1d/independent-scene/README.md) includes the first strict comparison and the explanation of all 301 differences in 380 additional views. No production change was needed for this classification. The standard-size centered window actually changed ten pixels and the larger diagnostic changed three. The PR captions round both to 0.00%. The two obliques stayed identical. On a separate southbound run all 16 walks visited the right floors, including the return. The checker verified 282 application frames in total.
- [Editor · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7719247985). Both display scales reproduced UI-4 Medium. With 0.0 selected, Down then 1 painted 11, even with pauses between keys. After typing 9.9, Up then Backspace then 4 left invalid text instead of 10.4. UI-5 Medium: starting from 3.1, Up then Tab in one update painted 3.1 instead of 3.2. Selecting all and typing 6 before Tab in the same update also left 3.1. The earlier 96 ordered cases all passed. The [input replay](r1d/independent-ui/README.md) documents the two new failures and distinguishes deterministic widget updates from native timing.

All four [hosted jobs](r1d/hosted.json) passed on the candidate and its trial merge `c2cc56a8`. The automated checks at that revision did not prevent the two editor failures above.

## Fifth candidate

Candidate [25d7969a](https://github.com/TrainerX493/BDRPG/commit/25d7969a9f6edc0cfc75e5de2aaf2cff41c80c6d), tree `d815a8d34cc42edcd510ea37ba3a256c17e18e36`. [Answer to R1d](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7719940304) · [Hosted results](r1e/hosted.json) · [Independent replay](r1e/independent-ui/README.md).

[Editor · pass with follow-ups](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7720068524). Both selection and Tab fixes passed, but UI-F1 still let an earlier Space or Enter change Exterior walls when leaving Elevation. A submitted nudge or replacement could also disappear on the same key batch. This is a keyboard-delivery bug, not a native Tab recording. The [next correction](r1f/keyboard/README.md) keeps edits and navigation separate.

## Sixth candidate

At the preliminary parent `868401fe`, a caller could present a save binding for a different model. [Initial inspection · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7723122704). The three [original replacements](r1f/identity-early/README.md) were real writes to disposable projects, not just predictions from the API type. This did not demonstrate a route through the editor. [Ownership check and replay](r1f/pairing/README.md).

The first combined run (`0f17ff51`) stopped after [176/177 desktop checks](r1f/first-gate.txt). The test was activating the newly placed Band label instead of Exterior walls. Only that [test](r1f/palette/README.md) changed before the [green stock run](r1f/worker-gates.txt) at `eaf915fa`. [Response to both findings](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7723188096).

Independent storage [passed in scope](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7723131847) on `eaf915fa`. In two runs, all 21 wrong bindings refused with identical evidence and no byte changes. The [reviewer](r1f/independent-storage/README.md) also checked 106 tests, five simulated failure points and the earlier three mispairings. This was code and supplied-capture review, not native operation by the storage reviewer.

[Editor · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7723137669). With a Manual camera and a resized sidebar, entering −11.7 and clicking the visible square could create a floor one square north. A first Fill in a bounded hole could remove the existing northern floor instead of filling the hole. Reversing the height transition could shift a target south. The stored tenth was right; the cell was wrong. The [independent check](r1f/independent-ui/README.md) reproduced both the geometry error and the real editor action. There is no hosted result for this intermediate build. It stayed local pending correction.

## Seventh candidate

[Targeting correction](r1g/README.md) on `9e7f3722` kept the pressed cell stable. [Editor · changes required](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7723142622). A pending −11.7 draft left an empty Band 0 grid visible. A first Fill could remove an entire occupied square of nine floors when the same apparent hover could also mean an addition. The [independent reproduction](r1g/independent-ui/README.md) includes the Enter control and the same-band 0.5 → 1.4 case. This build stopped before a full reinspection or hosted check. [Answer to prior findings](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7723188096).

## Eighth candidate

[Occupancy preview and verification](r1h/README.md) · [Hosted results](r1h/hosted.json).
