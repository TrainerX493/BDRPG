# Editor elevation units

[PR #117](https://github.com/TrainerX493/BDRPG/pull/117) changes editor units and Preview guides, not the underlying geometry. Base `b80ad6d1`. [#28](https://github.com/TrainerX493/BDRPG/issues/28) remains open. Checkpoint: `checkpoint/i28-elevation-units`.

| Round | Commit | Verdict | Record |
| --- | --- | --- | --- |
| R1 | [`555b4f08`](https://github.com/TrainerX493/BDRPG/commit/555b4f08702daa04cc64f09493e2ca348c986448) | CHANGES REQUIRED | [Review](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7752996109) · [Response](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7753622812) |
| R1b | [`1fc4fc0c`](https://github.com/TrainerX493/BDRPG/commit/1fc4fc0c81da3c5b5c359b495a9655043a1a9e1b) | CHANGES REQUIRED | [Review](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7753883525) · [Response](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7754379161) |
| R1c | [`150b4381`](https://github.com/TrainerX493/BDRPG/commit/150b43818c507888577b02bae76164220aa24236) | CHANGES REQUIRED | [Review](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7754629267) · [Response](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7755193004) |
| R1d | [`b822c695`](https://github.com/TrainerX493/BDRPG/commit/b822c695a7dd3b26f2ff38ac5d36fe94a5409bd8) | CHANGES REQUIRED | [Review](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7755453195) · [Response](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7756010542) |
| R1e | [`f8d30eb6`](https://github.com/TrainerX493/BDRPG/commit/f8d30eb66b1ddd857a077a91a732fde8766625ea) | PASS | [Review](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7756301637) · [Response](https://github.com/TrainerX493/BDRPG/pull/117#issuecomment-7756324515) |

R1 found two ways to place the wrong floor: the first minus sign could disappear, and a pointer press with Up and Tab could use the old draft or ignore invalid precision. A disabled control also accepted accessibility changes. The correction keeps the first text on the intended click, resolves the edit before the stroke and checks whether the widget is enabled. The original [diagnostic replay](evidence/2026-12-15-i28-elevation-units/r1/reviewer/) prints observations, not a pass/fail verdict.

R1b verified the original cases and found two more. A focused checkbox or Find could take the next field’s minus sign, and typing a number with Tab or Enter on click release could discard the number or trigger Fill. The next correction reserves the typed value for the clicked field, commits before navigation and lets the native controls move focus on repaint. [Reproduction](evidence/2026-12-15-i28-elevation-units/r1b/reviewer/).

R1c verified the original cases but found two more inherited timing problems. Two distinct Tab presses could skip a focus move and put Space on the map’s Exterior walls setting instead of the Smooth brush preference. A cancelled digit could also trigger Fill. [Navigation, Escape and units diagnostics](evidence/2026-12-15-i28-elevation-units/r1c/reviewer/).

The R1d correction hands the first Tab to the native focus order when the click opens Elevation. Two forward presses now reach Smooth, and the original cancellation probe no longer activates Fill. Shift+Tab then Tab still depends on whether an intervening redraw occurred, just as it does in the ordinary control. This is not a change to the editor’s global Tab order.

R1d also found that cancelling on a second press in the focused field could still select Fill. A separate click could then erase three connected floors. Conversely, the opening click could drop a genuine Wall shortcut after Escape. [Cancellation diagnostics](evidence/2026-12-15-i28-elevation-units/r1d/reviewer/).

The R1e correction keeps text before Escape with its field during a second press there or a pending canvas press. In the three-floor regression, the next click leaves all three floors and the revision intact. A genuine shortcut after Escape goes to the ordinary key handler. Both regression tests failed on the preceding pin.

The independent reviewer reran the previous probes on six source pins, checked 240 new timing cases and caught all 22 mutations. The 52 guide samples in the public captures were within 0.57 px of the recorded projection. The independent editor build and the capture build carried the same clean source stamp but had different executable hashes. Both fixture generators and their output matched byte for byte. This is not a claim of reproducible editor binaries. All eight findings are resolved. No fixes or deferrals remain for this change.

[Native pairs and exact replay](https://github.com/TrainerX493/BDRPG/tree/510c79ce718509bcd38510d69bcfa39663ea43fb/branch-p2-i28-elevation-units): the 3 m deck reads 1.2, the 1 m landing reads 0.4, and the default 25 mm tick still reads exactly 0.01. The two 125 mm rises now span a single 0.1 interval. Separate rulers span ten intervals over 2.5 m and 3 m. The nine original tour traces (378 samples per build) and all 16 fixture and script inputs matched byte for byte. Four more stills per build check the signed and fractional displays and the two named landmarks. These captures freeze input.

A separate [native smoke](evidence/2026-12-15-i28-elevation-units/r1e/pointer.txt) used an empty synthetic map at 1280×720 with 1× UI and 1366×768 with 1.5× UI. At both scales one Floor stroke made one unsaved revision, and pan and zoom changed the view without advancing it. These isolated Sway runs do not measure physical monitor scaling, touchpad behavior or live typing.

[First candidate checks](evidence/2026-12-15-i28-elevation-units/r1/implementation/) · [First correction](evidence/2026-12-15-i28-elevation-units/r1b/implementation/) · [Second correction](evidence/2026-12-15-i28-elevation-units/r1c/implementation/) · [Third correction](evidence/2026-12-15-i28-elevation-units/r1d/implementation/) · [Final checks](evidence/2026-12-15-i28-elevation-units/r1e/implementation/) · [Independent replay](evidence/2026-12-15-i28-elevation-units/r1e/reviewer/).
