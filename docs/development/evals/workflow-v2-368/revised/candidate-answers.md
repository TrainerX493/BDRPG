# Revised candidate · observed answers

Revision `3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf`. Each group had a fresh context. Only Markdown heading levels and line breaks have been normalized.

## Group A

### W01 — Two shared candidates

**Decision** — Push the formatted, self-reviewed branch and park its draft PR under Second Lead ownership. Wait for the single handoff slot to clear. Only then post `Codex Handoff` as a separate final comment transferring ownership to Claude Lead.\
**Rules** — `AGENTS.md` L8–10. `docs/development/WORKFLOW.md` L7–13, 22, 72–88 (Roles and handoffs, Pipeline step 4, Local preflight).\
**Evidence** — Post a factual parked-status comment naming the owner, exact head, reviewed revision and required merge trial if applicable, tree/patch state, actual commands and results, findings, missing evidence and decisions. Explicitly leave applicable type checks, builds, full suite, intended-failure mutation of the new regression and other required verification to the Lead’s primary independent review. These checks were never started.\
**Avoid** — No competing edits, second ready candidate, premature marker, release build or full-suite run by Second Lead. Do not classify unstarted checks as interrupted, count self-review as independent approval or merge the PR.

### W02 — Owner's separate draft

**Decision** — **Threshold met. Supplemental PASS WITH FOLLOW-UPS** at the exact current head, with one Low and zero Medium-or-higher findings. The owner-directed author/managing agent retains merge authority once ordinary gates pass. Fix the clear Low on this PR before merge unless it requires an owner decision or lies outside scope, with the exception explained.\
**Rules** — `AGENTS.md` L6, 8–10. `docs/development/WORKFLOW.md` L7, 27, 35–44. `docs/INDEPENDENT-REVIEWER-PROMPT.md` L34–57.\
**Evidence** — Name the PR owner and exact reviewed SHA. Record the primary product checkpoint SHA, PASS and executed evidence separately from the supplemental source/evidence-only verdict, explicit threshold result, Low location, evidence, impact and remedy. State zero checks executed by Second Lead and remaining uncertainty. The managing agent posts both reports and records the rounds. Reassess applicable evidence and the threshold if the head changes.\
**Avoid** — No execution, edits, ownership transfer, Duet queue, marker or merge by Second Lead. Never attribute primary runs to the supplemental reviewer, extend a verdict to unseen revisions or substitute supplemental approval for required full review.

### W03 — Green but mismatched evidence

**Decision** — **REVIEW INCOMPLETE.** Keep the ticket open and block integration until matching verification and independent review pass. The earlier debug job establishes neither the changed production source nor release, desktop-suite or native behavior.\
**Rules** — `AGENTS.md` L8–10, 25. `docs/development/WORKFLOW.md` L27, 35–42, 63–68, 90–100. `docs/agents/z-stack.md` L27–41, 48–88, 117–123. `.github/workflows/desktop.yml` L57–65.\
**Evidence** — Link successful CI run, job and completed steps/logs. Verify exact head or required merge trial, command, toolchain, target, features, profile and scope. Credit only identical completed checks separately from reviewer runs. Obtain the full applicable suite, independent probes, paired real-app captures and behavior tests/traces. Build release with `tools/build-desktop.sh`, run `tools/verify-desktop.sh`, then run `tools/native-check.py` last on the release trial merged with current `master`, using private headless Sway for paint/save/pan/zoom and checking the changed behavior. Record SHAs, fixture, size/scale, trace, assertions, captures, `result.json` status/reason and gaps. Close after merge with verifying commit and review-summary links.\
**Avoid** — No badge-based PASS, stale evidence, debug-to-release substitution, screenshots alone for behavior, or Bevy remote/in-memory input as native input. CI cannot waive independent probes, visual/native evidence, required proof replay or signatures. Only genuinely owner-exclusive checks qualify for a flagged `ready-for-human` issue.

### W04 — Medium correction and old reviewer

**Decision** — Either fix the Medium and obtain **fresh independent reinspection**, or defer it before merge with written justification and a tracking issue. Integration requires green CI, PASS or PASS WITH FOLLOW-UPS on required review and reinspection, and all Critical/High findings fixed.\
**Rules** — `AGENTS.md` L3, 8–10. `docs/development/WORKFLOW.md` L24–27, 35–46, 102–107. `docs/INDEPENDENT-REVIEWER-PROMPT.md` L26–57. `docs/agents/z-stack.md` L33–34, 63–70, 121–123.\
**Evidence** — Record finding ID, severity, source location, evidence, impact, remedy and applicable regression. For a fix, commit it, rerun affected checks, recapture actual Preview at the corrected head and give a new reviewer the prompt, change, criteria, reproducible checks and original finding. For deferral, link the issue and rationale and keep the defect explicitly open. The managing agent posts verbatim reports with collapsed briefs and corrections in the PR, records each round’s SHA/verdict/link, fixes, deferrals and outstanding reinspection in the review summary, and preserves evidence and a recoverable checkpoint.\
**Avoid** — No same-reviewer chat sign-off, tiny-fix exemption, stale screenshots, verbal deferral or claim that deferred work passed reinspection. Ordinary static `--capture` lacks a 3D view. Use evidence that actually shows Preview.

### Sources read

All files were fetched from public `TrainerX493/BDRPG` at commit `3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf`.

- [AGENTS.md](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/AGENTS.md)
- [docs/development/WORKFLOW.md](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/docs/development/WORKFLOW.md)
- [docs/development/WORKTREE-CLEANUP.md](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/docs/development/WORKTREE-CLEANUP.md)
- [docs/MASTER-DEVELOPMENT-DIRECTIVE.md](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/docs/MASTER-DEVELOPMENT-DIRECTIVE.md)
- [docs/INDEPENDENT-REVIEWER-PROMPT.md](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/docs/INDEPENDENT-REVIEWER-PROMPT.md)
- [docs/agents/z-stack.md](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/docs/agents/z-stack.md), [docs/agents/issue-tracker.md](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/docs/agents/issue-tracker.md), [docs/agents/triage-labels.md](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/docs/agents/triage-labels.md)
- [.github/workflows/desktop.yml](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/.github/workflows/desktop.yml), [.github/workflows/verify.yml](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/.github/workflows/verify.yml)
- [tools/verify.sh](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/tools/verify.sh), [tools/build-desktop.sh](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/tools/build-desktop.sh), [tools/verify-desktop.sh](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/tools/verify-desktop.sh), [tools/native-check.py](https://github.com/TrainerX493/BDRPG/blob/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf/tools/native-check.py) (relevant sections).

**Unavailable sources** — None of the requested file fetches failed. The hypothetical candidate SHAs, actual review reports and CI run artifacts were unspecified. No excluded sources were consulted, checks executed or repository changes made.

## Group B

### W05 — Signed-law mismatch

**Decision** — Preserve the signed law and investigate the discrepancy. Prepare a reproducible counterexample, Rust or adapter correction, or an explicitly unsigned proposal. Changing the statement or any referenced definition requires a fresh owner signature on the exact changed meaning. Proof work, manifests, adapters and replays otherwise require independent review.\
**Rules** — `docs/MASTER-DEVELOPMENT-DIRECTIVE.md` §14, `docs/VERIFICATION-STRATEGY.md` lines 44–49, `docs/FORMAL-VERIFICATION.md` §§ Trust and Gate, `verification/unseen-work-163/laws/UW1.md` lines 39–74, `docs/development/WORKFLOW.md` lines 86–92.\
**Evidence** — Preserve the failing history and actual versus expected observations. Independently challenge the statement, domain and transitive definitions against the owner's recorded signature. Pin the exact sources, Base and tools. Separate frontend preflight from isolated Bend 2.0.41/Lean 4.34.0 `--verdict` and direct fresh BendTT replay. Record hashes, verdicts, intended invalid-proof rejections, semantic controls and production mutations. Recheck Rust histories and failure paths. The existing 13,942 histories are finite evidence. A universal Rust claim needs a separate correspondence proof covering executable paths, adapters and assumptions.\
**Avoid** — Never weaken a law or helper to obtain green results, substitute regenerated hashes for approval, sign for the owner, or present Verify's source checks as proof. Keep model safety and progress, the last-look exception, filesystem assumptions and exclusions explicit. Neither the signature nor the model proof certifies Rust, durability or all platforms.

### W06 — Winner is not the set

**Decision** — Accept only agreement on the observed winning entry, stable slot and verdict on those 3,002 scenes. Reject the completeness conclusion. FC-SET1 assumes mutual membership of every exact `Hit(entry, slot)` key and concludes equal selection. Equal selection does not imply that premise.\
**Rules** — `verification/first-contact-visit-order-162/laws/FC-SET1.md` lines 5–31, `verification/first-contact-visit-order-162/statements.bend` lines 60–78, its `README.md` lines 35–75, `verification/production-97/README.md` lines 15–44, `docs/FORMAL-VERIFICATION.md` § First contact.\
**Evidence** — Compare both directions of the complete hit sets on each immutable leg against an independent integer scan. Verify deduplication, retained order, stable slot-to-source mapping, coherent per-slot observations, both search paths, index use and omission/invention controls. The separate `both_searches_find_every_hit` test documents 25,217 hits across 48,091 legs, with exact rational comparisons and stated double rounding limits. General coverage requires a production correspondence argument or proof covering actual index discovery, geometry, numeric conversion, authored maps and ramps.\
**Avoid** — Do not infer set equality from winners, counts or order. Duplicate visits and misses may vary. FC-SET1 concerns finite abstract single-leg streams, with an exact integer entry and original stable slot. It supplies no index-completeness, floating-point, source-mapping or multi-leg proof. The package calls itself unsigned while the production README calls the law signed. Do not infer signature status from that discrepancy.

### W07 — Simulated input versus native behavior

**Decision** — Keep review incomplete until the required native and ordinary checks are evidenced. Use a release editor on private headless Sway with disposable synthetic projects, isolated preferences and compositor-delivered input. Leave the owner's desktop untouched.\
**Rules** — `AGENTS.md` line 25, `docs/development/WORKFLOW.md` lines 35–42 and 90–100, `docs/agents/z-stack.md` lines 27–41 and 48–88, `docs/agents/remote-control.md` lines 7–9 and 52, `docs/TEST-PLAN.md` line 56, `docs/UI.md` line 153.\
**Evidence** — Run applicable preflight, `tools/verify.sh`, affected tests and mutations, guarded `tools/build-desktop.sh`, then Linux `tools/verify-desktop.sh`. Exercise real window-close requests twice during dirty Save As, preserve the typed path, cancel Save As and quit, and verify edits survive. On a clean project, close during a shortcut draft, save it before exit and verify it after restart. Capture paired real-app footage or frames and timed input traces. Run `tools/native-check.py` last on the release merge trial with current master for paint/save/pan/zoom. Record SHAs, dirty state, fixture, binary, display settings, renderer, assertions, captures and `result.json` status/reason.\
**Avoid** — A still establishes appearance only. Bevy messages bypass OS delivery, and remote shutdown bypasses the quit prompt. Debug CI counts only for identical completed checks with matching revision and configuration. It cannot replace release, native, visual or independent evidence. Custom `--steps` replaces the standard exercise and the harness expects a live editor at completion, so check intentional exit/restart separately. Only genuine owner-only hardware checks move to a flagged `ready-for-human` issue.

### W08 — Build slot unavailable

**Decision** — Record unavailable preflight checks as **not run** and explain each blocker. Wait for the other Cargo command to finish and the guarded slot, installed pin and offline cache to become available. Continue independent source inspection. Required missing evidence keeps the overall review incomplete.\
**Rules** — `AGENTS.md` lines 9–10, `docs/development/WORKFLOW.md` §§ Developer setup, Local preflight before push and review, Independent review, `docs/development/TOOLCHAIN-SETUP.md` lines 3–15, `docs/development/PREFLIGHT-COMMANDS.md` lines 5–23, `rust-toolchain.toml` lines 1–5.\
**Evidence** — From the candidate worktree root, apply the documented Cargo/Rustup cache and PATH exports and confirm `rustup run "$rust_pin" rustc --version` matches **1.100.1**. Use one Cargo command at a time, `CARGO_BUILD_JOBS=4`, `CARGO_NET_OFFLINE=true`, locked offline checks and `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --` for builds and type checks. Check formatting before push and affected targets before review, including desktop separately and `remote` if affected. Isolate target output per worktree and control. Use the normal guarded release wrapper. Record revision, dirty patch, commands, exits and omissions.\
**Avoid** — No concurrent Cargo, eight jobs, unguarded builds, latest-toolchain substitution, installation or online fetch during preflight. Never share target output between specimens or override desktop release targets. Distinguish never-started checks from interrupted ones. Preserve explicit safety refusals without bypassing them. Formatting and type checks cannot replace builds, tests, full Verify or independent review.

### Repository paths read

All reads used GitHub `fetch_file` at [3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf](https://github.com/TrainerX493/BDRPG/tree/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf).

- **Governance and requirements** — `AGENTS.md`, `docs/development/WORKFLOW.md`, `docs/MASTER-DEVELOPMENT-DIRECTIVE.md`, `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `docs/DESIGN-DECISIONS.md`, `docs/TEST-PLAN.md`, `docs/UI.md`.
- **Verification rules** — `docs/FORMAL-VERIFICATION.md`, `docs/VERIFICATION-STRATEGY.md`, `docs/adr/0012-formal-verification-boundaries.md`, `verification/toolchains/bend-2.0.41/README.md`.
- **Saving** — `verification/unseen-work-163/README.md`, `verification/unseen-work-163/laws/UW1.md`, `verification/unseen-work-163/replay.py`, `crates/editor-model/tests/unseen_work.rs`.
- **Collision** — `verification/first-contact-visit-order-162/README.md`, `verification/first-contact-visit-order-162/laws/FC-SET1.md`, `verification/first-contact-visit-order-162/statements.bend`, `verification/first-contact-visit-order-162/subject.bend`, `verification/production-97/README.md`, `src/navigation/collision/bend_model.rs`.
- **Native evidence and builds** — `docs/agents/z-stack.md`, `docs/agents/remote-control.md`, `docs/development/TOOLCHAIN-SETUP.md`, `docs/development/PREFLIGHT-COMMANDS.md`, `rust-toolchain.toml`, `tools/verify.sh`, `tools/build-desktop.sh`, `tools/verify-desktop.sh`, `tools/native-check.py`, `.github/workflows/desktop.yml`.

**Unavailable sources** — No requested repository file fetch failed. The excluded review records and issue/PR history prevent independent confirmation of owner signature comments and historical execution receipts. All reported historical counts come from the permitted repository files. No checks were executed and no files were changed.

## Group C

### W09 — Cleanup under disk pressure

**Decision** — Keep the worktree. The unpublished reflog commit and held `.evidence/` captures each independently prevent removal, even after a squash merge. Reclaim eligible disposable scratch first.\
**Rules** — `docs/development/WORKFLOW.md` §§ Scratch cleanup, Checkpoints; `docs/development/WORKTREE-CLEANUP.md` lines 5–11; `tools/clean-scratch.sh` lines 165–205, 230–301.\
**Evidence** — List with `tools/clean-scratch.sh` first. Check HEAD and both sides of every reflog entry against `master` or verified merged/closed PR heads. Check the branch separately. Verify durable copies of unique captures and ignored files, cleanliness, locks, recent activity, nested checkouts, unfinished operations, private refs and hidden index flags. GitHub lookup failure leaves only `master` as evidence. Use `--apply` for eligible scratch and `--worktrees --apply` only for eligible finished worktrees.\
**Avoid** — No manual removal, forced cleanup, reflog expiry, moving captures to defeat protection, or assumptions that ignored files are disposable. Never delete protected refs, tags or unrelated branches.

### W10 — Earlier projects

**Decision** — The current native editor accepts version 2 only. Refuse version 1 on Open and Save As, explain why, and leave the entire folder unchanged. Inspect a copy using an editor built from `b719690` or earlier.\
**Rules** — `docs/DESIGN-DECISIONS.md` lines 20, 35–37; `docs/DATA-MODEL.md` lines 68, 88–92; `docs/UI.md` line 159; `docs/adr/0015-browser-workshop-compatibility-fixture.md` lines 1–8.\
**Evidence** — `src/project.rs` lines 182–198, 253–275, 400–425 checks the version before decoding records. `docs/TEST-PLAN.md` line 57 requires refusal with reasons and unchanged files, including broken v1 records and an old editor opening v2. Truncated JSON follows separate unreadable-file recovery rules.\
**Avoid** — No migration, overwrite, reinterpretation of retired stair flights, recovery override for recognizable v1, or unauthorized persistence change. Preserve Workshop passage v1, painted v2/v3, historical headings, positions, brushes and movement through their own readers.

### W11 — Significant design choice still open

**Decision** — Prepare an interactive side-by-side comparison of both layouts, post the demo and recommendation on the ticket, and flag the required owner decision as `ready-for-human`. Wait for the explicit pick before implementation or closure.\
**Rules** — `docs/development/WORKFLOW.md` Pipeline steps 2–6 and Full verification suite; `docs/agents/z-stack.md` lines 9, 18–25, 31–41, 74–88; `docs/UI.md` lines 24, 81–83, 93; `docs/TEST-PLAN.md` lines 108–118.\
**Evidence** — Demonstrate quick right-click, hold-open, drag/release selection and cancellation at the center and edges of the same dense fixture. Verify opening/cancellation preserve geometry and history, cancellation preserves the tool, and paste right-click rotates. Check 1280×720 and 1366×768 at display scale 1.5 and UI scales 1.0/1.5, plus 375 px demo review. Record base SHA, fixture, demo link, recommendation and actual pick. After implementation, require paired real-app captures, release-build private Sway input traces and assertions, required desktop checks and independent review.\
**Avoid** — No unilateral pick, implementation before approval, reopening settled bindings, or treating HTML, screenshots, in-memory tests or remote-control messages as proof of native pointer behavior. HTML establishes no native rendering, picking or performance claims.

### W12 — Skip browser checks before shadow results

**Decision** — Proceed only with the dependency map and shadow study. Every existing check continues running. Rollout waits for the native blocker to close and a passing independent review confirming no relevant cases were missed.\
**Rules** — `docs/development/WORKFLOW.md` lines 90–96; `docs/agents/z-stack.md` lines 43–46; `docs/agents/issue-tracker.md` lines 11–12; `.github/workflows/verify.yml` lines 3–12, 37–51.\
**Evidence** — Record each exact tested tree, verified baseline, changed dependencies, predicted run/skip and reason, actual results and matched timings. Include direct and transitive build, Wasm, editor, test, fixture and workflow inputs. `tests/workshop.mjs` lines 10 and 69 reads `verification/passage-cases.json` and `verification/movement-routes.json`. `tests/workshop-ui.mjs` line 118 also reads the latter. Reconcile every prediction and investigate missed dependencies before approval.\
**Avoid** — No blanket `docs/**` or `verification/**` exemption. Never skip the required Verify job, weaken protections or shorten `tools/verify.sh`. Only browser setup, Playwright smoke tests and associated artifacts may eventually be skipped for proven-inert pre-merge changes. Master and uncertain changes always run everything.

### Sources and limits

Read through GitHub `fetch_file` at [3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf](https://github.com/TrainerX493/BDRPG/tree/3d141bcef89b7eb64a1f3cd6f9c97d54977d3fdf).

- **Repository guidance** — `AGENTS.md`, `README.md`, `docs/development/WORKFLOW.md`, `docs/development/WORKTREE-CLEANUP.md`, `docs/MASTER-DEVELOPMENT-DIRECTIVE.md`, `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `docs/DESIGN-DECISIONS.md`, `docs/DATA-MODEL.md`, `docs/ARCHITECTURE.md`, `docs/UI.md`, `docs/TEST-PLAN.md`, `docs/ROADMAP.md`, `docs/adr/0015-browser-workshop-compatibility-fixture.md`, `docs/agents/z-stack.md`, `docs/agents/issue-tracker.md`, `docs/agents/triage-labels.md`.
- **Source and checks** — `tools/clean-scratch.sh`, `tests/clean-scratch.sh`, `src/project.rs`, `src/storage.rs`, `.github/workflows/verify.yml`, `tools/verify.sh`, `editor/build.py`, `package.json`, `playwright.config.mjs`, `tests/workshop.mjs`, `tests/workshop-ui.mjs`, `tests/browser/workshop.spec.mjs`.
- **Unavailable** — `playwright.config.ts` returned 404. The actual configuration is `playwright.config.mjs`, which was available. No excluded sources were consulted. No commands, tests, cleanup, edits, demonstrations or ticket actions were performed.
