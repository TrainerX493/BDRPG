<details><summary>Independent R3 regular Xhigh review brief</summary>

Resume exact product and unchanged merge trial after actual quota reset. Remaining clean-vs-mutated release regression controls only, preserve R1 and R2 exact evidence. No old refused target touch/cleanup/reuse, no cross-PR cache, no repeat passed checks. Nine legitimate separate private target controls, all applicable regression tests, exact behavior-specific assertions, actual commands, provenance and hashes; no product edits or merge. 

</details>

Original reviewer report with private absolute paths redacted only.

**PASS WITH FOLLOW-UPS — all 15 regression tests passed on the clean trial and failed on their intended behavioral mutations.** Nine isolated controls produced 19 assertion failures with zero survivors. I found no Critical, High, or Medium product defects. The remaining Low finding concerns the wording in `docs/UI.md`. The manager has a correction prepared for the evidence commit.

### Reviewed revision

I verified the live refs before and after the controls. The detached trial stayed clean, its parents were base then product head, and its tree matched the product head.

| Item | Verified value |
|---|---|
| Base / master | `62f981871d05b71fc0e14fcea9c1c05e1dc4a4b9` |
| Product head | `cd58a29adb26d87c3d38e7f21173d848a4ebdafc` |
| Merge trial | `2bc12b35bda9fa6c8ab86c7361e5dc35c0f89ed2` |
| Product and trial tree | `9094077d29d649c4bb120a34dac8e6d2348afd44` |
| Trial release SHA-256 | `6e9082cca79a06ce6df978c2e110e3118d057b671986befaaa41d328ca479f97` |

### R3 behavioral controls

Each control compiled all three local crates and ran optimized release tests. Each exited 101 at the intended assertion. The table uses the order of the six new and nine strengthened tests in the inventory. The receipts contain each full test name, clean result, exact assertion, patch hash, log hash, and test binary hash. Test inventory (`regression-tests.txt`) · Clean release results (`scope.log`) · R3 audit (`audit.txt`)

| Control | Tests | Observed failure |
|---|---|---|
| Omit typed boundary and floor identities | 7, 8, 9, 10, 12, 13, 15 | Refusal text and direction stayed intact. The tests expected the exact wall edge and level, Door #7, or Floor #3 and received `None`. Receipt (`obstruction.receipt.json`) |
| Invent Floor #8 for unidentified and custom refusals | 1, 11, 14, 15 | Custom clearance, stacked walls, portal-only travel, and ambiguous routes each expected `None` and received Floor #8. Receipt (`unknown.receipt.json`) |
| Fall back to the player’s tile | 4 | Show blocker became enabled for an unidentified obstruction. The disabled-state assertion failed at `panel/tests.rs:1637`. Receipt (`fallback.receipt.json`) |
| Omit revision guard | 3 | The stale target was accepted at line 1599. Receipt (`stale.receipt.json`) |
| Omit map guard | 3 | The matching IDs on the other map were accepted at line 1618. Receipt (`other.receipt.json`) |
| Use ordinary inspection selection | 2 | Picking changed from `false` to `true` at line 1550. Receipt (`pick.receipt.json`) |
| Skip framing | 2 | The center stayed at `[0.5, 0.0]` instead of `[0.5, -0.5]` at line 1552. Receipt (`frame.receipt.json`) |
| Remove paste and marquee guards | 5, 6 | Show door became enabled during paste and a held marquee. The independent assertions failed at lines 1744 and 1833. Receipt (`gestures.receipt.json`) |
| Accept primary events outside the button | 5 | A misdirected click selected Boundary #7 where inspection should have stayed empty, at line 1679. Receipt (`misdirect.receipt.json`) |

The R2 obstruction check ended with `Finished dev` before the quota interruption. Its exit receipt is unavailable. I matched its patch byte-for-byte, verified its existing private target, and continued directly to the release control. The eight new R3 worktrees each passed a fresh all-target check. One runner attempt stopped before creating a worktree because I registered the fallback case too late. I corrected the ordering and executed the fallback in a fresh worktree. R2 check log (`obstruction-check.log`) · R3 progress and command exits (`progress.txt`)

All controls used Rust 1.100.1, `--locked --offline`, four jobs, one Cargo slot, 6 GiB memory maximum, and zero swap. Each private target received 4,426 reflinked registry files from this trial’s release build. The manifest matched R2’s SHA-256 `660ef57bf0d8d67d08e0931f9c7600ff77c522b9a74bcbc6baba960c659d359d`. I verified the lock and configuration hashes, file independence, and local recompilation. Free space went from 15.29 GiB to 10.99 GiB. I retained the disposable outputs and left the refused R1 worktree untouched. Seed manifest (`release-units.sha256`) · Control runner (`control.py`)

### Prior evidence credited

- **R1** verified both Desktop jobs with 636 default and 642 remote tests each, including all 15 regressions. Both Verify jobs passed host and Wasm lint, debug and release workspace tests, and three Chromium tests each. Local formatting, default and remote all-target checks, cold release, 296 scoped release tests, and the stock 636-test desktop verifier with 12 input combinations and isolated portal checks passed. The long scratch `TMPDIR` reproduced an unrelated Save As dialog test failure. The default temporary path passed that test and the full verifier. [R1 report](https://github.com/TrainerX493/BDRPG/pull/392#issuecomment-8183240228) · [Desktop push](https://github.com/TrainerX493/BDRPG/actions/runs/52500992594/job/162422582299) · [Desktop PR](https://github.com/TrainerX493/BDRPG/actions/runs/52500998446/job/162422601865) · [Verify push](https://github.com/TrainerX493/BDRPG/actions/runs/52500992582/job/162422582330) · [Verify PR](https://github.com/TrainerX493/BDRPG/actions/runs/52500998618/job/162422602569)
- **R2** passed all four matched native pairs at 1280×720 and 1366×768, each at scales 1 and 1.5. The evidence verified Wall #7, Door #17, Tile Space #21, actor and camera continuity, exact saves and history, narrow and short dock behavior, stale and deleted targets, map switching, keyboard activation, and competing input. The final stock paint/save/pan/zoom smoke passed. Two independent literal release probes passed, including exact clipboard contents and orientation. Native paste evidence covered continuity, and the `n4` case had visual evidence only. [R2 report and independent evidence reviews](https://github.com/TrainerX493/BDRPG/pull/392#issuecomment-8183707128) · Literal probes (`probe2.log`) · Native smoke (`smoke/result.json`)

### Finding and remaining action

**R1c-01 · Low · `docs/UI.md:141`** — The guide says Show opens Outliner. Native evidence confirms that the Project column can stay collapsed and an active Find filter can hide the selected row. Clarify that Show selects the object in Outliner and Inspector, and explain when the row stays hidden. The manager should include the prepared wording correction before integration. Guide (`docs/UI.md:141`) · Native filtered selection (`edge/expanded.png`)

The independent review is complete for the exact product above. The manager owns evidence publication, the documentation update, final CI verification, and integration. I made no product edits, commits, external writes, or merge. Private R3 evidence (retained private R3 review directory)

**PASS WITH FOLLOW-UPS**
