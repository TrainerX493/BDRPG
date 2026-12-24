# Preview look limits, and when the view faces forward (#133)

[PR #343](https://github.com/TrainerX493/BDRPG/pull/343) adds your own limits for looking up and down and a choice of when a turned view comes back: when you let go (the default, as before), when you walk or turn, or on a key (**V**). [I133.md](I133.md) covers the fixed limits of PR #149.

**Owner decisions (2026-12-23):** when the view returns on walking, **Up** turns to the side in view and steps there. If that side is blocked it still turns, and nudges the wall.

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/343#issuecomment-7992061469) | `fb90bcf` | PASS WITH FOLLOW-UPS: five Low |
| [R2](https://github.com/TrainerX493/BDRPG/pull/343#issuecomment-7993196752) (new reviewer, last changes only) | `1af5455` | CHANGES REQUIRED: one Medium, two Low |
| [R3](https://github.com/TrainerX493/BDRPG/pull/343#issuecomment-7995164485) (new reviewer, last changes only) | `7b63350` | PASS WITH FOLLOW-UPS: two suggestions |

**Fixed after R1 (`6f50f22`):** Esc goes back to the limit before typing (F1), a quick second press keeps easing the view (F2), the **V** hint and the guide match (F3, F4), three behaviours got tests (F5), and turns sweep the short way round (F6).

**Updates:** `c33cf26` merged master with #299 before R1, and `1af5455` merged #295 after it. Neither had a conflict.

**Fixed after R2 (`3cf4d19`, `480236d`, `7b63350`):** two quick taps on **Up** toward the side in view swung the view up to 90° past it, which the fix for F2 had caused (R2-F1, Medium). The test now checks the drawn view, and the two breakages that proved nothing were corrected (R2-F2). The click that closes the menu no longer paints, or resumes a paused walk (R2-F3).

**Changed after R3:** only a test, which now closes the menu with the press and release in separate updates too (R3-F2).

**Left as it is:** a drag made and let go within one step, then a press into a wall in its last moments, brings the view back almost at once, by as much as 122° in one update (R2-F4, R3-F1). A limit still being typed when the window closes isn't saved (R2-F5).

Method, results and scripts: [evidence](evidence/2026-12-23-i133-look-limits/README.md). Not covered: the light theme, a real GPU, macOS, touch and the owner's desktop.
