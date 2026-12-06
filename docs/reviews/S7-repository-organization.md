# S7 · Independent review of repository organization, backlog and handoff

- **Head reviewed:** `b5dc50e` (branch `t3/review-s7-repository-organization`, identical to `origin/stabilize/p1-checkpoint-recovery`). Commits in scope: `30fb0b8`, `4578f0c`, `fb21021`, plus the later handoff edits in `a5fe3ae` and `b5dc50e`, and the R1d corrections in `cda33f9`.
- **Reviewer role:** independent review agent, following `docs/reviews/briefs/S7-repository-organization.md` and `docs/INDEPENDENT-REVIEWER-PROMPT.md`. I did not implement any of this work. I edited no tracked file, committed nothing, and changed no GitHub state; I made only read-only `gh` queries. Mutations ran in a `git archive` copy in the session scratchpad with a separate target directory. This report is the only file I created in the worktree.
- **Date:** 2026-12-06.
- **Excluded by instruction:** the MANAGER-HANDOFF §9 rows AR1b and S7, which are intentionally "_not yet reviewed_".

## Verdict

**PASS WITH FOLLOW-UPS.**

There are no Critical or High findings. Three Medium findings need correction, or a documented justification for deferral. Ten Low findings and two Suggestions are recorded.

- The skill configuration is faithful to the recorded choices.
- The approved AGENTS.md text is preserved verbatim.
- All 31 matching installed upstream skills are byte-identical to `mattpocock/skills@f72828b`.
- The full verification suite passes and reproduces the handoff's numbers exactly.
- The R1d corrections G1 and G2 are pinned by tests, which I confirmed by mutation.
- Every relative link I checked resolves.

The defects are about accuracy:

- one ticket ignores an existing benchmark;
- the branch a new implementer should start from is undefined;
- one ADR sentence settles a design question that the sources leave open;
- several smaller staleness and wording gaps.

## Commands run and observed results

| # | Command / check | Observed result |
|---|---|---|
| 1 | `git diff 83a209d HEAD -- AGENTS.md` | Only additions. One "development workflow" line, then the `## Agent skills` block. The five approved paragraphs are unchanged. |
| 2 | `diff` of `~/.agents/skills/setup-matt-pocock-skills/{domain,triage-labels,issue-tracker-github}.md` against `docs/agents/*.md` | `triage-labels.md` is identical. `domain.md` and `issue-tracker.md` differ only by an appended "BDRPG precedence" or "BDRPG-specific rules" section. The PR flag is left at the default "no". |
| 3 | `git clone https://github.com/mattpocock/skills`, then `git checkout f72828b1963140a33111a18bb3c4c64ebac305bc` (commit date 2026-12-05 12:04 UTC), then `diff -r` against every `~/.agents/skills/<name>` | 31 skills **SAME**. 9 have no upstream counterpart (`find-skills`, `gba-coding` and 7 `omarchy*` system skills), so they are out of scope. No upstream SKILL.md was modified. |
| 4 | Read `disable-model-invocation` in each installed SKILL.md; compared `~/.claude/skills` with `~/.agents/skills` | See L5 |
| 5 | `gh label list`; `gh api repos/TrainerX493/BDRPG/milestones?state=all` | The five canonical labels exist. `wontfix` keeps GitHub's default description. Milestone 1 "P0 · feasibility" has 4 open issues and milestone 2 "P1 · spatial kernel and persistence" has 14. None are closed. |
| 6 | `gh issue view N --json title,body,labels,milestone` for #1–#18; `gh api …/issues/N --jq .issue_dependencies_summary`; `gh issue view N --json blockedBy`; comments | All 18 are open. Edges: 1→18, 2→3, 5→{8,9,11,12}, 8→9, 6→15, 10→11, 13→14. #8 and #9 each carry one AR1 contract comment. |
| 7 | `cargo fmt --all -- --check` | exit 0 |
| 8 | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0 |
| 9 | `cargo clippy … --target wasm32-unknown-unknown -- -D warnings` | exit 0 |
| 10 | `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | **56 passed**: lib 10, kernel 11, layout 4, movement_routes 1, project 10, storage 4, structural_history 4, traversal 12 |
| 11 | The same with `--release` | 56 passed |
| 12 | `python3 editor/build.py && node tests/workshop.mjs && node tests/workshop-ui.mjs` | Built. 13 passed and 10 passed, 0 failed. |
| 13 | `cargo run --offline --example walk -- archive 2 4 5 1`; `… -- archive 5` | 1→2 (Door 1)→4→5→1 (Portal), exit 0. "No connection from 1 to 5", exit 1. |
| 14 | Rust 1.100.1 (`cargo 1.100.1`, `rustc 1.100.1`) from `$HOME/.cache/bdrpg`, with `CARGO_TARGET_DIR` in the scratchpad | n/a |
| 15 | R1d mutation: `MAX_MAP_STAIR_RISERS` set to 4095, then 4097, then restored to 4096, with `cargo test --release --test traversal` | 4095: `default_dimensions_derive_exactly_341_one_storey_flights` **FAILED** (`tests/traversal.rs:540`). 4097: **FAILED** (`:541`). 4096: 12/12 pass. Every other traversal test passed under both mutations. |
| 16 | G1 mutation: after the budget is spent, return `StairBudgetExceeded` without geometric validation | `stair_budget_uses_a_prefix_rule_in_transition_order` **FAILED** (`tests/traversal.rs:484`, flight 8 expected `InvalidStairRun`) |
| 17 | Link checker: Python, `-I` | 89 relative links checked across these files, with GitHub-style anchors: README, AGENTS, GLOSSARY, `docs/development/*`, `docs/agents/*`, `docs/adr/*`, DESIGN-DECISIONS, AUDIT-FOLLOW-UP, `docs/reviews/briefs/*` and the R1 and AR1 resolutions. **0 broken.** The only non-resolving target is a pre-existing `chatgpt-conversation://` source link in README:74, from `85ed879`, which is not a repo link. The backtick paths in AGENTS.md also exist. |
| 18 | `git fetch`; `git rev-parse origin/master`; `git ls-remote --tags origin`; `git rev-parse master` | `origin/master` = `f5d8d0d`. The stabilization branch is pushed at `b5dc50e`. Tag `checkpoint/stage1-stabilized` → `cda33f9` locally and on the remote. Local `master` = `85ed879`. `3ed9832` exists and is the R1 commit. |
| 19 | Code spot-checks | `FollowError` order in `Preview::try_follow` (`src/navigation.rs:537-552`): MissingLink, WrongOrigin, Blocked or AbstractStair, Denied. `Elevation::meters` and `Cell::center_meters` use `Dimensions::default()` (`src/spatial.rs:42,117`). Every module path in handoff §6 exists. The desktop crate is its own workspace, so `spikes/desktop/target/debug/bdrpg-desktop-probe` is the correct path. |

## Review by area

1. **Skill configuration: consistent.**
   - The AGENTS block matches the template.
   - The issue tracker is GitHub `TrainerX493/BDRPG`, and the triage labels are the canonical five, with `triage` installed.
   - The domain layout is single-context.
   - `CLAUDE.md` is absent, so editing AGENTS.md follows the skill's rule.
   - The approved text is preserved, and upstream is unmodified.
   - Issues: L5 only.
2. **Tracker: facts accurate, with gaps.**
   - Every open audit row (A03, A07, A09, A13–A16) and every P0 gap (toolchain, Bend, pointer) has a ticket.
   - The A16 items map completely onto #5, #6 and #7.
   - There is no P2+ feature work, and nothing is closed or marked done.
   - The ticket kinds distinguish confirmed defects (#8), an unconfirmed hypothesis (#13), incomplete implementation, research, environmental blockers and owner decisions.
   - The R1-derived facts in #5, #6, #7, #8, #9, #14 and #15 match `R1-stage1-kernel.md` (adv_cause probe, 524,288 inputs, about 0.5 s, S1/S2 text) and A13 (timings).
   - The blocking edges are coherent.
   - Issues: M1, L2, L3, L9 and part of L7.
3. **GLOSSARY and ADRs: largely faithful to the Master.**
   - The Master/DESIGN-DECISIONS supersession is recorded (0002, 0015).
   - Unpreserved rationale is flagged in 0001, 0002 and 0009.
   - Issues: M3 (a new decision in 0001), L1 (rationale that is uncited or strengthened) and L8 (terminology).
4. **WORKFLOW.md: complete pipeline.**
   - It retains all mandatory review rules: the reviewer did not implement, evidence is executed, Critical and High block, a Medium is fixed or deferred with justification, and a new reviewer reinspects.
   - The listed commands all ran and passed (rows 7–13).
   - Issues: M2, L5 and L6.
5. **MANAGER-HANDOFF.md: all 14 items present.**
   - §1–§3, §5–§9 (excluding AR1b and S7), §13 and §14 are factually accurate against git, GitHub and my runs. §8 reproduces exactly: 56 tests, 13 + 10 Node tests, and the walk routes.
   - Issues: M2, L5, L7 and S2.
6. **R1d G1–G3.**
   - G1 wording is fixed in ARCHITECTURE:42 and the doc comment `src/navigation.rs:189-194`, and it is pinned (row 16).
   - G2 is pinned by literal values, and both ±1 mutations fail (row 15).
   - G3 is fixed in A13 and DATA-MODEL:31, but only **partly** in A03 (L4).
7. **Navigability:** all links resolve (row 17). `docs/HISTORY-COST.md` has no inbound link (see M1).

## Findings

### M1 · Medium · #17 ignores the committed history benchmark, and A09 describes a different workload

- **Location:**
  - GitHub issue #17, the "Context" and "What to build" sections;
  - `docs/AUDIT-FOLLOW-UP.md` row A09;
  - `examples/history_cost.rs`;
  - `docs/HISTORY-COST.md`.
- **Evidence:**
  - #17 says the measurements so far used "only start changes". It asks the implementer to build "a reproducible benchmark of mixed edits … committed and runs with one documented command".
  - That harness already exists. It came in with `83a209d`, the same commit as A09's numbers:
    - `examples/history_cost.rs` runs paint-floor, wall, door-conversion, erase and start-change strokes (lines 18–83). It reports eviction p95 and RSS.
    - `docs/HISTORY-COST.md` documents it as exactly such a mixed-stroke benchmark, with one documented command loop.
  - Neither #17 nor A09 mentions either file. `grep -rl HISTORY-COST` finds no inbound link from any other doc.
- **Why it matters:**
  - The brief requires accurate facts and no duplicated work. An implementer following #17 will likely write a second harness.
  - A09's "50 successive start changes" contradicts the committed harness's documented workload. A09 is the register an owner decision on the history representation will rest on.
- **Remedy:**
  - Edit #17 to "extend `examples/history_cost.rs`": add openings, layout surfaces, anchors, stair runs, branch undo/redo and 64².
  - Reconcile A09's workload description with `HISTORY-COST.md`, or state which run produced the 1.468 ms and 26.318 ms figures.
  - Link `HISTORY-COST.md` from A09 or README.
- **Regression check:** none. This is a documentation and ticket correction.

### M2 · Medium · The branch a new ticket should start from is undefined, and the obvious reading is wrong

- **Location:**
  - `docs/development/WORKFLOW.md:14` (step 5: "branches from the integration branch");
  - WORKFLOW "Checkpoints" ("The default branch is `master`");
  - MANAGER-HANDOFF §12 and §14.
- **Evidence:**
  - WORKFLOW never defines "integration branch".
  - `origin/master` is `f5d8d0d`, which is 12 commits behind `b5dc50e`. `git ls-tree f5d8d0d` contains none of `docs/agents/`, `GLOSSARY.md` or `src/navigation/collision.rs`.
  - Handoff §1 explains that the stabilization branch is unmerged. However, §14 ("Next ticket: #1") and §12 ("one per ticket, on its own branch or worktree") do not say where to branch from.
  - Default tooling, including this harness's own convention, branches independent work from the default branch.
- **Why it matters:** the next implementer for #1 or #5 could branch from `master` and lose the whole Stage 1 kernel, its tests, the docs and the skills configuration. The tickets then cite files that do not exist there.
- **Remedy:**
  - State explicitly in WORKFLOW step 5 and handoff §14: "integration branch = `stabilize/p1-checkpoint-recovery` until the owner merges it into `master`".
  - Or merge first, which is an owner decision.

### M3 · Medium · ADR 0001 states a design decision the sources leave open

- **Location:** `docs/adr/0001-grid-assisted-navigation.md:3`. The sentence is: "Designated surface-constrained regions are a later extension of the same graph, not a second grid."
- **Evidence:**
  - The Master §6 says "designated surface-constrained free movement".
  - SPECIFICATION S1 says "Surface-constrained free movement may be used in designated areas".
  - DESIGN-DECISIONS (Construction and movement) says only "Support designated surface-constrained regions as a later extension".
  - GLOSSARY defines **Surface-Constrained Movement** as a distinct **Movement Mode** ("continuous movement").
  - The ADR's own "Considered Options" quotes S1's "designated surface-constrained movement as a separate mode".
  - No source says these regions extend *the same navigation graph*.
- **Why it matters:**
  - The directive for this stage forbids new design decisions.
  - Whether village free movement is modeled inside the navigation graph or as a separate surface-constrained mode is an architectural choice for P3 and later.
  - An ADR is exactly what later agents are told not to reopen without the owner (WORKFLOW step 1).
- **Remedy:** reword to the register's text, for example "Designated surface-constrained regions are a later extension (a separate Movement Mode in designated areas); how they relate to the Navigation Graph is not yet decided." Or obtain and record the owner's decision.

### L1 · Low · Several ADR rationales are reconstructed or strengthened without citation

The `30fb0b8` commit says "rationale is cited or marked as not preserved", but:

- **0002:** the claim that non-cardinal equal-length segments miss integer lattice points is a correct derivation. It appears in no source, yet it is presented beside "the record preserves no further rationale". Label it "derived".
- **0004:** "Separate opposing walls per cell side. Rejected: the two halves could diverge…" has no source. The GLOSSARY "Avoid" entry names the term but gives no reason.
- **0006:** "Folding permission into links. Rejected, because runtime state would then rewrite derived navigation…" is uncited.
- **0016:** "a later exterior-wall regeneration silently closed the designer's opening, and the edge's identity was lost" goes beyond the original A08 row ("Native Open removes a boundary … introduce an explicit opening record"). No recorded observation of the silent closure exists.
- **0014:**
  - "Readers must accept every supported older version, in both named and positional form" turns a description of current behavior into a rule. DATA-MODEL:47 says "Use the named form for interchange and future migration fixtures".
  - "Each new map schema needs a migration fixture written by hand" is likewise not in DATA-MODEL or DESIGN-DECISIONS.

**Remedy:** cite a source, mark the sentence "(inferred; not in the record)", or soften it to what the sources say.

### L2 · Low · A16 and #5 list "horizontal exact contact" as untested, but a module test pins it

- **Evidence:**
  - `horizontal_contact_at_exactly_half_the_body_width_grazes` (`src/navigation/collision.rs:144`, added in `a1988d9`) asserts that a post at 250 mm grazes and one at 249 mm blocks.
  - A16 and #5's last bullet are unchanged, and #5 has no comment.
- **Remedy:**
  - Mark the case covered at the collision interface.
  - Or re-scope #5 to a `compile`-level test, keeping #5's "one subgrid unit closer" wording.

### L3 · Low · #6 asks for an invalid-dimensions load test that already exists

- **Evidence:**
  - #6 lists "invalid dimensions" among the malformed `spatial` payloads.
  - `malformed_spatial_payloads_are_rejected_on_open` (`tests/project.rs:313-340`) already asserts `InvalidDimensions` for `elevation_mm` 100 001 and `step_mm` 0.
  - A16 deliberately omits this case (R1d F5).
- **Remedy:** drop the case from #6, or say it is covered.

### L4 · Low · G3 is only partly applied to A03, although R1-resolution says it is done

- **Evidence:** A03 still contains both "Other runs report `InvalidStairRun`" and "Noncardinal, same-cell and over-steep runs report `InvalidStairRun`". `docs/reviews/R1-resolution.md:53` says "A03's duplicate cause list removed".
- **Remedy:** delete the second sentence.

### L5 · Low · The skill invocation list and the symlink claim are inaccurate

- **The invocation list is incomplete.**
  - WORKFLOW "Skills" lists the slash-only skills, and handoff §3 says "See the workflow for the full list".
  - The list omits `ask-matt`, `teach`, `to-questionnaire` and `wait-what`, all of which have `disable-model-invocation: true`.
- **The symlink claim is not fully true.**
  - Handoff §3 says the skills are installed "with symlinks in `~/.claude/skills`".
  - Seven installed skills have no symlink there: `to-spec`, `grill-me`, `grill-with-docs`, `to-questionnaire`, `writing-for-agents`, `find-skills` and `gba-coding`.
  - WORKFLOW names three of these: step 2 uses `/to-spec`, and `/grill-me` and `/grill-with-docs` are in its slash list.
  - Claude Code sessions on this host therefore cannot invoke `/to-spec`. This is environmental, outside the repo.
- **Remedy:**
  - Complete the list.
  - Either add the missing links (owner action) or say which harness sees which skills.

### L6 · Low · WORKFLOW omits the REVIEW INCOMPLETE verdict

- **Location:** WORKFLOW "Independent review", third bullet: "The report ends with PASS, PASS WITH FOLLOW-UPS or CHANGES REQUIRED."
- **Evidence:** `INDEPENDENT-REVIEWER-PROMPT.md` defines four verdicts, including REVIEW INCOMPLETE. WORKFLOW claims to be the permanent pipeline.
- **Remedy:** add REVIEW INCOMPLETE, and say that it blocks closing the ticket.

### L7 · Low · The handoff and register summaries disagree with the tracker in small ways

- Handoff §11 item 7 lists "**#10** → **#11**, **#12**" as owner tasks. However:
  - #11 is `ready-for-agent`;
  - both #11 and #12 are also blocked by #5, an edge that §11 omits.
- Handoff §2 says "Open: the audit rows below", but no audit rows follow.
- The AUDIT-FOLLOW-UP header lists "#18 (CI)" under "Feasibility", but #18 is in milestone P1.
- Handoff §4's list of ticket kinds omits "process improvement" (#18).

**Remedy:** align the four places.

### L8 · Low · New docs use the bare word "workshop", which the glossary forbids

- **Evidence:**
  - GLOSSARY "Flagged ambiguities" says: "Workshop: Resolved: write **Asset Workshop** or **Browser Workshop**, never the bare word."
  - The bare word appears in MANAGER-HANDOFF:74, 96 and 109, WORKFLOW:13, ADR 0015:7–8, and the bodies of #1, #5–#9, #16 and #18.
- **Remedy:** qualify the word in the new docs. Pre-existing AGENTS.md text is approved; leave it.

### L9 · Low · FORMAL-VERIFICATION Gate step 2 has no ticket, although #3 cites it

- **Evidence:**
  - Gate step 2 asks for a shared fixture "for heading steps, elevation matching and directed connections" with ordinary, blocked, malformed and ambiguous cases, plus "an independent Rust reference validator".
  - #3 cites "Gate steps 2–5" but scopes only the 54 deletion-membership cases.
- **Remedy:** either state in #3 that the broader Gate step 2 fixture is deferred, and why, or add it to #3's scope.

### L10 · Low · The ROADMAP P0 row is stale, and #4 quotes it

- **Evidence:**
  - ROADMAP P0 says "Native window and pointer checks need a compositor".
  - The window check passed on 2026-12-05 (TEST-PLAN Stage 1, the screenshot and handoff §2).
  - #4's Source line quotes the stale sentence.
- **Remedy:** update P0 to say that the window is verified and the pointer is pending (#4).

### S1 · Suggestion · #13's labels

#13 is labeled `bug` while its Kind is "Unconfirmed defect (hypothesis)". Consider `enhancement` until the defect is reproduced, or keep the label and rely on the Kind line. Either is defensible.

### S2 · Suggestion · Handoff §13 writes into the repo root

`cargo run … walk -- create ./sample-dungeon` creates an untracked directory in the repository root, and `.gitignore` covers only `target/`. Suggest a path under `target/` or `/tmp`, or ignore `sample-dungeon/`. README has the same command and predates this work.

## Unavailable evidence and uncertainties

- **Owner inputs:**
  - the owner's glossary draft and their answers (handoff §5);
  - the owner's approval of the ticket breakdown and of #18 ("Stage 4 backlog review").
  These are not in the repo or the tracker, so I could not verify them.
- **Architecture review report:** the 9-candidate report from Stage 5 was a temporary file. I verified only candidate 5's factual claim (row 19).
- **AR1 byte-identity claims:** the "7,300 seeded maps" (handoff §7) were not rerun. That belongs to AR1b.
- **Desktop probe:** not built or run, and pointer input is unverified (#4). There was no visual inspection, and none was needed, because S7 changes no UI.
- **Bend 2:** not installed. S7 makes no new formal claims.
- **Skills.sh provenance:** I compared installed file contents with upstream, not how they were installed.
- **Handoff tag:** `checkpoint/handoff-2026-12-06` does not exist yet. This is expected (handoff §9).
- **ADR 0002's lattice argument:** checked by reasoning only, not by computation.

## Recoverable checkpoint

- The worktree is clean at `b5dc50e` apart from this report, which is uncommitted.
- Scratch material is in the session scratchpad and may be cleared:
  - `suite.log`;
  - `issues.txt` (all 18 issue bodies, dependencies and blockers);
  - `links.py`;
  - `upstream/skills` (clone at `f72828b`);
  - `mut/` (a `git archive` copy, with the constant restored to 4096 and the G1 mutation still applied);
  - `target/` and `target-mut/`.
- Every mutation and command is restated above, so each can be reproduced.
