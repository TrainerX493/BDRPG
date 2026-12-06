# AR1b · Independent reinspection of the AR1 collision corrections

- **Change reinspected:** `a5fe3ae` ("Resolve AR1 follow-ups for the collision module (reinspection pending)"), reviewed as `git diff a1988d9 a5fe3ae`. That range also contains `fb21021` (workflow and handoff docs). I checked those only for claims about AR1. Behavior preservation was checked across the whole refactor, `4578f0c` → `a5fe3ae`.
- **Worktree:** branch `t3/ar1b-collision-reinspection` at `b5dc50e`. `git diff a5fe3ae b5dc50e` touches only `docs/development/MANAGER-HANDOFF.md` and two review briefs, so the code under test is identical to `a5fe3ae`.
- **Reviewer role:** independent reinspector. I did not write the change, AR1 or the resolution. I modified no tracked files. Builds, probes and mutants ran in `git archive` copies in my session scratchpad, each with its own target directory. This report is the only file I added to the worktree.
- **Inputs read:** the brief (`docs/reviews/briefs/AR1b-reinspection.md`), `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `AGENTS.md`, `docs/reviews/AR1-collision-module.md`, `docs/reviews/AR1-resolution.md`, the full diff, `src/navigation/collision.rs` at `a5fe3ae`, `Dungeon::compile` (`src/navigation.rs:309-460`), `Block::obstructs` and `Collision` at `4578f0c`, the ARCHITECTURE collision paragraph, the A13 and A15 rows of `docs/AUDIT-FOLLOW-UP.md`, the AR1 lines of `MANAGER-HANDOFF.md` and `WORKFLOW.md`, and the comments on GitHub issues #8 and #9 (read-only).
- **Date:** 2026-12-06.

## Verdict

**PASS WITH FOLLOW-UPS.**

All five AR1 findings are resolved as the resolution claims. The refactor is still byte-identical to `4578f0c` on four differential probes covering 9,300 maps, including a new 2,000-seed probe that I wrote for ties. Both new tests use correct geometry for the default body, and each one fails under the mutation it targets. One of them is the only repo test that catches a reversed tie-break in `at`. I found no Critical, High or Medium issues. I report one **Low** finding about evidence durability and two **Suggestions** about wording.

## 1. Required checks (executed in the worktree)

Toolchain: `CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup`, cargo 1.100.1, `--offline`.

| Command | Observed |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | `Finished`, exit 0, no warnings |
| same with `--target wasm32-unknown-unknown` | `Finished`, exit 0, no warnings |
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | **56 passed**: lib 10, kernel 11, layout 4, movement_routes 1, project 10, storage 4, structural_history 4, traversal 12 |
| same with `--release` | 56 passed, same breakdown |
| `python3 editor/build.py` | Built `target/Passage Workshop.html` |
| `node tests/workshop.mjs` | 13 tests, 13 pass, 0 fail |
| `node tests/workshop-ui.mjs` | 10 tests, 10 pass, 0 fail |

The lib count of 10 includes 8 collision tests, as the resolution and handoff state.

## 2. Behavior preservation, `4578f0c` → `a5fe3ae`

### By inspection

- `obstructs` (`collision.rs:65-93`) matches `Block::obstructs` at `4578f0c` (`navigation.rs:47-71` there) token for token, apart from taking `block` as an argument. The L3 correction removes the `Option<f64>` return, so the module's scan is again the original `find_map(... .then_some(source))`.
- Insertion sequence (`navigation.rs:315-409`): authored boundaries, in `self.boundaries()` order with blocks in `boundary_blocks` order; generated walls, in floor × `Side::ALL` order; surfaces, floors and then custom surfaces; stair treads, in transition-ID and tread order. The first query is the occupancy pass at `:416-421`, and every `insert` comes before it. The module doc's claims about category order and insert-before-query are accurate.

### Differential probes (executed)

Each version was built `--release` from its own `git archive` copy with its own target directory. Output is the `Debug` of `CompiledMap` plus the preview and follow results listed.

| Probe | Coverage | `4578f0c` vs `a5fe3ae` |
|---|---|---|
| Lead `compile_diff_probe.rs`, 3000 seeds | walk 9784, stair 230, blocked 3683 | **identical**, sha256 `9edb052847e2…`, the same hash AR1 recorded |
| AR1 reviewer `probe.rs`, 4000 seeds: stacked levels, long stairs, random `Dimensions` (1752 accepted), up to 25 surfaces, `try_follow` over BFS paths with permit denied and allowed, `MissingLink` | Walk 13456, Stair 362, AbstractStair 2589, Portal 3131; Blocked by AuthoredBoundary 1817, GeneratedWall 8262, Surface 9080, StairTread 622, InvalidStairRun 7792 | **identical**, sha256 `24a08663aba5…` (49.9 MB), the same hash AR1 recorded |
| AR1 reviewer `budget.rs`, 300 seeds: 4–11 flights of up to about 1000 risers | Stair 479, **StairBudgetExceeded 23**, InvalidStairRun 53, StairTread 103, Surface 391 | **identical**, sha256 `606b587bab60…`, the same hash AR1 recorded |
| **New** `tie_probe.rs` (mine), 2000 seeds: closely stacked levels (−2…7, up to 4 per column), random `Dimensions` (995 accepted), random `SetSubdivisions` (348 accepted), up to 40 overlapping custom surfaces on 3 shared levels, up to 20 boundaries, up to 14 transitions, and long low-step flights. For **every start node** (up to 16 per map), it calls `try_follow` on **every link** with permit `false` and then `true`, plus `MissingLink` | Compiled: Walk 4722, Stair 247, AbstractStair 1927, Portal 809; Blocked by AuthoredBoundary 4058, GeneratedWall 10234, Surface 11174, StairTread 529, InvalidStairRun 3636. Follow: Ok 2853, Denied 2853, Blocked 10500, AbstractStair 1028, WrongOrigin 470758. Preview Blocked 16223 | **identical**, sha256 `d95ac7e6c263…` (100.3 MB) |

My probe did not reach `StairBudgetExceeded`. The budget probe covers that case.

### Probe sensitivity (executed)

Mutants of `a5fe3ae`, counted in seeds whose output differs from unmutated `a5fe3ae`:

| Mutant | lead / AR1 / tie |
|---|---|
| `mut_rev`: scan solids in reverse | 298/3000 · 1801/4000 · 1911/2000. This reproduces AR1's 298 and 1801. |
| `mut_at_rev`: reverse the scan only in `at` | 61/3000 · 1395/4000 · 1847/2000 |

The probes detect both the L2 tie-break and the occupancy tie-break, so the equivalence result above is meaningful.

## 3. Resolution of the AR1 findings

| AR1 finding | Claimed resolution | Reinspection verdict |
|---|---|---|
| **L1** · moving-axis contact not pinned at the interface | Added the reviewer's test `motion_that_ends_or_starts_on_a_face_grazes` | **Resolved.** The test is the AR1 reviewer's code after `rustfmt`. Geometry, mutants and results are in §4. |
| **L2** · insertion order stays observable after #8 | Module doc, ARCHITECTURE and A13 updated; new `at` tie test; comments on #8 and #9 | **Resolved.** The module doc (`collision.rs:14-20`) makes insertion order part of the interface and requires replacements to preserve the reported obstruction. ARCHITECTURE says the same. The A13 completion criterion now requires the equivalence test to compare the reported obstruction. The #8 comment states the tie-break contract and says to update the pinning test deliberately. The #9 comment states insert-before-query and requires comparing `Obstruction`. The `at` tie test is the only repo test that catches `mut_at_rev` (§4). |
| **L3** · test of a private, unused fraction | Fraction moved to #8; helper is a boolean again; test removed | **Resolved.** `obstructs` returns `bool` (`collision.rs:65`). No collision test calls it directly: all 8 go through `Collision::new`, `insert`, `at` and `sweep`. The #8 comment says the fraction belongs to that ticket. The ARCHITECTURE claim "its tests exercise only that interface" is accurate. |
| **S1** · insert-before-query not explicit | Documented as a guarantee; type-level enforcement left to #9 | **Accepted.** The doc (`collision.rs:3-7`) is accurate for `compile` and for the test helper `world`. Nothing enforces the guarantee yet, which is the stated and reasonable deferral. |
| **S2** · keep the differential harness | Deferred to #9 with a pointer to the generators | **Accepted as a deferral, with a durability gap.** The #9 comment points to the *description* in the AR1 report. The generator sources are not in the repository. See N1. |

## 4. The new tests

All mutants were built with their own target directory. A first run that shared one target directory reused stale binaries and gave identical failure sets for unrelated mutants. I discarded it and do not rely on it.

### `motion_that_ends_or_starts_on_a_face_grazes`

**Geometry at 500 × 1800 mm.** The post has x 1250–1350. Expanded by half the width (250 mm), it spans x 1000–1600, z −350…350 and y −1800…3000. The foot stays at y = 0 and z = 0, strictly inside the stationary-axis ranges.

- Moving 0→1000: a = 1, b = 1.6, so enter = exit = 1. The body grazes.
- Moving 1600→3000: a = −0.43, b = 0, so enter = exit = 0. The body grazes.
- Moving 0→1001: enter = 0.999 < exit = 1. The post obstructs.

The roof slab is at y = 2000 and spans x and z ±1000. Expanded, it spans y 200–2000.

- Rising 0→200: enter = exit = 1, so the head stops exactly at 2000. The body grazes.
- Rising 0→201: the roof obstructs.

The comments in the test are correct. These are exact in IEEE arithmetic: 1000/1000 and 200/200 are exactly 1.

| Mutant | Collision unit tests failing | Other tests failing |
|---|---|---|
| `mut_touch`: `enter >= exit` → `enter > exit` | **this test** | the same 5 traversal stair tests AR1 listed |
| `mut_touch_x`: strict only on horizontal axes | **this test** | the same 5 traversal tests |
| `mut_touch_y`: strict only on the vertical axis | **this test** | the same 5 traversal tests |

Each half of the test is effective on its own axis. The module now pins the contact rule at its own interface, as L1 asked.

### `insertion_order_breaks_ties_in_the_standing_volume`

**Geometry.** Solid A spans y 0–1000 and expands to y −1800…1000. Solid B spans y 500–1500 and expands to y −1300…1500. Both span x and z ±100, which expands to ±350. The foot at the origin is strictly inside both expanded boxes, so both obstruct `at([0;3])`. Every contact in `at` begins at fraction 0, so this is a genuine tie. `[a, b]` → `wall(1)` and `[b, a]` → `wall(2)` pin first-inserted wins.

| Mutant | Unit tests failing | Integration tests failing |
|---|---|---|
| `mut_at_rev`: reverse the scan only in `at` | **this test only** | **none** |
| `mut_rev`: reverse every scan | this test and `within_a_segment_insertion_order…` | `generated_exterior_walls_block_a_stair_until_both_edges_are_opened` |

The test is the **sole** repo guard for the occupancy tie-break. Without it, `mut_at_rev` passes all 56 tests while changing output in 1395 of 4000 AR1-probe seeds (§2). The test also rejects plausible index bugs: ordering by `Obstruction` or by block position would return `wall(1)` for `[b, a]`.

## 5. Documentation claims

- **Module doc** (`collision.rs:1-20`): accurate. The category order and insert-before-query match `compile`. "Any replacement must preserve the reported obstruction" agrees with A13. The statement that ties "are the norm for `at` and for segments that start inside a solid" is correct: every contact in `at` has fraction 0. The `obstructs` doc line "Touching a face, at rest or while moving, does not obstruct" matches the `<=`/`>=` stationary-axis tests and the `enter >= exit` test.
- **ARCHITECTURE** (collision paragraph, line 40): accurate. One wording ambiguity is noted in S-a.
- **AUDIT-FOLLOW-UP A13:** accurate, and it adds the AR1 L2 requirement. The A15 L1 row ("pinned by a collision-module test that #8 will change") is still true. One grammar ambiguity is noted in S-a.
- **AR1-resolution.md:** the claims match what I executed: probe hashes, 56 tests (10 lib, 8 collision), and the doc and issue changes. One inaccuracy: L1 calls `enter >= exit` "the strict inequality". It is non-strict, and the mutant is what makes it strict (S-b).
- **MANAGER-HANDOFF** (AR1 lines 92-93, 108, 122-123): consistent with the evidence. The handoff marks AR1b as pending.

## 6. New findings

### N1 · Low · The equivalence evidence and the generators #9 depends on are not durable

- **Location:** `docs/reviews/AR1-resolution.md` (S2 row); the #9 comment ("Reuse the AR1 reviewer's generators … described in docs/reviews/AR1-collision-module.md"); AR1 §5 ("They are not durable"); `docs/development/WORKFLOW.md:30` ("Label evidence files by date in `docs/reviews/evidence/`").
- **Evidence:** `git grep` finds the probe names only in review prose. `docs/reviews/evidence/` holds one PNG. The probe sources exist only in two session scratchpads under `/tmp/claude-1000/…`. The AR1b brief's relaunch note already expects them to be cleared. I could reproduce the AR1 hashes only because the lead's scratch copy still existed.
- **Why it matters:** the claim "byte-identical across 7,300 maps" and the planned #9 equivalence test both rest on generators that a reboot can delete. The prose description is enough to write new probes, but not to reproduce the recorded hashes. The project workflow asks for evidence files in `docs/reviews/evidence/` and a recoverable checkpoint.
- **Remedy:** commit the four probe sources (lead, AR1 `probe.rs`, `budget.rs`, and this review's `tie_probe.rs`) under, for example, `docs/reviews/evidence/2026-12-06-AR1-probes/`. Include a short README with the seed counts and the expected sha256 for `4578f0c`, and link it from AR1-resolution and the #9 comment. If tracked `.rs` files outside `src` or `examples` are unwanted, an issue attachment or a `spikes/` directory also works. Durability is the requirement.
- **Regression test:** not applicable. S2's eventual in-repo equivalence test under #9 subsumes this.

### S-a · Suggestion · Two ambiguous phrasings

- ARCHITECTURE line 40: "remains the tie-break among equally early contacts after A15 L1". This can read as "after the issue" rather than "after the fix". Suggested wording: "…after earliest-contact reporting (A15 L1, #8) lands".
- A13 completion criterion: "a randomized equivalence test against the brute-force sweep including flights that compares the reported obstruction". The relative clause attaches to "flights". Suggested wording: "…against the brute-force sweep, including flights, that compares the reported obstruction…".

### S-b · Suggestion · Resolution wording for L1

`AR1-resolution.md`, L1 row: "It fails when the strict inequality `enter >= exit` is mutated to `enter > exit`." `>=` is the non-strict comparison. Suggested wording: "…when the non-strict comparison `enter >= exit` is made strict (`enter > exit`)."

## 7. Other observations (not findings)

- The module doc names the insertion order only by category. Ties *within* a category also decide outcomes: two overlapping custom surfaces, or two blocks of one door. "Insertion order is part of this interface" covers the full call sequence. An index that stores a per-insert sequence number, as the #9 comment implies, preserves it automatically. No change is needed, but the #9 implementer should take the order of `insert` calls as the contract, not only the four categories.
- S1 remains convention. A future `insert` after a query would be silently wrong under a build-once index. The #9 deferral is reasonable because no such caller exists.
- Performance: the corrected `segment` and `obstructs` are the original code, so I did not benchmark again.

## 8. Unavailable evidence and remaining uncertainty

- **Visual inspection:** not applicable. The change does not touch rendering or the workshop, and both workshop suites pass.
- **Formal verification:** no proof claims are made or affected.
- **Equivalence is empirical:** it rests on 9,300 generated maps and the token-level comparison in §2. NaN coordinates cannot be authored.
- **Probe provenance:** I reused the lead's and AR1's probe sources from `/tmp/claude-1000/-home-trainerx493-Projects-BDRPG/a89528c8-83c2-4367-aba4-32ae8c8f3dcb/scratchpad/`. They match AR1's descriptions, and their `a5fe3ae` output hashes equal the hashes AR1 recorded for `a1988d9`. My probe, the mutants and the outputs are in my session scratchpad, which is also not durable (see N1): `/tmp/claude-1000/-home-trainerx493--t3-worktrees-BDRPG-t3-1cf55bc5-d9b3f24dd3d2021a/ae2c0276-458f-409b-8282-4c129d02c8d0/scratchpad/` (`tie_probe.rs`, `probes/`, `out.*.txt`, `mut_*`).
- **Recoverable checkpoint:** this report (uncommitted in the worktree) plus commits `a5fe3ae` and `b5dc50e`.
