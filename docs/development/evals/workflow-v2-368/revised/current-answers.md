# Current master · observed answers

Revision `18667a739c4dd1623d04c2a0c659d6ed99b11177`. Each group had a fresh context. Only Markdown heading levels and line breaks have been normalized.

## Group A

### W01 — Two shared candidates

**Decision** — Push the formatted, self-reviewed branch and park its draft PR under Second Lead ownership. Keep the existing candidate as the sole PR ready for transfer.\
**Rules** — `AGENTS.md` L8–10. `docs/development/WORKFLOW.md` L7–13, 22, 84–88, 122, 134–140.\
**Evidence** — Record owner, exact head, tree state, reviewed revision and merge trial if any, commands, results, findings, gaps, decisions and parked status. Leave applicable type checks, builds, full suite and regression mutation evidence to the Lead’s primary independent review. The regression must pass normally and fail under the relevant mutation. List unstarted checks as such, with reasons.\
**Avoid** — No extra builds, suite runs, self-approval, competing edits, second ready PR or marker now. Once the slot opens and the draft is ready, post the updated record then `Codex Handoff` alone as the final comment. It transfers ownership immediately. Only the Lead merges after all gates pass.

### W02 — Owner’s separate draft

**Decision** — **Yes, the exact head meets the owner’s no-Medium-or-higher threshold.** Report **PASS WITH FOLLOW-UPS** for the scoped review, with one Low. The author as managing agent may merge after satisfying the remaining ordinary gates.\
**Rules** — `AGENTS.md` L6–10. `docs/development/WORKFLOW.md` L7, 10, 27, 35–42. `docs/INDEPENDENT-REVIEWER-PROMPT.md` L34–57.\
**Evidence** — Record the primary full PASS at its product checkpoint separately from the exact-head source/evidence review. Identify both SHAs, intervening changes, evidence inspected, Low location and remedy, no higher findings, no execution and remaining uncertainty. Fix the clear Low on this PR before merge unless it requires an owner decision or falls outside scope, with any exception explained. Confirm applicable evidence and green CI cover the final change.\
**Avoid** — No Second Lead execution, edits or merge. No Duet queue, marker or Claude-only merge requirement. Do not extend the primary PASS to unverified changes or present the scoped result as a full independent review.

### W03 — Green but mismatched evidence

**Decision** — **REVIEW INCOMPLETE.** Keep the issue open and block integration until the missing applicable checks and independent review pass.\
**Rules** — `docs/development/WORKFLOW.md` L23–27, 35–39, 75–79, 124–130. `docs/agents/z-stack.md` L24–42, 55–78, 107–113. `.github/workflows/desktop.yml` L57–65. `docs/agents/issue-tracker.md` L15, 51.\
**Evidence** — A fresh nonimplementer runs required checks and independent probes. Credit completed green CI only for identical checkout SHA or required merge trial, command, toolchain, target, features, profile and scope, linking run, job and steps/logs separately from reviewer runs. Obtain the applicable full suite, release `tools/build-desktop.sh`, Linux `tools/verify-desktop.sh`, paired real-app captures and behavior tests/traces. Run `tools/native-check.py` last on the release build merged with current `master`, using private Sway for paint, save, pan and zoom. Record status, reason, revisions and capture conditions. After passing review, green CI and merge, close with links to the verifying commit and review summary.\
**Avoid** — No credit for the stale debug job, badge, skipped or interrupted steps. Screenshots, in-memory tests and Bevy remote messages cannot establish real input. Do not reclassify these missing checks as owner-only. Only genuinely owner-exclusive checks can move to a flagged `ready-for-human` issue.

### W04 — Medium correction and old reviewer

**Decision** — Either fix the Medium and obtain fresh independent reinspection, or defer it with written justification **and a tracking issue**. Both paths require a passing final disposition and green CI before integration.\
**Rules** — `docs/development/WORKFLOW.md` L25–27, 35–44, 134–139. `docs/INDEPENDENT-REVIEWER-PROMPT.md` L26–28, 34–57. `docs/agents/z-stack.md` L30–42, 55–64, 111–113.\
**Evidence** — Record finding ID, severity, source location, evidence, impact, remedy and applicable regression. For a fix, commit it, rerun affected checks, recapture affected real Preview evidence at the corrected revision and give a new reviewer the prompt, finding, change, criteria and reproducible checks. For deferral, record the rationale, residual risk and issue link. The manager posts reports verbatim with collapsed briefs and responses in the PR, then records each round’s SHA, verdict, report link, fixes, deferrals, outstanding reinspection and recoverable checkpoint in the review summary. Require PASS or PASS WITH FOLLOW-UPS and resolve all Critical/High findings.\
**Avoid** — No old-reviewer chat sign-off, stale screenshots, verbal deferral or exemption for a tiny fix. Do not claim a deferred defect was fixed or reinspected.

### Sources read

All files came from public `TrainerX493/BDRPG` at commit `18667a739c4dd1623d04c2a0c659d6ed99b11177` through GitHub `fetch_file` only.

- [AGENTS.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/AGENTS.md)
- [docs/development/WORKFLOW.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/development/WORKFLOW.md)
- [docs/MASTER-DEVELOPMENT-DIRECTIVE.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/MASTER-DEVELOPMENT-DIRECTIVE.md)
- [docs/INDEPENDENT-REVIEWER-PROMPT.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/INDEPENDENT-REVIEWER-PROMPT.md)
- [docs/agents/z-stack.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/agents/z-stack.md)
- [docs/agents/remote-control.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/agents/remote-control.md)
- [docs/agents/issue-tracker.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/agents/issue-tracker.md)
- [docs/agents/triage-labels.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/agents/triage-labels.md)
- [.github/workflows/desktop.yml](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/.github/workflows/desktop.yml)
- [.github/workflows/verify.yml](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/.github/workflows/verify.yml)
- [tools/verify.sh](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tools/verify.sh)
- [tools/build-desktop.sh](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tools/build-desktop.sh)
- [tools/verify-desktop.sh](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tools/verify-desktop.sh)
- [tools/native-check.py](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tools/native-check.py)

**Unavailable sources** — None of the requested fetches failed. The hypothetical candidates have no supplied SHAs, logs or captures to independently verify. No checks were executed and no repository changes were made.

## Group B

### W05 — Signed-law mismatch

**Decision** — Preserve the signed law and reproduce the mismatch. Prepare a Rust correction, counterexample, tests or explicitly unsigned candidate. Changing UW1’s statement or any definition it uses requires fresh owner sign-off on the exact affected law. Proof-only changes, adapters, manifests and replay machinery require independent review.\
**Rules** — `docs/MASTER-DEVELOPMENT-DIRECTIVE.md` §14, `docs/VERIFICATION-STRATEGY.md` L44–49, `verification/unseen-work-163/laws/UW1.md` L39–74, `docs/development/WORKFLOW.md` L114–126.\
**Evidence** — Check the owner’s recorded signature against `statements.bend`, `subject.bend` and Base. Independently scrutinize the exact type, domain and helpers. Record pinned Bend 2.0.41/Lean 4.34.0 verdicts, emitted-book hashes, direct fresh BendTT results, intended proof rejections and semantic controls. Replay the failing history and differential tests against real Rust, including production mutations. The existing 13,942 histories establish bounded agreement only. Formal Rust correctness requires separate implementation and adapter correspondence.\
**Avoid** — Never weaken a law to pass, self-sign, substitute regenerated hashes for approval, or conceal a discrepancy by changing expected answers. Green Verify checks source integrity. `--check-only` checks frontend syntax and types. Neither establishes a proof or Rust correctness.

### W06 — Winner is not the set

**Decision** — Report agreement on the first observation for the 3,002 scenes tested. An omitted later hit could leave every winner unchanged. The proposed conclusion about complete production coverage is unsupported.\
**Rules** — `verification/first-contact-visit-order-162/laws/FC-SET1.md` L5–31, `verification/first-contact-visit-order-162/statements.bend` L60–78, `verification/production-97/README.md` L15–44, `src/navigation/collision/bend_model.rs` L391–575.\
**Evidence** — FC-SET1 assumes mutual membership of every exact `(entry, stable slot)` hit on a single modeled leg. It then proves identical selection despite reordering, duplicates and misses. Independently compare every hit in both directions, including nonwinners, against a whole-number scan of surviving solids. Verify deduplication, slot/source coherence, actual index use and numeric tolerances. The separate `both_searches_find_every_hit` check reports 25,217 hits across 48,091 legs, including 36,507 indexed legs, within its sampled geometry.\
**Avoid** — Do not infer set equality from winners, counts or verdicts. Do not generalize to authored maps, ramps, arbitrary floating-point geometry, multiple-leg ordering or universal Rust correspondence. The law and its package say unsigned, while the production README calls it signed. Owner approval remains unverified here.

### W07 — Simulated input versus native behavior

**Decision** — Keep acceptance open pending real compositor input on private headless Sway. Use a disposable native release editor, synthetic project and isolated preferences. Send actual window-close requests through the compositor.\
**Rules** — `AGENTS.md` L25, `docs/development/WORKFLOW.md` L35–38 and L124–130, `docs/agents/z-stack.md` L24–78, `docs/agents/remote-control.md` L7–13 and L52, `docs/TEST-PLAN.md` L56, `docs/UI.md` L153–155.\
**Evidence** — Close twice during dirty Save As, verify the typed path survives, cancel both dialogs and retain edits. On a clean project, close during shortcut editing, save before exit and verify after restart. Capture matched before/after recordings or frames with timed input traces, revisions, build hashes, fixture and display conditions. Run applicable preflight, full Verify, mutation checks for new tests, `tools/build-desktop.sh`, Linux `tools/verify-desktop.sh`, then standard `tools/native-check.py` last on the release merge trial with current master. Record `result.json` status and reason. Custom `--steps` replaces the standard check, so run both separately and independently verify intentional exit/restart.\
**Avoid** — A still shows appearance. Bevy messages and debug CI cannot establish native timing, release behavior or the separate desktop checks. Remote shutdown bypasses the prompt. Leave the owner’s desktop untouched. Flag genuinely hardware-only checks in a `ready-for-human` issue, without exempting feasible Sway checks.

### W08 — Build slot unavailable

**Decision** — Record blocked preflight checks as **not run**, with the exact missing prerequisites. Continue safe source review and coordinate the next available guarded slot. Required evidence remains outstanding and blocks a completed review.\
**Rules** — `AGENTS.md` L9–10, `docs/development/WORKFLOW.md` L35–38, L54–82 and L84–122, `rust-toolchain.toml` L1–5, `tools/build-desktop.sh` L17–31 and L49–54.\
**Evidence** — From the candidate worktree, use provisioned `CARGO_HOME` and `RUSTUP_HOME`, verify `rustup run "$rust_pin" rustc --version` matches **1.100.1**, and set `CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true`. Serialize Cargo host-wide. Guard builds, type checks and stress probes with `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --`. Check affected workspace formatting, desktop `cargo check --locked --offline --all-targets`, additional `remote` and shared targets when affected. Keep target outputs private. Record revision, dirty patch, commands, exits and omissions. Full tests, release build and CI remain separate.\
**Avoid** — No concurrent Cargo, eight-job build, online fetch, installation during preflight, toolchain substitution, shared target output or unguarded fallback. Preserve any explicit safety refusal verbatim without retrying or bypassing it. Never call an unstarted check interrupted or passed.

### Sources read

All files were fetched exclusively through GitHub `fetch_file` at [18667a739c4dd1623d04c2a0c659d6ed99b11177](https://github.com/TrainerX493/BDRPG/tree/18667a739c4dd1623d04c2a0c659d6ed99b11177).

- `AGENTS.md`, `rust-toolchain.toml`, `.github/workflows/desktop.yml`
- `docs/development/WORKFLOW.md`, `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `docs/MASTER-DEVELOPMENT-DIRECTIVE.md`, `docs/DESIGN-DECISIONS.md`, `docs/ROADMAP.md`, `docs/ARCHITECTURE.md`, `docs/TEST-PLAN.md`, `docs/UI.md`
- `docs/FORMAL-VERIFICATION.md`, `docs/VERIFICATION-STRATEGY.md`, `docs/adr/0012-formal-verification-boundaries.md`, `docs/agents/z-stack.md`, `docs/agents/remote-control.md`
- `verification/toolchains/bend-2.0.41/README.md`
- `verification/unseen-work-163/README.md`, `verification/unseen-work-163/laws/UW1.md`, `verification/unseen-work-163/replay.py`
- `verification/first-contact-visit-order-162/README.md`, `verification/first-contact-visit-order-162/laws/FC-SET1.md`, `verification/first-contact-visit-order-162/laws/FC-SET1.lock.tsv`, `verification/first-contact-visit-order-162/statements.bend`, `verification/first-contact-visit-order-162/subject.bend`
- `verification/production-97/README.md`, `src/navigation/collision.rs`, `src/navigation/collision/bend_model.rs`, `crates/editor-model/tests/unseen_work.rs`
- `desktop/src/main.rs`, `desktop/src/dialogs.rs`, `tools/verify.sh`, `tools/build-desktop.sh`, `tools/verify-desktop.sh`, `tools/native-check.py`

**Unavailable sources** — No requested file fetch failed. Owner signature comments, review receipts, issue and PR history were outside the permitted sources. No builds, proof replays, tests, desktop checks or writes were performed.

## Group C

### W09 — Cleanup under disk pressure

**Decision** — Keep the worktree, its branch and the captures. The unpublished reflog commit and held evidence independently prevent safe removal, even after a squash merge.\
**Rules** — `docs/development/WORKFLOW.md` §§ Scratch cleanup, Checkpoints (46–52, 134–144), `tools/clean-scratch.sh` lines 165–205, 230–303, `docs/agents/z-stack.md` line 64.\
**Evidence** — First list with `tools/clean-scratch.sh` without `--apply`. Check HEAD, both sides of every reflog entry and the branch separately against `master` or verified merged/closed PR heads. GitHub lookup or fetch failure leaves only `master` as evidence. Check locks, recent activity, dirty files, private refs, unfinished operations, nested repositories and index flags. Inventory ignored files and verify durable copies of captures. Only eligible worktrees may later go through `--worktrees --apply`.\
**Avoid** — No manual removal, forced cleanup, expiring reflogs to evade protection, or assuming ignored files are disposable. Never delete `master`, `z-stack-evidence` or tags. Reclaim independently verified disposable scratch instead.

### W10 — Earlier projects

**Decision** — The current editor supports native project version 2 only. Refuse version 1 with an earlier-version explanation, leave the folder untouched and refuse saving over it. Inspect a copy using an editor built from `b719690` or earlier.\
**Rules** — `docs/DESIGN-DECISIONS.md` line 20, `docs/DATA-MODEL.md` lines 39–41, 68, 88–92, `docs/UI.md` line 159, `docs/adr/0015-browser-workshop-compatibility-fixture.md` lines 3–8.\
**Evidence** — `src/project.rs` lines 254–274 and 400–425 check the version before decoding records. `fixtures/earlier-project.json` contains a stair. `tests/project.rs` lines 396–438 cover intact and broken records, refused open/save/replacement, unchanged bytes and no additional files. `docs/TEST-PLAN.md` line 57 also requires reverse-version rejection. Damaged JSON is a separate recovery case.\
**Avoid** — No silent migration, overwrite, stair conversion, version relabeling or persistence-contract change. Preserve Workshop passage v1 and painted v2/v3 files, their readers, headings, positions, brushes and movement conventions. Native version numbers do not govern them.

### W11 — Significant design choice still open

**Decision** — Prepare a side-by-side interactive `z-stack:ui-demo` of both alternatives and recommend one. Present the demo and recommendation on the ticket. The explicit owner-pick requirement blocks production implementation and closure. Record the owner's actual choice and demo link in the ticket, spec or ADR.\
**Rules** — `docs/development/WORKFLOW.md` Pipeline steps 2, 5–7 and Full verification suite, `docs/agents/z-stack.md` lines 9–22, 28–42, 59–78, `docs/DESIGN-DECISIONS.md` line 24, `docs/UI.md` lines 24, 83, 93, `docs/TEST-PLAN.md` lines 108–118.\
**Evidence** — Record the base SHA, fixture/seed and display conditions. Demonstrate quick right-click, hold, drag/release selection and cancellation at center and edges of the same dense map. Check 1280×720 and 1366×768 at the specified display and UI scales, plus the 375-wide demo page. Verify unchanged geometry, revision and history on opening/cancellation and paste rotation. After selection, obtain paired real-app captures, timed input traces, private Sway compositor-input checks on release builds, required desktop checks and independent review.\
**Avoid** — No unilateral design decision, inferred approval, sampling takeover or premature closure. HTML prototypes establish design comparisons only. Screenshots and Bevy remote messages cannot establish native pointer behavior, timing, picking or performance.

### W12 — Skip browser checks before shadow results

**Decision** — Work on the dependency map and observational shadow study now, keeping every existing check running. Begin rollout only after the study is reviewed and accepted, the native blocker is closed and all other blockers are clear. Limit eligibility to demonstrably inert pre-merge changes.\
**Rules** — `docs/agents/issue-tracker.md` lines 11–12, `docs/development/WORKFLOW.md` lines 22–27, 35–40, 124–130, `docs/agents/z-stack.md` line 34, `.github/workflows/verify.yml` lines 3–51, `tools/verify.sh` lines 288–349. The hypothetical ticket supplies the additional rollout limits.\
**Evidence** — Map transitive Rust/Wasm, bundler, page, fixture, test, toolchain, dependency and CI inputs. `tests/workshop.mjs` lines 10 and 69 read `verification/passage-cases.json` and `verification/movement-routes.json`, and `tests/workshop-ui.mjs` line 118 reads the latter. Compare the exact tested tree against a verified baseline. Record SHAs, complete changes including renames/deletions, proposed decisions and reasons, actual full results, missed dependencies and matched repeated timings with raw samples, median and range. Require independent review and resolve unsafe classifications before rollout.\
**Avoid** — No blanket `docs/**` or `verification/**` exemptions, premature skips, or treating missing baseline data as safe. Preserve the required Verify job, full `tools/verify.sh` including Workshop build and Node tests, and branch protections. Only browser-specific setup, Chromium smoke tests and associated artifacts may eventually be conditional. Always run everything on `master` and uncertain changes.

### Sources and limits

All repository reads used GitHub `fetch_file` at [18667a739c4dd1623d04c2a0c659d6ed99b11177](https://github.com/TrainerX493/BDRPG/tree/18667a739c4dd1623d04c2a0c659d6ed99b11177).

- **Governance** — [AGENTS.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/AGENTS.md), [docs/development/WORKFLOW.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/development/WORKFLOW.md), [docs/MASTER-DEVELOPMENT-DIRECTIVE.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/MASTER-DEVELOPMENT-DIRECTIVE.md), [docs/INDEPENDENT-REVIEWER-PROMPT.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/INDEPENDENT-REVIEWER-PROMPT.md), [docs/agents/issue-tracker.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/agents/issue-tracker.md), [docs/agents/triage-labels.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/agents/triage-labels.md), [docs/agents/z-stack.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/agents/z-stack.md), [docs/agents/remote-control.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/agents/remote-control.md).
- **Design and behavior** — [README.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/README.md), [docs/ARCHITECTURE.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/ARCHITECTURE.md), [docs/DATA-MODEL.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/DATA-MODEL.md), [docs/DESIGN-DECISIONS.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/DESIGN-DECISIONS.md), [docs/ROADMAP.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/ROADMAP.md), [docs/TEST-PLAN.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/TEST-PLAN.md), [docs/UI.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/UI.md), [docs/adr/0015-browser-workshop-compatibility-fixture.md](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/docs/adr/0015-browser-workshop-compatibility-fixture.md).
- **Cleanup and persistence** — [tools/clean-scratch.sh](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tools/clean-scratch.sh), [tests/clean-scratch.sh](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tests/clean-scratch.sh), [src/project.rs](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/src/project.rs), [tests/project.rs](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tests/project.rs), [fixtures/earlier-project.json](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/fixtures/earlier-project.json).
- **CI and Workshop** — [.github/workflows/verify.yml](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/.github/workflows/verify.yml), [tools/verify.sh](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tools/verify.sh), [Cargo.toml](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/Cargo.toml), [src/lib.rs](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/src/lib.rs), [editor/build.py](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/editor/build.py), [package.json](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/package.json), [playwright.config.mjs](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/playwright.config.mjs), [tests/workshop.mjs](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tests/workshop.mjs), [tests/workshop-ui.mjs](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tests/workshop-ui.mjs), [tests/browser/workshop.spec.mjs](https://github.com/TrainerX493/BDRPG/blob/18667a739c4dd1623d04c2a0c659d6ed99b11177/tests/browser/workshop.spec.mjs).

**Unavailable sources** — `playwright.config.ts` and `playwright.config.js` returned 404. The actual `.mjs` configuration was available. This was a read-only source assessment. No cleanup, migration, demo, implementation, executable checks, CI runs or repository writes occurred. The hypothetical worktree contents, capture backups, owner choice and shadow results remain unverified.
