# R1d · Independent reinspection of the R1c follow-up corrections

- **Commit reinspected:** `1eedce1` ("Resolve R1c follow-ups: distinct stair-budget diagnostic and prefix rule"), diffed against `9794096`. Checkout branch `t3/r1d-r1c-followup-review`, at the same commit as `stabilize/p1-checkpoint-recovery`.
- **Reviewer role:** independent review agent. I did not implement this change or any earlier R1 correction. I edited no implementation files. All builds, probes and mutations ran in throwaway `git archive` copies of `1eedce1` and `9794096` in the session scratchpad, each with its own target directory. This report is the only repo file I created.
- **Inputs read:** `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `AGENTS.md`, `docs/reviews/R1c-reinspection.md`, `docs/reviews/R1-resolution.md` (section "R1c reinspection and follow-up"), the R1 L5 list in `docs/reviews/R1-stage1-kernel.md`, the full diff of `1eedce1`, `src/navigation.rs` (`Obstruction`, `stair_flight`, `stair_plan`, `StairPlan::build`, `Dungeon::compile`), `src/records.rs` and `src/project.rs` load guards, `examples/walk.rs`, and the changed passages of `docs/{ARCHITECTURE,DATA-MODEL,AUDIT-FOLLOW-UP,TEST-PLAN,ROADMAP}.md`.
- **Date:** 2026-12-05.

## Verdict

**PASS WITH FOLLOW-UPS.**

There are no Critical, High or Medium findings, and no regression. The required checks pass with 47 tests in debug and in release.

- **F1 (Medium) is resolved.** Budget exhaustion now reports `Obstruction::StairBudgetExceeded`, distinct from `InvalidStairRun`. The documented capacities (341 one-storey flights at default dimensions, 227 at 170 mm risers) match measurement exactly.
- **F2 is resolved.** The prefix rule is implemented, and the new test pins it, including the exact-fit edge (a later 24-riser run that would exactly fit is refused).
- **F3 is resolved.** 100,000 coincident over-budget runs compile in 0.113 s, against 1.341 s at `9794096`.
- **F4–F6 are resolved.** Each load-guard mutation fails the strengthened test, including one that keeps rejection but changes its reason.
- **The `stair_flight` refactor is behavior-preserving.** 30,000 randomized cases produced byte-identical verdicts and bit-identical routes and treads for 18,784 derived flights at both commits.

This reinspection raises two **Low** findings and one **Suggestion**. All are about documentation precision and test pinning, not behavior:

- **G1:** the docs say every later enabled run reports `StairBudgetExceeded`. In fact a later geometrically invalid run still reports `InvalidStairRun`.
- **G2:** the documented budget value (4096) and capacity are not pinned by any test. Changing the constant to 4095 passes the whole suite.
- **G3:** a few wording gaps remain in A13 and DATA-MODEL.

## Status of R1c findings

| R1c finding | Claimed | Reinspection result |
|---|---|---|
| F1 · Medium · silent, indistinguishable budget rejection | Fixed | **Resolved.** There is a distinct variant (`navigation.rs:127-130`), refused runs carry their cause through `refused_runs` (`:419`, `:446-448`, `:490-491`), and the capacity is documented in ARCHITECTURE:42 and A13. The realistic probe below reproduces R1c's numbers with the new cause. The scaling remedy (index, or AABB pre-filter, and a budget only for overlapping flights) is recorded as A13's completion criterion, which is an acceptable deferral. |
| F2 · Low · first-fit misdescribed | Prefix rule | **Resolved in code and test.** Wording residue: see G1 and G3. |
| F3 · Suggestion · over-budget flights fully derived | Fixed | **Resolved.** `stair_plan` validates and sizes without allocation. `StairPlan::build` checks `count > budget` before any `Vec` is created (`navigation.rs:277-279`). Timing is below. |
| F4 · Low · A13 understated the sweep term | Reworded | **Resolved.** A13 now says that each route is swept against every solid, and gives the ~8k-segment bound, the R1c measurements, the capacity, and the non-persistence and compatibility note. |
| F5 · Low · tracking wording | Fixed | **Resolved.** A03 cites the budget and "reinspection of its correction pending". A16 enumerates every R1 L5 malformed-`spatial` case except invalid dimensions, which is already tested, and adds positional v2 with four-element records. S3 is in A15. TEST-PLAN cites R1c and states that R1d is pending. |
| F6 · Suggestion · `is_err()` only | Fixed | **Resolved.** The test asserts `InvalidDimensions` or "unsupported cardinal version 2". Mutation M9 below proves that the reason is checked. |

## Evidence

### 1. Refactor equivalence (`stair_flight` → `stair_plan` + `StairPlan::build`)

The probe `equiv.rs` used a fixed xorshift seed and ran 30,000 cases. Each case is a fresh map: `SetDimensions`, two floors, transition 1 A→B and transition 2 B→A, both `Stair` with runs enabled. It printed both traversal verdicts and, for each derived flight, the route length, the tread count and an FNV hash over the `to_bits()` of every route point and tread corner. Coverage was as follows:

- **Dimension sets:** seven of them:
  - default;
  - 3000/170/250;
  - 1/1/1;
  - cell 3000 with a 800 mm body, a 200 mm step and a 333 mm elevation;
  - 7 mm steps;
  - 1024/1/1;
  - 100 m cells.
- **Coordinates:**
  - cells in −30..30;
  - 10% of cases in ±2·10⁹;
  - levels in −40..40, and the full `i16` range for the extreme cases.
- **Run shapes:** both axes and both signs, distances of 1–40 cells, and noncardinal and same-level cases.

| Output | `9794096` | `1eedce1` |
|---|---|---|
| Derived flights | 18,784 | 18,784 |
| Output MD5 | `13eb154c…30ec` | `13eb154c…30ec` (`diff` empty) |

The derived flights cover:

- direction: x+ 2,336, x− 2,421, z+ 2,365, z− 2,270;
- ascending 4,704 and descending 4,688 (per case, with both directions of each pair);
- 7,179 cases with negative coordinates, 1,156 extreme-coordinate cases and 8,951 multi-cell runs;
- up to 1,024 risers per flight.

The verdict mix is:

- 9,392 cases with both flights `Stair`;
- 15,333 cases with both runs `InvalidStairRun`;
- 5,275 cases rejected at edit time (`InvalidStair`).

None of these cases reaches the budget, so equivalence of single valid flights is established.

### 2. Capacity and timing (release, single runs, 8-core Linux)

**Realistic dimensions, separate flights.** This is R1c's F1 probe: `elevation_mm = 3000`, `step_mm = 170` and `tread_min_mm = 250`, which gives 18 risers per flight. Each flight runs between its own pair of floors three cells apart, on rows three cells apart.

| n | `1eedce1` derived / refused | Cause of the refusals | First refused ID | Compile at `1eedce1` | Compile at `9794096` |
|---|---|---|---|---|---|
| 200 | 200 / 0 | — | — | 0.068 s | 0.072 s |
| 227 | 227 / 0 | — | — | 0.089 s | 0.093 s |
| 228 | 227 / 1 | `StairBudgetExceeded` | 228 | 0.089 s | 0.096 s (`InvalidStairRun`) |
| 300 | 227 / 73 | `StairBudgetExceeded` | 228 | 0.089 s | 0.099 s |
| 1,000 | 227 / 773 | `StairBudgetExceeded` | 228 | 0.130 s | 0.142 s |

**Default dimensions, one-storey flights.** Each flight rises 12 levels (3 m) with 12 risers.

| n | Derived / refused | First refused |
|---|---|---|
| 340 | 340 / 0 | — |
| 341 | 341 / 0 | — |
| 342 | 341 / 1 `StairBudgetExceeded` | 342 |
| 400 | 341 / 59 `StairBudgetExceeded` | 342 |

The documented capacities are exact: ⌊4096/18⌋ = 227 and ⌊4096/12⌋ = 341. In every case the derived flights are exactly IDs 1..k with no gaps.

**Coincident capped flights.** The dimensions are 1024/1/1, with floors at (0,0,0) and (2,0,1) and 1,024 risers per flight.

| k | Derived | Refused (`StairBudgetExceeded`) | Compile at `1eedce1` | Compile at `9794096` |
|---|---|---|---|---|
| 1 | 1 | 0 | 0.005 s | 0.005 s |
| 4 | 4 | 0 | 0.076 s | 0.078 s |
| 5 | 4 | 1 (ID 5) | 0.077 s | 0.078 s |
| 10 | 4 | 6 | 0.075 s | 0.080 s |
| 100 | 4 | 96 | 0.075 s | 0.079 s |
| 1,000 | 4 | 996 | 0.078 s | 0.091 s |
| 10,000 | 4 | 9,996 | 0.080 s | 0.201 s |
| 100,000 | 4 | 99,996 | 0.113 s | 1.341 s |

The fifth and later flights report `StairBudgetExceeded`. The rejected-run cost is now nearly flat (F3 resolved).

**Behavior after the budget is spent.** The probe is `after.rs`. Transitions 1–4 are capped flights that exactly fill the budget. Then:

- 5 is valid and over budget;
- 6 is noncardinal;
- 7 needs more than 1,024 risers;
- 8 is an unmarked stair;
- 9 is valid and reversed.

| ID | 1–4 | 5 | 6 | 7 | 8 | 9 |
|---|---|---|---|---|---|---|
| Verdict | `Stair` | `StairBudgetExceeded` | **`InvalidStairRun`** | **`InvalidStairRun`** | `AbstractStair` | `StairBudgetExceeded` |

Geometric invalidity therefore takes precedence over the budget even after it is spent. This is the better diagnostic, but it contradicts the docs (G1).

### 3. Mutation testing (release, `--test traversal --test project`)

| Mutation | Result |
|---|---|
| M1: `budget_spent = true` → `false` (first-fit) | **Caught** by `stair_budget_uses_a_prefix_rule…` |
| M2: set `budget_spent` on any `Err` (invalid runs spend) | **Caught** by the prefix test |
| M3: `build` returns `InvalidStairRun` for an over-budget run | **Caught** by both stair-budget tests |
| M4: `count > budget` → `>=` | **Caught** by `derived_stair_risers_are_budgeted_per_map_with_a_distinct_cause` |
| M5: budget not reduced by `derived_risers` | **Caught** by both |
| M6: `derived_risers` never incremented | **Caught** by both |
| M7: after the budget is spent, pass the remaining budget instead of 0 | **Caught** by the prefix test |
| M8: remove `spatial.dimensions.validate()` on load | **Caught** by `malformed_spatial_payloads_are_rejected_on_open` |
| M9: keep that validation but map it to `InvalidAllocation` | **Caught** (proves the F6 reason assertion) |
| M10: v2 guard `(CARDINAL_VERSION, true)` → `(CARDINAL_VERSION, _)` | **Caught** |
| M11: `MAX_MAP_STAIR_RISERS = 4 * MAX_STAIR_RISERS - 1` | **Survived**: all 21 tests pass (G2) |

The three named tests establish the intended behavior. The prefix test is well constructed:

- the invalid run (4) sits before the overflow;
- the run after the refusal (7) would exactly fit the 24 remaining risers;
- flight 5 exactly consumes all but 24 risers.

Two behaviors remain unpinned: an invalid run after the overflow (G1), and the absolute budget value (G2).

## New findings

### G1 · Low · The docs say every later enabled run reports `StairBudgetExceeded`, but later invalid runs report `InvalidStairRun`

- **Location:**
  - `docs/ARCHITECTURE.md:42`: "the first valid run that does not fit, plus every later enabled run, reports `StairBudgetExceeded`".
  - `src/navigation.rs:189-193`, the doc comment on `MAX_MAP_STAIR_RISERS`: "the first valid run that would exceed the budget and every later enabled run report `StairBudgetExceeded`".
  - The test doc comment at `tests/traversal.rs:432-433` ("every later enabled run is refused") and the R1-resolution F2 row say "refused", which is accurate.
- **Evidence:** in the `after.rs` probe above, IDs 6 (noncardinal) and 7 (over 1,024 risers) follow the overflow at ID 5 and report `Blocked(InvalidStairRun)`. The cause is that `stair_plan` runs before `build(0)`, so geometric validation always comes first.
- **Why it matters:** the code's behavior is the better one, because a user fixing a malformed stair sees the geometric cause, not a capacity message. However, ARCHITECTURE is the authoritative contract for the P2 editor's diagnostics (UI.md step 4). An editor built from that sentence would mislabel, or fail to surface, malformed runs once the budget is spent. No test pins either reading, so a future "simplification" could silently change it.
- **Recommended correction:** reword both places, for example: "the first valid run that does not fit and every later valid run report `StairBudgetExceeded`; geometrically invalid runs always report `InvalidStairRun` and spend nothing."
- **Regression test:** extend `stair_budget_uses_a_prefix_rule_in_transition_order` with an eighth enabled run that is noncardinal (for example `(A, e)` again). Assert that it reports `InvalidStairRun` after the overflow.

### G2 · Low · The budget value and documented capacity are not pinned by any test

- **Location:** `tests/traversal.rs:394-428`, where `within = MAX_MAP_STAIR_RISERS / MAX_STAIR_RISERS`, and `src/navigation.rs:194`.
- **Evidence:** mutation M11 (4095 instead of 4096) leaves all 47 tests passing. The budget test derives its expectations from the constant. The prefix test's 4,072-riser total fits under both values.
- **Why it matters:**
  - DATA-MODEL:31 and A13 state that the budget is not persisted and that changing it "changes which stored flights derive". A13 calls such a change a compatibility change.
  - ARCHITECTURE:42, A13 and the doc comment quote 4096, 341 and 227.
  - An accidental change to the constant, or to the riser-count formula (`ceil(rise / step)`), would silently invalidate stored maps and falsify the docs, and no test would fail.
- **Recommended correction:** pin the documented capacity in a test using literal values. One test is enough.
- **Regression test:** at default dimensions, 342 separate one-storey (12-level) flights. Assert that IDs 1–341 are `Stair` and ID 342 is `StairBudgetExceeded`. It compiles in about 0.09 s in release; a cheaper alternative is `assert_eq!(MAX_MAP_STAIR_RISERS, 4096)` plus a riser-count check. The 170 mm and 227-flight case could be added the same way.

### G3 · Suggestion · Remaining wording gaps in A13, A03 and DATA-MODEL

- **Location and evidence:**
  - A13: "re-enabling a lower-ID run, changing dimensions or moving a node can displace a higher-ID flight". Under the prefix rule, one such change displaces **every** later valid flight, including small ones that would fit. This was the reason for choosing the prefix rule, and the editor will need to explain it.
  - DATA-MODEL:31 states the limits and the ordering but not the flight capacity or the distinct `StairBudgetExceeded` cause. The F1 resolution row says the capacity is "documented in ARCHITECTURE.md, DATA-MODEL.md and A13". "Compile-time limits" is also ambiguous, since it could mean Rust constants or `compile()`.
  - A03 now says "Geometrically impossible runs report `InvalidStairRun`" and, two sentences later, repeats "Noncardinal, same-cell and over-steep runs report `InvalidStairRun`". The repeat omits the over-1,024-riser case.
- **Why it matters:** these are minor. The register and contracts are read by the P2 implementer, so precision is cheap now.
- **Recommended correction:**
  - A13: "…can refuse every higher-ID valid flight".
  - DATA-MODEL: say "code constants applied when a revision is compiled", or point to ARCHITECTURE:42 for capacity and causes.
  - A03: merge the two `InvalidStairRun` sentences.

## Regressions

I found none:

- All required checks pass (table below).
- The `walk` routes are unchanged:
  - cardinal 10→20→30→40;
  - archive 1→2 (Door 1)→4→5→1 (Portal);
  - `archive 5` exits 1 with "No connection from 1 to 5";
  - `create` followed by `project <dir> 2 2 4 5 1` walks the same archive route;
  - a second `create` on the existing directory exits 1 (File exists).
- The routes and treads of every single valid flight are bit-identical to `9794096` (Evidence §1).
- The only verdict change is `InvalidStairRun` → `StairBudgetExceeded` for over-budget valid runs. That change is intended.
- Adding a variant to the public `Obstruction` enum breaks no in-repo consumer. There is no exhaustive match outside `navigation.rs`, and none in the workshop or editor sources.

## Checks performed (actual results)

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0 |
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | **47 passed**, 0 failed: lib 2, kernel 11, layout 4, movement_routes 1, project 10, storage 4, structural_history 4, traversal 11. This matches TEST-PLAN. The traversal suite takes 1.20 s in debug. |
| The same with `--release` | 47 passed, 0 failed |
| `RUSTFLAGS="-D warnings" cargo check --workspace --all-targets --locked --offline --target wasm32-unknown-unknown` | exit 0 |
| `python3 editor/build.py && node tests/workshop.mjs && node tests/workshop-ui.mjs` (throwaway copy) | Built. 13/13 and 10/10 passed. |
| `walk` example: cardinal, archive, `archive 5`, create, project, and create on an existing directory | As listed under Regressions |
| Refactor equivalence, 30,000 randomized cases | Identical at both commits (§1) |
| Realistic, default-capacity and coincident capped probes, at both commits | §2 |
| Behavior after the budget is spent (invalid, unmarked and reversed runs) | §2, G1 |
| 11 mutations | 10 caught, 1 survived (§3, G2) |
| Doc cross-check | ARCHITECTURE:42; DATA-MODEL:31; AUDIT A03, A13, A15, A16 (A16 against the R1 L5 list); TEST-PLAN Stage 1 rows; R1-resolution (both tables); ROADMAP P1; and the doc comments in `navigation.rs` |

## Checks not performed

- **Bend 2:** not installed. This commit makes no formal claims.
- **Desktop probe:** not rebuilt or run. This commit does not touch it.
- **Browser:** no visual inspection of the workshop. The headless Node suites ran, and `1eedce1` changes no workshop or editor source.
- **Platforms:** no Windows or macOS runs.
- **Persistence:** no save/reopen determinism rerun. R1c established it for ID-ordered selection. The prefix rule is a pure function of the same ordered inputs, and `1eedce1` touches no persistence code.
- **Scaling:** no rerun of the R1c grid and custom-surface timings. A13 cites them, and the solid sweep is unchanged.

## Uncertainties

- **Timings** are single runs on one 8-core Linux machine and are indicative only.
- **Equivalence** is established by randomized sampling plus the existing tests, not exhaustively. The plan/build split is a mechanical move of unchanged arithmetic, which I also read line by line, so I consider the residual risk very low.
- **Capacity scope:** whether about 227–341 storey flights per map is enough before A13 lands remains a product judgement for the lead. The limit is now documented and diagnosable, which was the substance of F1.

## Recoverable checkpoint

- The reinspection is against `1eedce1`. The worktree is clean apart from this report.
- Scratch material is in the session scratchpad and may be cleared:
  - `equiv.rs`, `cap.rs` and `after.rs` (probes);
  - `mutate.py` and `mutrun.sh` (mutations M1–M11);
  - `checks.sh` and `checks.log`;
  - `equiv-{old,pnew}.txt`;
  - the copies `new/`, `pnew/`, `old/` and `mut/` (the last restored to the original sources).
- All probe parameters and mutations are restated above, so every case can be rebuilt.
