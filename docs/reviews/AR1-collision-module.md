# AR1 · Independent review of the collision-module refactor

- **Commit reviewed:** `a1988d9` ("Deepen the collision module behind compile (review pending)"), diffed against its parent `4578f0c`. Checkout branch `t3/collision-module-review`, at `a1988d9`.
- **Reviewer role:** independent review agent. I did not write this change. I edited no tracked files. Every build, probe and mutation ran in throwaway `git archive` copies of `4578f0c` and `a1988d9` in the session scratchpad, each with its own target directory. This report is the only repo file I created.
- **Inputs read:** `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `AGENTS.md`, `GLOSSARY.md` (collision and traversal terms), `docs/adr/0006-traversal-validity.md`, `docs/ARCHITECTURE.md` (in full, including "Geometry, physical traversal and permission"), the full diff of `a1988d9`, `src/navigation/collision.rs`, and `src/navigation.rs` (`Block`, `Obstruction`, `StairPlan::build`, `Dungeon::compile`, `CompiledMap`, `Preview::try_follow`). I also read `src/metrics.rs` (`Dimensions::validate`) and the lead's probe `compile_diff_probe.rs`.
- **Date:** 2026-12-06.

## Verdict

**PASS WITH FOLLOW-UPS.**

There are no Critical, High or Medium findings, and the change is behavior-preserving on every input I generated. There are three **Low** findings and two **Suggestions**. None blocks integration.

| Criterion | Result |
|---|---|
| 1 · Strictly behavior-preserving | **Met.** Three independent differential probes (7,300 maps) produced byte-identical output at `4578f0c` and `a1988d9`. One reconciled each route against every link with permission denied and allowed. Another covered refused stair budgets. By inspection, the insertion order and the per-segment logic are unchanged (§2). |
| 2 · Reporting rule unchanged and pinned at the interface | **Met.** Reversing the scan fails `within_a_segment_insertion_order_decides_the_reported_obstruction`. Solid-major scanning fails `the_first_obstructed_segment_decides`. |
| 3 · Seam hides the scan strategy, and is well placed for #8 and #9 | **Met, with one contract caveat (L2).** `compile` no longer touches solids or the scan. Insertion order remains observable, however, and will still break ties after #8. In 41% of my generated maps the result depends on that tie-break. |
| 4 · Meaningful tests, correct geometry, through the interface | **Mostly met.** The geometry in all seven tests is correct for the default 500 × 1800 mm body. Six of the seven test through the interface. The interface tests do not pin moving-axis contact; a mutant survives them (L1). One test targets the private helper, and no production code reads the value it checks (L3). |
| 5 · Docs accurate, no overclaim | **Met**, with minor precision notes folded into L2 and L3. |
| 6 · No warnings; fmt and strict clippy clean (native and wasm32) | **Met.** |

## 1. Required checks (executed in the review worktree at `a1988d9`)

Toolchain: `CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup`, cargo 1.100.1, `--offline`.

| Command | Observed |
|---|---|
| `cargo fmt --all -- --check` | Clean (exit 0) |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | `Finished`, no warnings |
| same with `--target wasm32-unknown-unknown` | `Finished`, no warnings |
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | 55 passed: lib 9, kernel 11, layout 4, movement_routes 1, project 10, storage 4, structural_history 4, traversal 12 |
| same with `--release` | 55 passed (same breakdown) |
| `python3 editor/build.py` | Built `target/Passage Workshop.html` |
| `node tests/workshop.mjs` / `node tests/workshop-ui.mjs` | 13/13 pass, 10/10 pass |
| `cargo run --offline --example walk` | Prints usage (no-arg form) |
| `... --example walk -- archive` | `Start at 1`, `Exits from 1: [2]` |
| `... --example walk -- archive 5` | `Start at 1`, `No connection from 1 to 5` |

`git status` was clean after the checks; the only file added is this report.

## 2. Behavior preservation

### By inspection

- `contact` (`collision.rs:56-84`) is the former `Block::obstructs` with the same arithmetic, comparisons and early exits. It returns `Some(enter)` where `obstructs` returned `true`. The callers discard the fraction (`collision.rs:49`, `.map(|_| source)`), so the result is the same predicate.
- `segment` (`collision.rs:46-50`) is the former `Collision::obstruction`: a `find_map` over solids in insertion order.
- Walk and door links: `sweep(&[from, to])` produces one window, which is identical to `obstruction(from, to)`. Stairs: `sweep(&flight.route)` is the former `route.windows(2).find_map(...)`. Occupancy: `at(p)` is `segment(p, p)`, which is identical to `obstruction(p, p)`.
- Insertion order is unchanged. Boundaries still go in `self.boundaries()` order, with each one's blocks in `boundary_blocks` order (`navigation.rs:315-320`). Generated walls follow (`:336`), then surfaces (`:364`), then each flight's treads in tread order (`:407-409`). The `extend` calls became `for` loops over the same iterators.
- Every insert happens before the first query (the occupancy pass at `navigation.rs:415-421`). The refactor kept this ordering.

### Differential probes (executed)

All binaries were built `--release` from `git archive` copies. The outputs are Debug dumps of `CompiledMap`. They include floors, dimensions, boundaries, generated walls, links, traversal, stair flights (bit-exact f64 Debug), occupancy and start, plus the results below.

| Probe | Coverage | `4578f0c` vs `a1988d9` |
|---|---|---|
| Lead's `compile_diff_probe.rs`, 3000 seeds | walk 9784, stair 230, blocked 3683 (reproduced the lead's counts exactly) | **identical** (sha256 `9edb0528…`) |
| Reviewer `ar1probe`, 4000 seeds, 4 modes: baseline, **stacked levels** (1–4 floors per column, so overhead slabs), **long stairs** (3–42 cells, rises up to 120 levels, step 5–60 mm), **random valid `Dimensions`** (1752 maps with non-default dimensions accepted). Up to 25 custom surfaces at levels −4…35. Also runs **`try_follow` for every link** from every node reachable from the start (by path replay) under a deterministic deny/allow permit, plus a `MissingLink` probe. | Walk 13456, Stair 362, AbstractStair 2589, Portal 3131. Blocked by AuthoredBoundary 1817, GeneratedWall 8262, Surface 9080, StairTread 622 and InvalidStairRun 7792. 49.9 MB of output. | **identical** (sha256 `24a08663…`) |
| Reviewer `budget`, 300 seeds: 4–11 flights of up to ~1000 risers (step 5–24 mm, tread 1 mm), crossing surfaces and walls | Stair 479, StairBudgetExceeded 23, InvalidStairRun 53, StairTread 103, Surface 391 | **identical** (sha256 `606b587b…`) |

### Probe sensitivity (mutants of `a1988d9`, executed)

| Mutant | Seeds changed: lead / ar1 / budget | Repo tests that fail |
|---|---|---|
| `mut_rev`: scan solids in reverse | 298/3000 · 1801/4000 · differs | `within_a_segment_insertion_order…` (unit); `generated_exterior_walls_block_a_stair_until_both_edges_are_opened` (traversal) |
| `mut_earliest`: earliest entry fraction within a segment (a stand-in for #8) | 52/3000 · 1064/4000 · differs | `within_a_segment_insertion_order…` (as designed) |
| `mut_solidmajor`: return the first inserted solid that obstructs *any* segment | 122/3000 · 680/4000 · differs | `the_first_obstructed_segment_decides` |
| `mut_touch`: `enter >= exit` → `enter > exit` (touching contact on a moving axis obstructs) | — · differs | **No collision unit test.** Five traversal tests fail (see L1). |
| `mut_still`: `<=`/`>=` → `<`/`>` on a stationary axis | — · differs | `standing_volume…` and `horizontal_contact…` (unit), plus 13 integration tests |

**Probe adequacy.** The lead's probe is valid but weak on the cases this refactor most needs to keep: same-segment multi-solid ties (only 52 seeds react to the #8 stand-in) and stacked geometry. It never varies `Dimensions`, never hits `StairBudgetExceeded`, and never calls `try_follow`. The reviewer probes close those gaps. They are 20× more sensitive to the #8 stand-in, and they cover dimensions, budget refusal and follow outcomes. Equivalence holds under all of them.

### Performance (executed, inconclusive within noise)

On a filled grid with exterior walls, the best of 5 compiles ranged as follows over 5 alternating rounds:

| Grid | `4578f0c` | `a1988d9` |
|---|---|---|
| 32² | 11.4–26.5 ms | 12.9–39.9 ms |
| 64² | 173–320 ms | 200–236 ms |

The ranges overlap, and the machine was noisy. The ordering also flipped between rounds. There is no evidence of a regression. The parent figures match A13's recorded 12 ms and 179 ms.

## 3. Findings

### L1 · Low · Contact on the swept axis is not pinned at the module interface

- **Location:** `src/navigation/collision.rs:78` (`if enter >= exit`); tests at `:109-177`.
- **Evidence:** The mutant `enter >= exit` → `enter > exit` treats a body that only touches a face along its direction of motion as obstructed. It passes all 9 lib tests, including the 7 new collision tests. Five tests in `tests/traversal.rs` fail: `generated_exterior_walls_block_a_stair…`, `physical_stair_rejects_invalid_run…`, `stair_requires_explicit_flight…`, `stair_flights_are_capped…` and `derived_stair_risers_are_budgeted…`. The stationary-axis grazing rule *is* pinned (the `mut_still` row above).
- **Why it matters:** Stair routes are built around this exact rule. A step stops exactly where the next tread's face would enter the body (`navigation.rs:265-270`). When #9 replaces the scan with an index, the collision module's own tests are the natural equivalence harness. They should catch a different boundary convention there, not only through end-to-end stair tests. A16 already lists "horizontal exact contact" as reviewer-verified without a repo test.
- **Remedy:** Add an interface test for moving-axis contact at both segment ends and in the vertical direction. The test below passes at `a1988d9` and fails under `mut_touch`. I executed it in a scratch copy:

  ```rust
  #[test]
  fn motion_that_ends_or_starts_on_a_face_grazes() {
      // Expanded post spans x 1000..1600; the foot moves along x.
      let post = (wall(1), slab([1250.0, 0.0, -100.0], [1350.0, 3000.0, 100.0]));
      assert_eq!(world(&[post]).sweep(&[[0.0; 3], [1000.0, 0.0, 0.0]]), None);
      assert_eq!(world(&[post]).sweep(&[[1600.0, 0.0, 0.0], [3000.0, 0.0, 0.0]]), None);
      assert_eq!(world(&[post]).sweep(&[[0.0; 3], [1001.0, 0.0, 0.0]]), Some(wall(1)));
      // A rising step that stops exactly where a roof would enter the body.
      let roof = (wall(2), slab([-1000.0, 2000.0, -1000.0], [1000.0, 2000.0, 1000.0]));
      assert_eq!(world(&[roof]).sweep(&[[0.0; 3], [0.0, 200.0, 0.0]]), None);
      assert_eq!(world(&[roof]).sweep(&[[0.0; 3], [0.0, 201.0, 0.0]]), Some(wall(2)));
  }
  ```

### L2 · Low · Insertion order stays observable after #8; the contract should say so

- **Location:** Module doc at `src/navigation/collision.rs:8-11`; `docs/ARCHITECTURE.md:40` ("the choice of reported obstruction (A15 L1) change[s] only behind that interface"); insertion sequence in `navigation.rs:315-409`.
- **Evidence:** The doc presents "earliest inserted solid" only as the current A15 L1 behavior, which #8 will replace. Even an earliest-contact implementation must break ties at equal entry fractions, though. These ties are the norm in two places: every `at()` query (all contacts have fraction 0) and every segment that starts inside an expanded box. To test this, I compared the #8 stand-in with its first-inserted tie-break against the same stand-in with a last-inserted tie-break (`t < b` vs `t <= b`). The verdicts differed in **1634 of 4000** ar1 seeds and **159 of 300** budget seeds.
- **Why it matters:** For criterion 3, `compile` still depends on order, in a narrower sense. Its insertion sequence (authored boundaries, then generated walls, then surfaces, then treads) decides which `Obstruction` a player sees in a large share of maps. That sequence remains so after #8. An index for #9 has to carry an insertion sequence number per solid, and the A13 randomized equivalence test has to compare the reported `Obstruction`, not just blocked versus clear. If neither the module doc nor A13 states this, a reasonable index implementation (for example, iterating buckets in cell order) silently changes diagnostics.
- **Remedy:** In the module doc, state that insertion order is the tie-break among equally early contacts and is part of the interface contract. Add a clause to A13's completion criterion requiring the index equivalence test to compare the reported `Obstruction`. Optionally pin the tie-break with an `at()` test where two solids overlap the standing volume.

### L3 · Low · One "interface" test exercises a private value that production code never reads

- **Location:** `src/navigation/collision.rs:56` (`contact -> Option<f64>`), `:49` (`.map(|_| source)`) and `:169-177` (`contact_reports_when_along_the_segment_it_begins`). `docs/ARCHITECTURE.md:40` says "Its tests sit at that interface."
- **Evidence:** The entry fraction is computed and discarded on every production path. The test calls the private `contact` directly. Its arithmetic is correct: the expanded box starts at 650 mm, so the fraction is 650/4000. A stationary point outside the box returns `None`. But the test pins a value with no observable effect today, and it sits below the interface it claims to test.
- **Why it matters:** This is minor speculative generality. It is harmless and declared as preparation for #8. Still, criterion 4 and the ARCHITECTURE sentence say "through the interface". Once #8 lands, the fraction becomes observable only through `sweep`, and this test pins an implementation detail an index might restructure.
- **Remedy:** Either keep the helper and reword the ARCHITECTURE sentence to "Its tests sit at that interface, plus one on the contact primitive", or defer the `Option<f64>` return and its test to #8, where `sweep`-level tests will cover it.

### S1 · Suggestion · Make the insert-then-query phase explicit

- **Location:** `Collision` (`collision.rs:15-51`); `compile` (`navigation.rs:314-420`).
- **Observation:** Today `compile` performs every insert before the first query, but nothing enforces it. A cell-bucket index tolerates interleaving. A bulk-built structure (a sorted sweep list, a BVH, or a precomputed per-flight AABB filter) does not.
- **Suggestion:** When #9 is implemented, consider a two-phase type, for example a `Collision::build(solids)` constructor or `insert` followed by `freeze() -> CollisionIndex` that queries use. Alternatively, document that `insert` after a query must remain correct. No change is needed now.

### S2 · Suggestion · Promote the differential harness into a repo test for A13

- **Observation:** A13's completion criterion already calls for a randomized equivalence test against the brute-force sweep. The seam makes that easy: a `#[cfg(test)]` module inside `collision.rs` can keep the linear scan as an oracle. The scratch probes here show which generators matter: stacked levels, many surfaces, long flights with small steps, varied `Dimensions` and refused budgets. The lead's generator mostly misses multi-solid ties.
- **Suggestion:** Keep a seeded generator like `ar1probe`'s modes 1–3 and the `budget` probe as the A13 equivalence test. Compare the full `Option<Obstruction>`, including the tie-break from L2.

## 4. Other observations (not findings)

- **Geometry reasoning in the tests is correct at the default body (500 × 1800 mm).**
  - The roof at y = 1800 grazes (`0 <= 1800 − 1800`), and at 1799 it obstructs.
  - A zero-thickness slab at foot level never obstructs (`0 >= max_y = 0`).
  - A post face 250 mm from the route grazes (half-width 250), and at 249 mm it obstructs.
  - In `the_first_obstructed_segment_decides`, the near post's expanded x-range 650–1350 is inside the first segment (0–2000). The far post's range, 2650–3350, is only inside the second. The test therefore separates segment order from insertion order.
- **Design note:** `sweep(&[p])` returns `None` while `at(p)` can be `Some`. This is documented and tested, and no production path passes a route with fewer than two points: walk routes have 2, and stair routes always include `low` and `high`.
- **Scope note:** `Collision::new(dimensions)` binds one Collision Profile per compiled revision. This matches today's single body. Per-entity profiles (GLOSSARY "Collision Profile") will need a per-query profile, or an index expanded by the largest profile. That is outside this change.
- **Unit note:** `Block` is used in millimeters inside `Collision` and in meters in the public output. This predates the change and is unaffected by it.
- **Docs:** The edits to ARCHITECTURE and to A13 and A15 are accurate. A13's "so an index replaces only its implementation" holds, subject to L2's tie-break requirement. A15's "pinned by a collision-module test that #8 will change" is accurate: `mut_earliest` fails exactly that test. The commit message's "byte-identical over 3000 seeded random maps" was reproduced exactly.

## 5. Checks not performed and remaining uncertainty

- **Visual inspection:** not applicable. The change does not touch rendering or the workshop UI, and the workshop suites pass.
- **No formal-verification claims** are made or affected.
- **Performance:** measured on a noisy host with overlapping ranges. A quiet-machine benchmark could detect a regression of a few percent, which I could not rule out. Code inspection gives no reason to expect one.
- **Equivalence is empirical, not a proof:** it rests on 7,300 generated maps plus the line-by-line comparison in §2. Inputs with NaN coordinates cannot be authored: dimensions and cells are bounded integers. Both versions share identical NaN handling by construction anyway.
- **Scratch evidence:** Probe sources and outputs are in the session scratchpad (`probe.rs`, `budget.rs`, `bench.rs`, `*.ar1.txt`, `*.lead.txt`, `*.budget.txt`) under `/tmp/claude-1000/-home-trainerx493--t3-worktrees-BDRPG-t3-e30c12c7-dfa03ee6d781a793/5db3e44c-1ecb-4a6d-8baa-c97ab502b1ea/scratchpad/`. They are not durable. The recoverable checkpoint is this report plus commit `a1988d9`.
