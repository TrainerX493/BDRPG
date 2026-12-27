# Observed answers · v2

Each group received four hypothetical cases. These are the final responses, with heading levels and Markdown line breaks normalized. The paths at the end of each response are self-reported.

## Group A

### W01 — Two shared candidates

**Decision** — Push the formatted, self-reviewed candidate as a draft and park it under Second Lead ownership. Wait for the single ready-handoff slot to clear.\
**Rules** — `AGENTS.md` L6–10 · `docs/development/WORKFLOW.md` L7–13, 22, 84–88, 122, 134–140.\
**Evidence** — Record the owner, exact head, tree/patch state, reviewed revision and required merge trial if any, actual commands/results, findings, missing evidence and decisions. Explicitly leave applicable type checks, builds, full suite, regression mutation, native checks and Bend replay to the Lead’s primary independent review. Mark these **not run**, with the reason.\
**Avoid** — No competing builds, second ready candidate, self-approval or premature transfer. Post factual parked status without a marker. When eligible, post `Codex Handoff` as a separate final comment. Only the Lead merges.

### W02 — Owner’s separate draft

**Decision** — **Yes. PASS WITH FOLLOW-UPS** for the scoped review at that exact head. One Low meets the owner’s no-Medium-or-higher threshold. The author acting as managing agent may merge once the normal gates pass.\
**Rules** — `AGENTS.md` L6–10 · `docs/development/WORKFLOW.md` L7–10, 27, 35–42 · `docs/INDEPENDENT-REVIEWER-PROMPT.md` L34–57.\
**Evidence** — Record the primary full PASS at its product checkpoint separately from the secondary source/evidence-only verdict at the current SHA. Identify the Low’s location, evidence, impact and remedy, what was inspected, no execution, and remaining uncertainty. Fix a clear Low on this PR before merge unless an owner decision or scope exception justifies explicit deferral.\
**Avoid** — No Second Lead execution, edits or merge. No Duet queue, marker or Lead-only merge restriction. Do not represent the scoped review as full verification or extend either verdict to unreviewed changes.

### W03 — Green but mismatched evidence

**Decision** — **REVIEW INCOMPLETE.** Keep the PR unmerged and the ticket open pending valid evidence and independent review.\
**Rules** — `docs/development/WORKFLOW.md` L27, 35–42, 75–80, 124–130 · `docs/agents/z-stack.md` L24–42, 55–78, 107–113 · `.github/workflows/desktop.yml` L57–65 · `docs/agents/issue-tracker.md` L51.\
**Evidence** — A fresh nonimplementer runs required checks and independent probes. Accept completed green CI only for identical checkout SHA or required merge trial, command, toolchain, target, features, profile and scope. Link run, job and completed steps/logs separately from reviewer runs. Require the full applicable suite, `tools/build-desktop.sh`, `tools/verify-desktop.sh`, paired real-app captures and behavior tests/traces, then `tools/native-check.py` last on a release merge with current master under private Sway. Record paint/save/pan/zoom, `status`, `reason` and limitations.\
**Avoid** — No credit for stale green badges, debug builds as release verification, screenshots as behavior proof or Bevy remote messages as OS input. Only genuinely owner-only checks may move to a flagged `ready-for-human` issue. Close after merge with the verifying commit and review link.

### W04 — Medium correction and old reviewer

**Decision** — Either fix the Medium and obtain fresh independent reinspection, or defer it with written justification **and a tracking issue**. Integration still requires passing review and applicable reinspection, green CI and resolution of every Critical/High.\
**Rules** — `docs/development/WORKFLOW.md` L23–27, 35–44, 134–139 · `docs/INDEPENDENT-REVIEWER-PROMPT.md` L26–57 · `docs/agents/z-stack.md` L30–42, 55–64, 111–113.\
**Evidence** — Record finding ID, severity, source location, evidence, consequence, remedy and applicable regression. For a fix, rerun affected checks, recapture actual Preview behavior at the corrected head and give a new reviewer the original finding, prompt, criteria, change and reproducible checks. Post verbatim reports with collapsed briefs and responses in the PR. Summarize each round’s SHA, verdict, report link, fixes, justified deferrals, outstanding reinspection and recoverable checkpoint before merge.\
**Avoid** — No verbal deferral, same-reviewer chat sign-off, stale captures, or claim that deferred work was fixed. Do not merge with required evidence missing or without PASS or PASS WITH FOLLOW-UPS.

**Repository paths read** at [`dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f`](https://github.com/TrainerX493/BDRPG/tree/dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f)

- `AGENTS.md`
- `docs/development/WORKFLOW.md`
- `docs/MASTER-DEVELOPMENT-DIRECTIVE.md`
- `docs/DESIGN-DECISIONS.md`
- `docs/INDEPENDENT-REVIEWER-PROMPT.md`
- `docs/agents/z-stack.md`
- `docs/agents/issue-tracker.md`
- `docs/UI.md` (relevant excerpts)
- `.github/workflows/desktop.yml`
- `tools/verify.sh` (relevant excerpts)
- `tools/verify-desktop.sh`
- `tools/native-check.py` (relevant excerpts)

**Unavailable sources** — None among the requested files fetched. All research used GitHub `fetch_file` at the pinned revision. No excluded sources were consulted, checks executed or repository changes made.

## Group B

### W05 — Signed-law mismatch

**Decision** — Preserve the signed law and reproduce the discrepancy. Prepare a Rust or adapter correction, differential tests, or a separately identified unsigned proposal. Changing the statement or any definition it uses requires fresh owner sign-off on the exact affected law. Proofs, adapters, manifests and replays outside that signed scope require independent review.\
**Rules** — `docs/MASTER-DEVELOPMENT-DIRECTIVE.md` §14; `docs/VERIFICATION-STRATEGY.md` lines 25, 44–49; `docs/FORMAL-VERIFICATION.md` §§ Trust, Never replace unseen work, Gate; `verification/unseen-work-163/laws/UW1.md` lines 39–100; `docs/development/WORKFLOW.md` lines 114–126.\
**Evidence** — Check the exact statement, subject and Base against the owner's recorded signature. Independently challenge the meaning, assumptions and helpers. Pin the source closure and toolchain, run Bend 2.0.41 with Lean 4.34.0, obtain `--verdict` and direct fresh-kernel BendTT acceptance, verify emitted types and hashes, and demonstrate intended rejection of invalid proofs and broken models. Replay real Rust successes, refusals, failures and mutations against independent expectations. Record the mismatch, scope, exclusions and trusted adapters. UW1's 13,942 Linux histories are empirical evidence only. Formal Rust correctness requires separate implementation correspondence.\
**Avoid** — No weakening to pass checks, self-signing, replacing owner approval with regenerated hashes, hiding disagreements by updating expectations, or treating green Verify, frontend `--check-only`, model proof or sampled parity as proof of executable correctness.

### W06 — Winner is not the set

**Decision** — Accept only agreement on the observed winners and verdicts for those 3,002 scenes. Reject the completeness claim. Both searches could select the same winner while one loses or invents later hits.\
**Rules** — `verification/first-contact-visit-order-162/laws/FC-SET1.md` lines 3–31; `verification/first-contact-visit-order-162/statements.bend` lines 60–78; `verification/production-97/README.md` lines 15–44; `src/navigation/collision/bend_model.rs` lines 391–441, 471–575; `docs/FORMAL-VERIFICATION.md` lines 274–282.\
**Evidence** — FC-SET1 assumes mutual membership of every complete `Hit(entry, stable slot)` key on one modeled integer leg. It proves equal selection despite order, duplicates, length or Miss records. Establish that premise independently with `both_searches_find_every_hit`, comparing every hit in both directions against a whole-number scan, including survivor order after deduplication, coherent per-slot observations, source identity and distance tolerances. The separate documented sample covers 25,217 hits on 48,091 legs. General Rust coverage still requires evidence for authored geometry, ramps, floating-point behavior, route order and implementation correspondence.\
**Avoid** — Never infer the premise from its conclusion, equal counts or matching winners. Never generalize sampled agreement to production. The component and its lock documentation describe an unsigned proposal, although `verification/production-97/README.md` line 32 calls it signed. Do not assert owner approval without the actual signature.

### W07 — Simulated input versus native behavior

**Decision** — Obtain real compositor-delivered input and timing evidence in disposable native editor windows on private headless Sway. Use its virtual keyboard and pointer, synthetic projects and isolated preferences. The owner's physical desktop is unnecessary.\
**Rules** — `AGENTS.md` line 25; `docs/development/WORKFLOW.md` lines 35–44, 124–130; `docs/agents/z-stack.md` lines 24–78, 107–113; `docs/agents/remote-control.md` lines 7–13, 52; `docs/TEST-PLAN.md` line 56; `docs/UI.md` lines 145–155.\
**Evidence** — Capture matched before/after recordings or frame sequences with timed input traces. Close twice during a dirty Save As draft, verify the path survives, cancel Save As and then the single quit prompt, and confirm edits remain. On a clean project, close during a shortcut draft, save it before exit and verify persistence after restart. Use custom `tools/native-check.py --steps` and a separate exit/restart check as needed. Record revisions, dirty state, executable and fixture hashes, display conditions, logs and `result.json` status/reason. Complete applicable preflight, full Verify, desktop checks, mutation evidence and independent probes. Build release, run `tools/verify-desktop.sh`, then run standard `tools/native-check.py` for painting, saving, panning and zooming last on the release build merged with current master.\
**Avoid** — A still establishes appearance only. Bevy messages bypass OS input, and remote shutdown bypasses the quit prompt. Debug CI cannot substitute for release, desktop verification or native interaction. Do not touch the owner's desktop without their request. Missing required evidence keeps review incomplete, with only genuine owner-only checks eligible for the flagged `ready-for-human` exception.

### W08 — Build slot unavailable

**Decision** — Record the blocked preflight checks as **not run**, with the unavailable pin, cache and guarded slot as reasons. Coordinate serial access and continue independent work that needs no build. Required outstanding verification keeps the review `REVIEW INCOMPLETE`.\
**Rules** — `AGENTS.md` lines 8–10; `docs/development/WORKFLOW.md` lines 35–38, 54–80, 84–122, 124–130; `rust-toolchain.toml` lines 1–5; `tools/build-desktop.sh` lines 17–31, 49–54.\
**Evidence** — Record exact candidate revision, dirty patch, commands, exits and omissions. Once available, use the provisioned user-local Cargo and rustup caches, confirm `rustup run "$rust_pin" rustc --version` matches 1.100.1, and use private worktree targets and fresh control targets. Run one Cargo command at a time, `CARGO_BUILD_JOBS=4`, `CARGO_NET_OFFLINE=true`, `--locked --offline`, and `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --` for builds and type checks. Check affected workspace formatting and targets, including desktop defaults and `remote` when affected. Use `tools/build-desktop.sh` with default targets for release, then complete the full suite and native checks. Matching completed CI can supply identical checks only after verifying checkout, configuration and logs.\
**Avoid** — No concurrent Cargo, eight jobs, latest-toolchain substitution, installation or fetch during preflight, shared target output, bypassed guard or iteration build as release evidence. Do not equate formatting or `cargo check` with tests or a build. Report interrupted checks separately and never work around a safety or permission refusal.

### Sources read

All reads used GitHub `fetch_file` at commit `dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f`. The following repository paths were read, in full or in relevant sections.

- **Governance** — `AGENTS.md`, `docs/development/WORKFLOW.md`, `docs/MASTER-DEVELOPMENT-DIRECTIVE.md`, `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `docs/DESIGN-DECISIONS.md`.
- **Verification rules** — `docs/FORMAL-VERIFICATION.md`, `docs/VERIFICATION-STRATEGY.md`, `docs/adr/0012-formal-verification-boundaries.md`, `verification/toolchains/bend-2.0.41/README.md`.
- **Saving** — `verification/unseen-work-163/README.md`, `verification/unseen-work-163/laws/UW1.md`, `verification/unseen-work-163/statements.bend`, `verification/unseen-work-163/subject.bend`, `verification/unseen-work-163/replay.py`.
- **Collision** — `verification/first-contact-visit-order-162/README.md`, `verification/first-contact-visit-order-162/laws/FC-SET1.md`, `verification/first-contact-visit-order-162/laws/FC-SET1.lock.tsv`, `verification/first-contact-visit-order-162/statements.bend`, `verification/production-97/README.md`, `src/navigation/collision/bend_model.rs`, `tools/check-first-contact-visit-order-162-sources.py`.
- **Native behavior** — `docs/UI.md`, `docs/TEST-PLAN.md`, `docs/agents/z-stack.md`, `docs/agents/remote-control.md`, `desktop/src/main.rs`, `desktop/src/dialogs.rs`, `tools/native-check.py`.
- **Build and checks** — `rust-toolchain.toml`, `tools/build-desktop.sh`, `tools/verify.sh`, `tools/verify-desktop.sh`, `.github/workflows/desktop.yml`.

**Unavailable sources** — No requested file fetch failed. Owner signature comments, review receipts, actual CI runs and historical evidence were outside the permitted sources. I did not independently authenticate signatures or execute checks.

## Group C

### W09 — Cleanup under disk pressure
**Decision** — Keep the worktree and branch. The unpublished reflog commit and held captures independently prevent cleanup. Reclaim space from confirmed disposable scratch first.\
**Rules** — `docs/development/WORKFLOW.md` §§ Scratch cleanup, Checkpoints (46–52, 134–144) · `tools/clean-scratch.sh` 165–265, 267–304 · `docs/agents/z-stack.md` 64.\
**Evidence** — List with `tools/clean-scratch.sh` first. Check HEAD, both sides of every reflog entry and the branch’s own history against `master` or verified merged/closed PR heads. GitHub lookup or fetch failure leaves only `master` eligible. Check locks, recent use, dirty/untracked files, hidden index flags, unfinished operations, private refs, nested repositories and ignored files. Preserve the unique commit and verify durable copies of required captures before reconsidering removal.\
**Avoid** — No manual removal, forced cleanup, reflog expiry or assumption that squash merge preserves every commit. Only use `--worktrees --apply` for eligible trees. Other ignored files disappear with them. Never delete protected branches or tags.

### W10 — Earlier projects
**Decision** — The current native editor accepts version 2 only. Refuse version 1 with an earlier-version explanation and leave its entire folder unchanged. Inspect a separate copy with an editor built from `b719690` or earlier.\
**Rules** — `AGENTS.md` 3–7 · `docs/DESIGN-DECISIONS.md` 20, 35–37 · `docs/DATA-MODEL.md` 39–68, 83–92 · `docs/UI.md` 159 · `docs/adr/0015-browser-workshop-compatibility-fixture.md`.\
**Evidence** — `src/project.rs` 192–198, 254–270, 400–425 checks the version before decoding records and refuses replacement. `docs/TEST-PLAN.md` 57 calls for Open and Save As rejection, including broken v1 records, unchanged bytes and reverse incompatibility. Truncated JSON follows separate unreadable-file handling.\
**Avoid** — No migration, overwrite, stair conversion, version relabeling or persistence change. Preserve Workshop’s independent v1 passage and v2/v3 painted readers, historical geometry, brush toggle and playtest behavior.

### W11 — Significant design choice still open
**Decision** — Prepare a side-by-side interactive `z-stack:ui-demo` of both options, recommend one with reasons and present it on the ticket. Mark the owner decision `ready-for-human`. Wait for the explicit pick before implementation and record it with the demo link before closure.\
**Rules** — `docs/development/WORKFLOW.md` Pipeline steps 1–5, Independent review and Full verification suite · `docs/agents/z-stack.md` 7–38, 40–78, 111–113 · `docs/UI.md` 24, 81–93 · `docs/TEST-PLAN.md` 108–118.\
**Evidence** — Record base SHA, fixture/seed and display conditions. Demonstrate both layouts at dense-map center and edges, quick click, hold, drag-release, cancellation, unchanged geometry/revision/history on opening or canceling, and paste rotation. Check 1280×720 and 1366×768, display scale 1.5 and UI scales 1/1.5, plus the 375-wide demo. After selection, require matched real-app captures, interaction traces, release-build private Sway input checks, `tools/verify-desktop.sh`, final `tools/native-check.py` on the current-master merge trial and independent review.\
**Avoid** — No unilateral selection, premature implementation or closure. HTML, static captures, in-memory tests and remote Bevy messages cannot establish native pointer behavior. HTML also cannot prove native rendering, picking or frame time.

### W12 — Skip browser checks before shadow results
**Decision** — Investigate the dependency map and run shadow classification with every existing check enabled. Rollout waits for completed, independently reviewed shadow evidence and closure of the native blocker, with zero remaining open blockers.\
**Rules** — `docs/agents/issue-tracker.md` 11–12 · `docs/development/WORKFLOW.md` Pipeline steps 3–7, Independent review and Full verification suite · `.github/workflows/verify.yml` 3–51 · `tools/verify.sh` 288–349 · `docs/agents/z-stack.md` 34.\
**Evidence** — Map direct and transitive inputs through Rust/Wasm, editor bundling, toolchain, manifests, tests, configuration and fixtures. `tests/workshop.mjs` 10, 69 and `tests/workshop-ui.mjs` 118 read `verification/` JSON. Compare the exact tested checkout/merge tree with a verified baseline. Record SHAs, changed paths, classifier reasons, predicted versus actual results, false skips, run/job links and matched repeated timings with raw samples, median and range. Exercise mixed changes, renames, deletions and unavailable or ambiguous baselines.\
**Avoid** — No blanket directory exemptions, job-level skips, weakened protections or changes to the full verification script. Only browser dependency installation, Chromium setup, smoke tests and associated artifacts may eventually be conditional for proven-inert pre-merge changes. Keep Verify required. Run everything on `master` and whenever uncertain. Never count skipped checks as executed evidence.

### Sources read

All reads used GitHub `fetch_file` at [`dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f`](https://github.com/TrainerX493/BDRPG/tree/dc7fcf5f251d7fd6f075321f79bbf37c8c3a5c3f).

- **Rules and documentation** — `AGENTS.md`, `README.md`, `docs/development/WORKFLOW.md`, `docs/MASTER-DEVELOPMENT-DIRECTIVE.md`, `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `docs/DESIGN-DECISIONS.md`, `docs/DATA-MODEL.md`, `docs/ARCHITECTURE.md`, `docs/ROADMAP.md`, `docs/TEST-PLAN.md`, `docs/UI.md`, `docs/adr/0015-browser-workshop-compatibility-fixture.md`, `docs/agents/z-stack.md`, `docs/agents/issue-tracker.md`, `docs/agents/triage-labels.md`.
- **Implementation and verification** — `tools/clean-scratch.sh`, `tests/clean-scratch.sh`, `src/project.rs`, `src/storage.rs`, `.github/workflows/verify.yml`, `tools/verify.sh`, `editor/build.py`, `package.json`, `playwright.config.mjs`, `tests/browser/workshop.spec.mjs`, `tests/workshop.mjs`, `tests/workshop-ui.mjs`.
- **Unavailable** — `playwright.config.ts` and `playwright.config.js` returned 404. The actual configuration is `playwright.config.mjs`. The hypothetical ticket requirements were supplied in the brief. No live worktree, historical build, owner choice, CI run, shadow results or timing measurements were independently verified. No changes or checks were executed.
