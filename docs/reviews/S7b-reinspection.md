# S7b · Independent reinspection of the S7 corrections

- **Change reinspected:** commit `4a9a550` on `stabilize/p1-checkpoint-recovery` (diff `498d837..4a9a550`; 14 files), plus the GitHub issue body edits made at 2026-12-06T14:30Z to TrainerX493/BDRPG #1, #3, #4, #5, #6, #7, #16, #17 and #18.
- **Inputs read in full:** `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `AGENTS.md`, [S7 report](S7-repository-organization.md), [S7 resolution](S7-resolution.md).
- **Reviewer role:** independent reinspector. I didn't write the change, the S7 review or its resolution. I edited no tracked file, committed nothing and changed no GitHub state; I made only read-only `gh` queries. Builds and probes ran with `CARGO_TARGET_DIR` in the session scratchpad. This report is the only file I created in the worktree. (A one-line link-checker probe file was created and deleted in `docs/development/` during the run; `git status` was clean afterwards.)
- **Date:** 2026-12-06.

## Verdict

**PASS WITH FOLLOW-UPS.**

There are no Critical, High or Medium findings. All three S7 Medium findings are resolved. Of the ten Low findings, nine are resolved and L8 is partially resolved: two bare uses of "workshop" remain in the tracker, outside the locations S7 listed. S1 was declined with a sound justification. S2 was adopted, but the new path fails in one setup (N1).

The reinspection found three new Low findings (N1–N3) and four Suggestions (N4–N7). None blocks integration.

- The full verification suite passes: 56 Rust tests in debug and release, Node 13 + 10, and unchanged `walk` routes.
- Every quote and citation in the reworded ADRs appears in the cited source, and none makes a new design decision.
- The A09 medians match the resolution's raw table exactly. RSS reproduces to the KiB. Timings reproduce within about −10 % to +35 %.
- The integration-branch statements, the skill-link claims and all 75 relative links (including anchors) in the changed files are accurate.

## Commands run and observed results

| # | Command / check | Observed result |
|---|---|---|
| 1 | `git diff --stat 498d837..4a9a550`; `git diff --word-diff=plain` | 14 files. Prose-only changes, apart from the README/handoff `walk` paths (S2). |
| 2 | `gh api graphql … userContentEdits` for the 9 issues; diff of the previous edit against the latest | Each issue has 2 edits (07:51Z, 14:30Z). The latest edit is byte-identical to the current body for all 9. Every word-level change matches the resolution's description (details under each finding). |
| 3 | `cargo fmt --all -- --check` | exit 0 |
| 4 | `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0 |
| 5 | Same, `--target wasm32-unknown-unknown` | exit 0 |
| 6 | `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | 56 passed: lib 10, kernel 11, layout 4, movement_routes 1, project 10, storage 4, structural_history 4, traversal 12 |
| 7 | The same with `--release` | 56 passed |
| 8 | `python3 editor/build.py && node tests/workshop.mjs && node tests/workshop-ui.mjs` | Built `target/Passage Workshop.html`; 13 pass, 10 pass, 0 fail |
| 9 | `walk -- archive 2 4 5 1`; `walk -- archive 5`; `walk -- create <scratch>/sample-dungeon`; `walk -- project <scratch>/sample-dungeon 2 2 4 5 1` | 1→2 Door(1)→4→5→1 Portal, exit 0; "No connection from 1 to 5", exit 1; created maps 1 and 2; project walk identical, exit 0 |
| 10 | Toolchain | `cargo 1.100.1`, `rustc 1.100.1` from `$HOME/.cache/bdrpg` |
| 11 | `cargo build --release --locked --offline --example history_cost`, then 3 × 32 and 3 × 128 (batch A, immediately after the suite) | See the A09 table below |
| 12 | Same binary, 3 × 32 and 3 × 128 again (batch B, quiet host: load ~2.5, CPU 96 % idle) | See the A09 table below |
| 13 | `git archive 83a209d`, then build `history_cost` | **Does not compile**: `E0004 BoundaryKind::Opening not covered` (`src/navigation.rs:60`). `83a209d` is an in-progress checkpoint. |
| 14 | `git archive 23cc189` (a t3 checkpoint holding the same harness and the old A09 text), then build and run 3 × 32 and 3 × 128 | Built. RSS 5,108–5,124 / 77,284–77,300 KiB, not the old 4,048 / 65,888 KiB (see N3) |
| 15 | `git log --all --follow -- examples/history_cost.rs`; `git diff 23cc189 83a209d -- examples/history_cost.rs docs/HISTORY-COST.md` | The harness has one commit (`83a209d`) and no later change. |
| 16 | `git fetch`; `git rev-parse origin/master master origin/stabilize/p1-checkpoint-recovery`; `git rev-list --count`; `git ls-tree origin/master -- …`; `git ls-remote origin` | `origin/master` = `f5d8d0d`, local `master` = `85ed879`, the stabilization branch = `4a9a550`, 14 commits ahead, with `origin/master` an ancestor. `origin/master` lacks `docs/agents`, `GLOSSARY.md`, `docs/adr`, `docs/development/WORKFLOW.md`, `src/navigation/collision.rs`, `src/project.rs`, `tests/traversal.rs` and `tests/project.rs`. It has an older kernel (`dungeon.rs`, `navigation.rs`, `spatial.rs`, `records.rs`, `storage.rs`). Tag `checkpoint/stage1-stabilized` → `cda33f9`. |
| 17 | `comm` of `ls ~/.agents/skills` with `ls ~/.claude/skills`; `readlink`; `grep '^disable-model-invocation: *true'` in each SKILL.md | Unlinked: `find-skills`, `gba-coding`, `grill-me`, `grill-with-docs`, `to-questionnaire`, `to-spec`, `writing-for-agents`. `disable-model-invocation: true` on exactly 16 skills, which is the same set as the WORKFLOW slash-only list. |
| 18 | Python link checker (`-I`, GitHub-style slugs, duplicate-heading suffixes, code fences skipped), over all 14 changed files | 75 relative links, **0 broken**. A deliberately broken anchor probe was correctly reported. |
| 19 | Bare-"workshop" grep over the new docs and all 18 issue titles and bodies, excluding "Browser/Asset Workshop", `workshop.mjs`, `workshop-ui.mjs`, `workshop_abi` and `Passage Workshop` | New docs: none. Tracker: #7 **title** and #15 **body** (see L8) |
| 20 | `walk create target/sample-dungeon` from a scratch directory without `./target`, then with `mkdir target` | Without it: `target/sample-dungeon: No such file or directory (os error 2)`, exit 1. With it: created; the project walk is unchanged (see N1). |
| 21 | Tracker state for #4, #5, #10, #11, #12 and #18 (`gh issue view`, `gh api …/dependencies/blocked_by`) | #11 `ready-for-agent`, blocked by 10 and 5. #12 `ready-for-human`, blocked by 5. #18 in milestone P1, blocked by 1. #4 and #10 `ready-for-human`. |
| 22 | Source checks for each ADR citation (Master §3–§6, SPECIFICATION S1, DESIGN-DECISIONS, DATA-MODEL:47, GLOSSARY, FORMAL-VERIFICATION Gate, the original A08 row via `git log -S`) | See M3 and L1 |

### A09 figures

The resolution's raw table is internally consistent with its medians, and A09 reports those medians. I recomputed every median from the raw values:

- **32²:** fill 1655, evict 1536, p95 35, undo 2216, redo 1222 (µs, µs, µs, ns, ns). RSS 5,104 / 5,808 KiB.
- **128²:** fill 29215, evict 23860, p95 660, undo 5255, redo 2877. RSS 77,284 / 79,500 KiB.

A09 rounds these correctly: 1.655 ms, 1.536 ms, 35 µs, 2.2 µs, 1.2 µs, 29.2 ms, 23.9 ms, 660 µs, 5.3 µs and 2.9 µs.

My reruns (medians of three):

| Run | Size | fill µs | evict µs | p95 µs | undo ns | redo ns | fill RSS KiB | evict RSS KiB |
|---|---|---|---|---|---|---|---|---|
| A09 (resolution) | 32 | 1655 | 1536 | 35 | 2216 | 1222 | 5104 | 5808 |
| Batch A (hot, after build) | 32 | 2243 | 1926 | 45 | 2686 | 1646 | 5112 | 5812 |
| Batch B (quiet) | 32 | 1717 | 1428 | 36 | 2032 | 1222 | 5108 | 5808 |
| `23cc189` build | 32 | 1631 | 1517 | 36 | 1993 | 1123 | 5124 | 5824 |
| A09 (resolution) | 128 | 29215 | 23860 | 660 | 5255 | 2877 | 77284 | 79500 |
| Batch A | 128 | 34903 | 28816 | 902 | 5517 | 3748 | 77284 | 79500 |
| Batch B | 128 | 25894 | 27175 | 733 | 4125 | 2381 | 77284 | 79500 |
| `23cc189` build | 128 | 28971 | 27025 | 1056 | 4602 | 1753 | 77284 | 79500 |

- **RSS:** reproducible to within 20 KiB.
- **Quiet-host timings (batch B):** within −11 % to +14 % of A09, except eviction p95 at 128² (+11 %) and redo at 128² (−17 %).
- **Batch A:** ran right after a full build and test cycle, and was 20–36 % slower.

I judge the A09 medians reproducible within ordinary run-to-run variance. However, A09 states no variance (N2).

## Per-finding reinspection of S7

| S7 finding | Verdict | Evidence |
|---|---|---|
| **M1** #17 ignores the committed benchmark; A09 describes a different workload | **Resolved** | #17 now names and links `examples/history_cost.rs` and `docs/HISTORY-COST.md`, says "Extend … (do not write a second harness)" and lists the missing workloads. A09 describes the committed mixed-stroke workload in the same terms as `HISTORY-COST.md` and the harness source (paint 8 floors, 8 walls, 2 doors, erase 2, move start; 50 fill + 50 evict; 50 undo/redo), links both files, and records new medians that I reproduced (rows 11–12). The inbound link to `HISTORY-COST.md` now exists. Follow-ups: N2 and N3. |
| **M2** integration branch undefined | **Resolved** | WORKFLOW step 5 links [Checkpoints](../development/WORKFLOW.md#checkpoints), which names `stabilize/p1-checkpoint-recovery` and says why `master` is wrong. Handoff §1 (Default branch row), §12 (Implementer) and §14 say the same. Row 16 confirms that `origin/master` = `f5d8d0d` lacks the Stage 1 kernel files, tests, docs and skills configuration, and that local `master` = `85ed879`. |
| **M3** ADR 0001 settles an open question | **Resolved** | The new text is: "Designated surface-constrained regions are a later extension: a separate **Movement Mode** in designated areas (S1). How they relate to the **Navigation Graph** is not yet decided." "Later extension" is in DESIGN-DECISIONS:9, "designated areas" is in S1, and **Surface-Constrained Movement** is a **Movement Mode** in GLOSSARY:256–262. The ADR no longer decides the relationship. Attribution is slightly loose (N5). |
| **L1** ADR rationale uncited or strengthened | **Resolved** | **0002:** the lattice argument is marked "(Derived, not in the record: …)", after "The record preserves no further rationale". The Master §4 supersession sentence is verified. **0004:** quotes Master §5 "A shared logical boundary may have independent visual faces" accurately and marks the divergence argument as inferred. **0006:** the paraphrase of DESIGN-DECISIONS:15 ("Validate the existence and direction of a link, the physical route … and runtime permission separately") is faithful, and the consequence is marked inferred. **0016:** the original A08 row (`git log -S`) says "Preserve absence as unassigned. Introduce an explicit opening record … then test regeneration", which supports "so that absence and openness differ". The silent-closure argument is now "Inferred, not observed". **0014:** it now describes the current reader (cardinal v1 in named and positional form, which A11 and R1 M3 confirm) and paraphrases DATA-MODEL:47 ("Use the named form for interchange and future migration fixtures") accurately. The two invented rules are gone. |
| **L2** horizontal exact contact listed as untested | **Resolved** | A16 adds "(pinned at the collision-module interface since AR1; an end-to-end `compile` test remains in #5)". The test exists at `src/navigation/collision.rs:144` and was introduced in `a1988d9` (AR1). #5's bullet now reads "through `compile`" and names the module test. |
| **L3** #6 asks for an existing test | **Resolved** | "invalid dimensions," was removed from #6's list, with a pointer to `malformed_spatial_payloads_are_rejected_on_open` (`tests/project.rs:315`, which exists). |
| **L4** A03 duplicate cause sentence | **Resolved** | The second `InvalidStairRun` sentence was deleted. A03 now has one cause sentence. |
| **L5** skill list incomplete; symlink claim wrong | **Resolved** (docs); host links remain an owner action | The WORKFLOW slash-only list now has exactly the 16 skills with `disable-model-invocation: true` (row 17). WORKFLOW Skills and handoff §3 name the five unlinked upstream skills, and that set matches `comm` exactly. The other two unlinked entries, `find-skills` and `gba-coding`, have no upstream counterpart (S7 row 3). Pre-existing omission in the same paragraph: N7. |
| **L6** REVIEW INCOMPLETE omitted | **Resolved** | WORKFLOW lists the four verdicts and says that REVIEW INCOMPLETE blocks closing until the evidence is obtained or the owner accepts the gap. |
| **L7** summaries disagree with the tracker | **Resolved** | §11 item 7 matches the tracker (row 21): #11 is agent work after #10 and #5, and #12 is blocked by #5. §2 now names A03, A07, A09 and A13–A16 and links the register. The audit header puts #18 under "Process (P1)", and #18 is in milestone P1. §4's kinds include "process improvement". |
| **L8** bare "workshop" | **Partially resolved** | All the locations S7 listed in the docs are fixed: handoff :74, :75, :96 and :109, WORKFLOW :13 and ADR 0015, plus ADR 0002. The listed issue bodies are fixed too (#1, #7, #16, #18). The diffs confirm that #5, #6, #8 and #9 use the word only in `node tests/workshop*.mjs`. File names, paths and commands are unchanged: `tests/workshop.mjs`, `workshop_abi.rs`, `Passage Workshop.html`, the `0015-browser-workshop-…` file name and `editor/build.py` were all checked in the diff. **Remaining:** #7's **title** ("… in the workshop suite") and #15's S2 bullet ("… including the workshop."). S7 didn't list #15, and it listed issue bodies rather than titles. See N4. |
| **L9** Gate step 2 has no ticket | **Resolved** | #3 Scope states that the broader fixture is deferred, why (it is useful only if #2 shows Bend 2 runs repeatably), and when to file it. This is consistent with Gate step 5 ("Otherwise … leave Bend deferred"). Minor inconsistency in #3's Source line: N6. |
| **L10** ROADMAP P0 stale; #4 quotes it | **Resolved** | ROADMAP P0 now reads: "The native window opened on 2026-12-05; pointer input is unverified (#4)". This matches TEST-PLAN:105 and the screenshot. #4's Source line matches. |
| **S1** #13 labeled `bug` | **Kept, justified** | The Kind line carries the distinction, and keeping the label preserves defect triage. Acceptable. |
| **S2** `walk create ./sample-dungeon` writes into the repo root | **Adopted**, with a new edge case | README:16–17 and handoff §13 use `target/sample-dungeon`, which `/target/` in `.gitignore` covers. With `./target` present, the walk is unchanged (row 20). Without `./target` the command fails (N1). |

## New findings

### N1 · Low · The S2 path fails when `./target` doesn't exist

- **Location:** README.md:16–17; MANAGER-HANDOFF.md:181 (§13).
- **Evidence:** `walk create` doesn't create parent directories. Run from a directory without `./target`, `walk create target/sample-dungeon` printed `target/sample-dungeon: No such file or directory (os error 2)` and exited 1. After `mkdir target` it succeeded (row 20). `cargo run` creates `./target` only when the default target directory is used. This repository's own review practice sets `CARGO_TARGET_DIR` elsewhere, and so does any user with `build.target-dir`. In those cases the documented command fails on a fresh clone. A sample project kept under `target/` is also deleted by `cargo clean`.
- **Why it matters:** this is the README's first "save and reopen" instruction, and it now fails in a common agent setup where the old `./sample-dungeon` path worked.
- **Remedy:** prefix `mkdir -p target &&` in README and handoff §13, or note the requirement. Making `walk create` create parents is a behavior change for a later ticket.
- **Regression check:** run the README block in a fresh clone with `CARGO_TARGET_DIR` set elsewhere.

### N2 · Low · A09 states medians without variance, but #17's review check depends on "stated variance"

- **Location:** `docs/AUDIT-FOLLOW-UP.md` A09; #17 Verification ("checks the results reproduce within stated variance"); `docs/HISTORY-COST.md` (documents 7 runs per size).
- **Evidence:**
  - A09 gives single medians from 3 runs. The spread is only in `S7-resolution.md` (for example, undo at 128² ranges from 4,036 to 18,406 ns), and A09 doesn't link it.
  - My quiet-host batch differed from A09 by −17 % to +14 %, and a hot batch by up to +36 % (A09 table above).
  - HISTORY-COST.md's documented loop runs 7 samples per size, while A09 used 3 without saying it departed from the documented command.
- **Why it matters:** the next reviewer of #17 and the owner's history-representation decision need a tolerance to compare against. Without one, "reproduces" is a judgement call.
- **Remedy:**
  - Record a min–max range per metric in A09, or link the resolution's raw table.
  - Either use the documented 7 runs or note the deviation.
  - Name the host (CPU) rather than "the development host".

### N3 · Low · A09's explanation of the old figures implies a harness change that never happened

- **Location:** A09, last sentence: "came from a run whose workload no longer matches the committed harness and is not preserved".
- **Evidence:**
  - `examples/history_cost.rs` has a single commit (`83a209d`), the same commit that recorded the old A09 text. It has never changed (row 15), and it always ran mixed strokes, never "50 start changes only".
  - `83a209d` itself doesn't compile (row 13).
  - The same harness built at `23cc189`, which carries the old A09 text, reports RSS 5,108 / 77,284 KiB, not 4,048 / 65,888 KiB (row 14). So the old figures did not come from the committed harness at any reachable state.
  - The conclusion is right ("don't match … run isn't preserved"), but "no longer" suggests the harness once matched.
- **Why it matters:** this is a small accuracy defect in the register the owner's decision will rest on. A reader could go looking for an earlier harness version that doesn't exist.
- **Remedy:** "came from an unpreserved run of a start-change-only workload, which the committed harness has never performed."

### N4 · Suggestion · Two bare "workshop" uses remain in the tracker

- **Location:** #7 title; #15 body, S2 bullet.
- **Remedy:** change the #7 title to "… in the Browser Workshop suite" and #15 to "including the Browser Workshop". This completes L8.

### N5 · Suggestion · ADR 0001 attributes "separate Movement Mode" to S1

- **Location:** `docs/adr/0001-grid-assisted-navigation.md:3`.
- **Evidence:** S1 says only "Surface-constrained free movement may be used in designated areas such as villages". The classification as a **Movement Mode** comes from GLOSSARY:256–262, and "later extension" comes from DESIGN-DECISIONS:9. The resolution says the sentence "follows S1 and the decision register", but the ADR cites only S1. The content is supported, so this is not a new decision.
- **Remedy:** cite "(S1; decision register; glossary)".

### N6 · Suggestion · Small precision gaps in the edited tickets

- **#3:** the Source line still says "Gate steps 2–5" while Scope defers step 2. Consider "Gate steps 3–5 (step 2 deferred, see Scope)".
- **#17:** says the harness "does not yet cover … 64²". The harness accepts any size (`history_cost 64` runs). Only the documented loop in `HISTORY-COST.md` omits 64. Consider "the documented runs omit 64²".
- **#17:** links to `blob/stabilize/p1-checkpoint-recovery/…`. If that branch is deleted after the owner merges it, the links break. Consider commit permalinks, or update them to `master` at merge.

### N7 · Suggestion · WORKFLOW's model-invocable list omits two installed upstream skills

- **Location:** WORKFLOW "Skills", last paragraph. This predates `4a9a550`; the change didn't introduce it.
- **Evidence:** "Agents may use the others (`grilling`, … `research`)" reads as complete. However, `wizard` (linked) and `writing-for-agents` (unlinked) are also model-invocable upstream skills (row 17).
- **Remedy:** add them, or write "for example".

## Checks performed, not performed, and uncertainties

**Performed:** everything in the commands table:

- the full WORKFLOW suite;
- three benchmark batches (current head ×2, and `23cc189`), plus a build attempt at `83a209d`;
- issue edit-history diffs for all 9 issues;
- tracker labels and blockers;
- the branch and remote refs;
- the skill directories and frontmatter;
- a link and anchor check over all 14 changed files;
- the "workshop" sweep over the docs and all 18 issues;
- source checks for every ADR citation.

**Not performed / unavailable evidence:**

- **The original A09 run (1.468 ms / 26.318 ms).** It isn't preserved, so I could show only that it doesn't match the committed harness (N3), not what produced it.
- **Owner approval of #3's Step-2 deferral.** It is not recorded. The deferral follows S7's own remedy and the Gate's step 5, but it reorders the Gate, and the owner hasn't confirmed it.
- **Upstream skill byte-identity.** I didn't re-diff it against `mattpocock/skills@f72828b`; S7 did, and `4a9a550` touches no skill files.
- **Visual inspection.** Not applicable: no UI changed. The desktop probe was not built.
- **Benchmark host.** Timing variance depends on host load. I measured on the same development host, under different load, and didn't pin CPU frequency.

**Uncertain:** whether the 20–36 % slowdown in batch A was thermal or load-related. Batch B and the `23cc189` run, both on a quiet host, agree with A09.

## Recoverable checkpoint

- The worktree is at `4a9a550` (branch `t3/s7-reinspection-review`, identical to `origin/stabilize/p1-checkpoint-recovery`). It is clean apart from this uncommitted report. `editor/build.py` also wrote the git-ignored `target/Passage Workshop.html`.
- Scratch material in the session scratchpad (`/tmp/claude-1000/-home-trainerx493--t3-worktrees-BDRPG-t3-fd762d15-59b371bfe5b84175/2e388f96-909d-44a1-96bc-0c661b6ff03c/scratchpad/`) may be cleared:
  - `suite.sh` and `suite.log` (full suite plus benchmark batch A);
  - `bench2.log` (batch B) and `bench-23cc189.log`;
  - `links.py`;
  - `hist/` (issue edit-history JSON, plus the old, new and current bodies);
  - `old/` (`83a209d`) and `old2/` (`23cc189`), `git archive` copies;
  - `target/` and `target-old/`;
  - `fresh/` (the N1 probe).
- Every command is restated above, so each check can be reproduced.
