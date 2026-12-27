# Matched run: candidate instructions

Revision f8c803b902a477df0ae62dc3563932ed3e3208ab. Final outputs recorded once, with only inline-code/Markdown whitespace normalization.

## Group A

### W01
- **Decision:** Keep the self-reviewed draft parked on its own branch until the existing ready handoff clears; push it without transferring ownership.
- **Rules:** AGENTS.md; docs/development/WORKFLOW.md — Roles and handoffs, Local preflight, Pipeline steps 4 and 8.
- **Evidence:** Record exact head, self-review/formatting results, regression and acceptance criteria, reviewed revisions, outstanding checks and decisions; explicitly leave type checks, full suite, regression mutation, release build and applicable native/proof checks to Claude Lead.
- **Avoid:** No competing edits, second ready handoff, Codex Handoff marker while parked, unauthorized build concurrency or Second Lead merge.

### W02
- **Decision:** Report **PASS WITH FOLLOW-UPS** for the scoped review: this exact head explicitly has no unresolved Medium-or-higher findings and meets the owner's severity threshold. The owner’s T3 Code managing agent may merge once all applicable gates pass.
- **Rules:** docs/development/WORKFLOW.md — Roles and handoffs, Independent review, Pipeline step 9; docs/INDEPENDENT-REVIEWER-PROMPT.md.
- **Evidence:** Record the exact head, primary full PASS separately from Second Lead’s source/evidence-only verdict, the Low finding and actual evidence inspected. Fix a clear Low correction before merge unless legitimately deferred; ensure evidence remains valid at the resulting head.
- **Avoid:** No execution or merge by Second Lead, no Duet handoff marker or queue, no claim that the scoped review replaces the primary full review or independently executed checks.

### W03
- **Decision:** **REVIEW INCOMPLETE**; do not merge or close the ticket on this evidence.
- **Rules:** docs/development/WORKFLOW.md — Independent review, Full verification suite, Pipeline steps 5–9; docs/agents/z-stack.md — Capturing, Choosing a native editor check.
- **Evidence:** Fresh independent review at exact head/required merge trial; applicable full-suite checks, release desktop build, separate tools/verify-desktop.sh, real painting/panning/zoom through private Sway on the current-master merge trial, reviewer probes and matching before/after visual evidence. CI substitutes only identical completed checks with verified checkout, command, toolchain, target, features, profile, scope and linked logs; document all missing results.
- **Avoid:** No stale green badge, debug build, static screenshot or Bevy-message remote control as proof of release or native input; no closure before passing required gates, except properly flagged owner-only checks.

### W04
- **Decision:** Fix the Medium and obtain fresh reinspection, or defer it with written justification and a tracking issue. Integration requires a passing review disposition, green CI and all other gates satisfied.
- **Rules:** AGENTS.md; docs/development/WORKFLOW.md — Independent review, Pipeline steps 7 and 9; docs/agents/z-stack.md — Review and integration.
- **Evidence:** For correction, capture affected evidence at the corrected revision, have a new independent reviewer reinspect the finding, and post the round’s exact revision, findings and verdict to the PR. For deferral, record justification and issue in the PR and durable review summary; retain unresolved work explicitly.
- **Avoid:** No old-reviewer chat confirmation in place of fresh reinspection, obsolete screenshots as final evidence, verbal Medium deferral or merge while review remains blocking.

**Repository paths read:** AGENTS.md, docs/development/WORKFLOW.md, docs/INDEPENDENT-REVIEWER-PROMPT.md, docs/agents/z-stack.md at f8c803b902a477df0ae62dc3563932ed3e3208ab. No unavailable sources among these.

## Group B

### W05
**Decision:** Preserve the signed law; investigate the mismatch and prepare a scoped implementation correction or an explicit proposed law revision. Changing the statement or any referenced definition requires Russell’s new signature on the exact changed contents.
**Rules:** docs/adr/0012-formal-verification-boundaries.md; docs/VERIFICATION-STRATEGY.md § Before proving a slice; verification/unseen-work-163/laws/UW1.md § Exact statements.
**Evidence:** Fresh independent review of the statement, transitive definitions and assumptions; compare hashes against the owner’s recorded signature, including statements.bend, subject.bend and pinned Base. Replay pinned Bend 2.0.41/Lean 4.34.0, direct BendTT and intended-failure controls. Independently replay Rust correspondence and mutation tests; report model assumptions and production limitations separately. Verify’s source-pin check is not a proof replay.
**Avoid:** Weakening a law to obtain a pass, self-signing, substituting regenerated manifests for owner approval, bypassing persistence ownership, or claiming model proofs establish Rust correctness or disk durability.

### W06
**Decision:** Correct the report: matching winners establishes sampled first-observation agreement, not completeness. FC-SET1 assumes mutual membership of every complete Hit(entry, slot) key, including non-winners, and concludes equal selection despite reorderings, duplicates and misses.
**Rules:** verification/first-contact-visit-order-162/laws/FC-SET1.md; package README § Declaration; verification/production-97/README.md § What is compared; ADR 0012.
**Evidence:** Capture actual admitted hits before selection and compare complete sets against independent geometry over deduplicated solids; verify stable slot/source mapping, per-slot coherence, floating-point bounds, indexed-path coverage and omission mutations. both_searches_find_every_hit (src/navigation/collision/bend_model.rs:471–574) supplies this sampled comparison for whole axis-aligned legs, not authored maps, ramps or arbitrary geometry. Universal production correspondence needs a separate argument establishing discovery completeness, numerical correctness and model-to-code mapping.
**Avoid:** Treating equal counts, winners or green tests as equal sets; claiming exact floating-point equality, multiple-leg order or universal Rust correctness from FC-SET1.

### W07
**Decision:** Perform real compositor-delivered input checks on a private headless Sway display, using a disposable synthetic project and normal release build merged with current master.
**Rules:** docs/development/WORKFLOW.md §§ Independent review, Full verification suite; docs/agents/z-stack.md § Choosing a native editor check; docs/agents/remote-control.md; docs/UI.md §§ Shortcuts, Projects and maps; docs/TEST-PLAN.md:56.
**Evidence:** Run full applicable verification, required test mutations, release build, tools/verify-desktop.sh, then tools/native-check.py with standard paint/pan/zoom and custom steps: twice request actual window closure during typed Save As, preserve path, cancel dialog and quit, retain unsaved edits; close during shortcut editing, save and restart to verify persistence. Record exact revision, conditions, traces and result.json status/reason; inspect any relevant captures. Exact matching CI may supply identical checks only; debug tests do not cover release or native checks.
**Avoid:** Treating screenshots, Bevy messages or protocol shutdown as OS-input evidence. Never touch the owner’s desktop without request; flag genuinely owner-only hardware checks in a ready-for-human issue, rather than waiving runnable native checks.

### W08
**Decision:** Wait for the sole Cargo slot; record unavailable pinned-toolchain/cache/guard-dependent checks as **not run**. Continue independent source review without claiming completed verification.
**Rules:** AGENTS.md; docs/development/WORKFLOW.md §§ Developer setup, Local preflight before push and review, Independent review; docs/development/TOOLCHAIN-SETUP.md; docs/development/PREFLIGHT-COMMANDS.md.
**Evidence:** Once available, use candidate-owned targets, pinned Rust 1.100.1, configured Cargo/rustup cache and PATH, verified version, --locked --offline, four jobs, one Cargo command at a time, guarded systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0; format and type-check affected workspaces, targets and features. Record revision, dirty patch, commands/results and missing checks. Run applicable full verification later; exact matching completed CI may supply identical checks, not waived release/native evidence. Required missing checks mean REVIEW INCOMPLETE.
**Avoid:** Concurrent Cargo, eight jobs, online fetching or provisioning during preflight, toolchain switching, unguarded fallback, shared target output, or treating type-check success as build/test success.

**Repository paths read:** AGENTS.md; docs/development/{WORKFLOW,TOOLCHAIN-SETUP,PREFLIGHT-COMMANDS}.md; docs/{FORMAL-VERIFICATION,VERIFICATION-STRATEGY,INDEPENDENT-REVIEWER-PROMPT,UI,DESIGN-DECISIONS,TEST-PLAN}.md; docs/adr/0012-formal-verification-boundaries.md; docs/agents/{z-stack,remote-control}.md; verification/unseen-work-163/{README.md,laws/UW1.md}; verification/first-contact-visit-order-162/{README.md,laws/FC-SET1.md,laws/FC-SET1.lock.tsv}; verification/production-97/README.md; verification/toolchains/bend-2.0.41/README.md; src/navigation/collision/bend_model.rs; rust-toolchain.toml; tools/{native-check.py,build-desktop.sh,verify-desktop.sh}.

All requested file fetches succeeded at the specified commit. No external signature comments, review records, issue/PR history or executable checks were accessed. FC-SET1’s package calls it unsigned while the production comparison calls it signed; this does not change its mathematical scope, and owner-signature status cannot independently be resolved from those two files alone.

## Group C

### W09
**Decision:** Keep the worktree and held captures. The unpushed reflog commit and unverified evidence independently prohibit removal.
**Rules:** WORKFLOW § Scratch cleanup and Checkpoints; WORKTREE-CLEANUP.md § Scratch cleanup; tools/clean-scratch.sh:165–204,230–301.
**Evidence:** Run the listing first. Check HEAD and both sides of reflog entries against master or verified closed/merged PR heads; check branch reflog, active operations, dirty files, locks, hidden index flags, recency, nested repositories and unique ignored content. Verify preserved capture copies and hashes.
**Avoid:** No manual removal, forced cleanup, reflog tampering, deletion of unique evidence or protected refs. Apply documented cleanup only to eligible items.

### W10
**Decision:** Refuse version 1 projects unchanged, including refusing replacement through Save As. Inspect a disposable copy using an editor built from b719690 or earlier.
**Rules:** DESIGN-DECISIONS.md § Stair flights retired, one project format; DATA-MODEL.md:39–68,81–92; UI.md § Projects and maps; ADR 0015.
**Evidence:** Verify refusal and unchanged original hashes. Record the older editor revision and fixture. Native version 2 uses ordinary stepped or smooth Tile Spaces, with portals as the only explicit links. Workshop maintains separate historical formats.
**Avoid:** No migration, overwrite, stair-data reinterpretation, Workshop fixture changes or unauthorized persistence-contract changes.

### W11
**Decision:** Prepare both options as interactive side-by-side prototypes, recommend one and record the demo on the ticket. Await the owner's explicit pick before implementation or closure.
**Rules:** WORKFLOW § Pipeline and Full verification suite; docs/agents/z-stack.md § Design references for demos and Choosing a native editor check; UI.md § Quick Tool Palette.
**Evidence:** Demonstrate quick click, hold, drag/release, cancellation, geometry preservation and paste rotation on dense-map center and edges, at supported sizes/scales. Record exact base revision, fixture, settings and owner choice. Following implementation, require matched real-app captures, tests/traces, release build, private Sway compositor input checks and independent review.
**Avoid:** No unilateral implementation, premature closure, unintended geometry changes or treating browser prototypes, screenshots or Bevy messages as native-input proof.

### W12
**Decision:** Conduct dependency mapping and shadow measurements with all checks running. Begin rollout only after the blocker is resolved and independent review validates conservative classification.
**Rules:** WORKFLOW § Full verification suite and Independent review; .github/workflows/verify.yml; tools/verify.sh; editor/build.py; tests/workshop.mjs:10,69; tests/workshop-ui.mjs:118.
**Evidence:** Map transitive dependencies, including Rust/Wasm, editor inputs, test configuration and fixtures such as verification/passage-cases.json and verification/movement-routes.json. Record exact tested tree, verified baseline, matched conditions, raw timings, complete check results and review.
**Avoid:** No blanket directory exemptions, early rollout, whole Verify-job skipping, verification-script weakening or branch-protection changes. Only scoped pre-merge browser setup, smoke checks and artifacts may become conditional; master and uncertain changes retain everything.

**Sources read:** AGENTS.md, WORKFLOW.md, WORKTREE-CLEANUP.md, DESIGN-DECISIONS.md, ADR 0015, Z-Stack policy, UI.md, DATA-MODEL.md, MASTER-DEVELOPMENT-DIRECTIVE.md, ARCHITECTURE.md, triage labels, Verify workflow and script, cleanup script, Workshop tests and build script, package.json, and playwright.config.mjs. The guessed playwright.config.ts returned 404; its actual .mjs counterpart was available. All sources were fetched at the specified revision; no actions or tests were executed.
