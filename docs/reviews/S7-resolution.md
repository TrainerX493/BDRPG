# S7 resolution

Responses to the [S7 review](S7-repository-organization.md) of `b5dc50e` (verdict PASS WITH FOLLOW-UPS: no Critical or High findings, 3 Medium, 10 Low, 2 Suggestions). All Medium findings are fixed. The corrections are submitted for independent reinspection as S7b.

GitHub issue bodies were edited in place. Their text before these corrections is in the issue edit history.

| Finding | Severity | Resolution |
|---|---|---|
| M1 · #17 ignores the committed history benchmark; A09 describes a different workload | Medium | Fixed. #17 now says to extend `examples/history_cost.rs` rather than write a second harness, and lists what the harness lacks (openings, layout surfaces, anchors, stair runs, branching undo/redo, 64², snapshot size). A09 now describes the committed mixed-stroke workload, links [HISTORY-COST.md](../HISTORY-COST.md) and the example, and records fresh medians from three runs per size on 2026-12-06. The earlier 1.468 ms and 26.318 ms figures don't match the committed harness's output; their run isn't preserved, and A09 says so. |
| M2 · the integration branch is undefined | Medium | Fixed. WORKFLOW step 5 and Checkpoints, and handoff §1, §12 and §14, state that the integration branch is `stabilize/p1-checkpoint-recovery` until the owner merges it into `master`, and say why `master` is the wrong base. |
| M3 · ADR 0001 settles an open design question | Medium | Fixed. The sentence now follows S1 and the decision register: surface-constrained regions are a later extension, a separate Movement Mode in designated areas, and their relation to the Navigation Graph is not yet decided. |
| L1 · ADR rationale uncited or strengthened | Low | Fixed. 0002's lattice argument is marked "derived, not in the record". 0004 and 0006 cite what the sources say (Master §5; the decision register's Traversal row) and mark the rest as inferred. 0016 now cites A08 and marks the silent-closure argument as inferred, not observed. 0014 now describes current reader behavior and DATA-MODEL's guidance instead of stating new rules. |
| L2 · horizontal exact contact listed as untested | Low | Fixed. A16 notes the collision-module test. #5 keeps the case as an end-to-end `compile` test and names the existing module test. |
| L3 · #6 asks for an existing invalid-dimensions test | Low | Fixed. Removed from #6's list, with a pointer to `malformed_spatial_payloads_are_rejected_on_open`. |
| L4 · A03 duplicate cause sentence | Low | Fixed. The second sentence is removed, as R1-resolution already claimed. |
| L5 · skill list incomplete; symlink claim wrong | Low | Fixed in the docs. WORKFLOW's slash-only list adds `/ask-matt`, `/teach`, `/to-questionnaire` and `/wait-what`. WORKFLOW and handoff §3 name the five upstream skills that aren't linked into `~/.claude/skills` (`to-spec`, `grill-me`, `grill-with-docs`, `to-questionnaire`, `writing-for-agents`). Adding the links is left to the owner, because it changes the host environment outside the repository. The reviewer's other two unlinked skills (`find-skills`, `gba-coding`) aren't from upstream. |
| L6 · REVIEW INCOMPLETE omitted | Low | Fixed. WORKFLOW lists all four verdicts and says REVIEW INCOMPLETE blocks closing the ticket. |
| L7 · handoff and register disagree with the tracker | Low | Fixed. Handoff §11 now treats #11 as agent work after #10 and #5, and shows that #5 blocks #12. §2 names the open audit rows and links the register. The audit header lists #18 under Process (P1). §4 includes "process improvement". |
| L8 · bare "workshop" | Low | Fixed in the handoff, WORKFLOW, ADRs 0002 and 0015, and the bodies of #1, #7, #16 and #18. File names, paths and commands (`tests/workshop.mjs`, `workshop_abi.rs`, `Passage Workshop.html`) are unchanged. The other issues the reviewer listed (#5, #6, #8, #9) use the word only inside those commands. |
| L9 · Gate step 2 has no ticket | Low | Fixed. #3 states that the broader Gate step 2 fixture is deferred until #2 shows Bend 2 runs repeatably, and says when to file it. |
| L10 · ROADMAP P0 stale; #4 quotes it | Low | Fixed. P0 says the window opened on 2026-12-05 and pointer input is unverified (#4). #4's Source line matches. |
| S1 · #13 labelled `bug` | Suggestion | Kept. Its Kind line says "Unconfirmed defect (hypothesis)", and relabelling would hide it from defect triage. |
| S2 · `walk -- create ./sample-dungeon` writes into the repo root | Suggestion | Adopted. The handoff and README use `target/sample-dungeon`, which `.gitignore` already covers. |

## Verification

Documentation and tracker only; no code changed. The A09 figures come from `cargo build --release --locked --offline --example history_cost`, then `./target/release/examples/history_cost 32` three times and `… 128` three times on the development host:

| Size | fill50 µs | evict50 µs | evict p95 µs | undo50 ns | redo50 ns | fill RSS KiB | evict RSS KiB |
|---|---|---|---|---|---|---|---|
| 32 | 1644 / 1661 / 1655 | 1478 / 1548 / 1536 | 34 / 35 / 46 | 2110 / 2791 / 2216 | 1311 / 1171 / 1222 | 5104 ×3 | 5808 ×3 |
| 128 | 28467 / 31167 / 29215 | 25947 / 23375 / 23860 | 888 / 587 / 660 | 5255 / 18406 / 4036 | 2877 / 2653 / 3099 | 77284 / 77300 / 77284 | 79500 / 79516 / 79500 |

## S7b follow-ups

[S7b](S7b-reinspection.md) passed with follow-ups (Low and Suggestions only). Corrected afterwards:

| Finding | Severity | Resolution |
|---|---|---|
| N1 · `target/sample-dungeon` fails without `./target` | Low | Fixed. README and handoff §13 run `mkdir -p target` first. |
| N2 · A09 states no variance | Low | Fixed. A09 links the raw table above, notes three runs instead of HISTORY-COST's seven, names the CPU, and states the observed variance (timings about ±35 % between batches; RSS within 20 KiB). |
| N3 · A09 implies the harness changed | Low | Fixed with S7b's wording. |
| N4 · bare "workshop" in the #7 title and #15 | Suggestion | Adopted. |
| N5 · ADR 0001 attribution | Suggestion | Adopted: cites S1, the decision register and the glossary. |
| N6 · #3 Source line; #17 on 64²; branch-name links | Suggestion | Adopted. #3 cites Gate steps 3–5 and notes step 2 is deferred. #17 says the documented loop omits 64². Links are pinned to commit `4a9a550`. |
| N7 · WORKFLOW's agent skill list | Suggestion | Adopted: adds `wizard` and `writing-for-agents`. |
