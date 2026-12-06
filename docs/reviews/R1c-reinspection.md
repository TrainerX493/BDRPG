# R1c · Independent reinspection of the R1b follow-up corrections

- **Commit reinspected:** `9794096` ("Resolve R1b follow-ups: per-map stair budget and load-guard tests"), diffed against `141f95a`. Checkout branch `t3/r1c-reinspect-r1b-followups`, at the same commit as `stabilize/p1-checkpoint-recovery`.
- **Reviewer role:** independent review agent. I did not implement this change, R1 or R1b. I edited no implementation files. All probes and mutations ran in throwaway `git archive` copies with separate target directories in the session scratchpad. This report is the only repo file I created.
- **Inputs read:** `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `AGENTS.md`, `docs/reviews/R1b-reinspection.md`, `docs/reviews/R1-resolution.md` (including "R1b reinspection and follow-up"), the R1 L5 list in `docs/reviews/R1-stage1-kernel.md`, the full diff of `9794096`, `src/navigation.rs` (`stair_flight`, `Dungeon::compile`), `src/dungeon.rs` (`apply`, `edited`, `UndoLog`), `src/records.rs` (`from_records`), `src/project.rs` (`Project::open`), `docs/{AUDIT-FOLLOW-UP,ROADMAP,DATA-MODEL,TEST-PLAN,ARCHITECTURE,UI}.md` for the affected passages, and Master Directive search hits for stairs and repair (lines 118, 124).
- **Date:** 2026-12-05.

## Verdict

**PASS WITH FOLLOW-UPS.**

There are no Critical or High findings, and no regression. The required checks pass with 46 tests in debug and in release.

- **N1 is resolved as reported.** The per-map budget bounds the reported adversarial case: 100 coincident capped flights went from 116.5 s to 0.089 s. Only flights 1–4 derive.
- **N2 is resolved.** Each load guard, removed on its own, makes the new test fail.
- **N3 and D1–D3 are addressed.** A few precision gaps remain.

This reinspection raises one new **Medium** finding, F1. The budget is not only a hostile-input limit. Plausible large maps reach it, and when they do it rejects valid stairs silently and non-locally, with the same diagnostic as a geometrically invalid flight. Neither the capacity nor that behavior is documented. Under AGENTS.md, F1 must be corrected, or its deferral recorded with a justification. Neither option needs a large change; see the remedy. The remaining findings are Low or Suggestion.

## Status of R1b findings

| R1b finding | Claimed | Reinspection result |
|---|---|---|
| N1 per-map stair cost | Fixed | **Resolved for the reported class.** The probe table is below. It reaches a new capacity issue (F1). Residual cost terms are recorded as F3 and F4, and the selection semantics as F2. |
| N2 untested load guards | Fixed | **Resolved.** Removing load-time `validate()` makes `malformed_spatial_payloads_are_rejected_on_open` fail, and so does relaxing the v2 `spatial` guard. Each was mutated separately. The positional v2 four-element-records case that R1b also suggested was not added. A16 covers it only vaguely (F5). |
| N3 untracked L5 | Tracked as A16 | **Resolved, with one precision gap.** A16 lists every L5 item except "stair + exterior walls", which an existing test already pins. It summarizes the malformed-`spatial` list as "the remaining malformed `spatial` payloads" and does not enumerate it, so the criterion "one named repo test per case" cannot be checked (F5). |
| D1 stale specialist evidence | Fixed | **Resolved.** The spatial bullet is labeled historical, and the desktop bullet matches the screenshot. I viewed it: the panel shows "Check pointer input" and "Clicks: 0". |
| D2 ROADMAP P1 | Fixed | **Resolved.** The row lists A03 (support), A13, A14, A15, A16 and Bend, and states a next acceptance check. |
| D3 DATA-MODEL bounds, A15 criteria | Fixed | **Resolved.** DATA-MODEL states the 100,000 mm and 1 mm load bounds and both stair limits. A15 has a completion criterion. |
| S1 A14 deadline | Adopted | **Resolved.** UI.md step 4 is the stair-anchor step, as cited. |
| S2 positional round-trip | Recorded in A16 | **Accepted.** |
| S3 version-2 message | Deferred | **Accepted.** The resolution says "A15 scope", but A15's row does not mention it (F5). |

### N1 evidence (release build, throwaway copy)

This is the R1b probe rebuilt. The dimensions are `elevation_mm = 1024`, `step_mm = 1` and `tread_min_mm = 1`. Floors are at `(0,0,0)` and `(2,0,1)`, and k stair transitions with `SetStairRun` join them, each exactly 1,024 risers. The timing is of `compile()` alone.

| k | Compile at `9794096` | At `141f95a` (R1b) | Derived flights | `InvalidStairRun` |
|---|---|---|---|---|
| 1 | 6.6 ms | 5.0 ms | [1] | 0 |
| 4 | 87.5 ms | — | [1, 2, 3, 4] | 0 |
| 5 | 92.6 ms | — | [1, 2, 3, 4] | 1 |
| 10 | 87.7 ms | 0.58 s | [1, 2, 3, 4] | 6 |
| 100 | 89.3 ms | 116.5 s | [1, 2, 3, 4] | 96 |
| 1,000 | 0.122 s | (hours, extrapolated) | [1, 2, 3, 4] | 996 |
| 10,000 | 0.271 s | — | [1, 2, 3, 4] | 9,996 |
| 100,000 | 1.259 s | — | [1, 2, 3, 4] | 99,996 |

Exactly the first four flights by transition ID derive in every case. Cost is now flat until it turns linear in the count of rejected flights (F3).

**Shorter flights stacked on the same two cells.** The total is the full 4,096-riser budget plus three extra flights.

| Risers per flight | Flights | Compile | Derived | Rejected |
|---|---|---|---|---|
| 1 | 4,099 | 71.7 ms | 1..4096 | 3 |
| 4 | 1,027 | 73.4 ms | 1..1024 | 3 |
| 16 | 259 | 77.7 ms | 1..256 | 3 |
| 64 | 67 | 84.9 ms | 1..64 | 3 |
| 256 | 19 | 78.3 ms | 1..16 | 3 |
| 1,024 | 7 | 77.8 ms | 1..4 | 3 |

How the budget is divided among flights does not change the bound. The worst stacked case is about 80 ms.

**Flights combined with many walls or surfaces.** The four capped flights are coincident.

| Map | Without flights | With 4 flights |
|---|---|---|
| Filled 32² grid with exterior walls | 0.012 s | 0.147 s |
| Filled 64² grid with exterior walls | 0.170 s | 0.477 s |
| Filled 96² grid with exterior walls | 0.887 s | 1.618 s |
| 2 floors and 10,000 custom surfaces | 0.001 s | 0.273 s |
| 2 floors and 50,000 custom surfaces | 0.007 s | 1.299 s |
| 2 floors and 100,000 custom surfaces | 0.015 s | 3.580 s |

The budget does not bound this term. It is linear in the solid count, with a constant of about 8,000 route segments (F4).

**Determinism.** I used `History`, `Project::save` and `Project::open`. Transitions 1–5 are all stairs, with runs enabled on 2–5, so four flights fill the budget.

| Step | Derived flights |
|---|---|
| Initial state | [2, 3, 4, 5] |
| Enable run on 1 | [1, 2, 3, 4]: 5 is silently invalidated |
| Undo | [2, 3, 4, 5] |
| Redo | [1, 2, 3, 4] |
| Remove transition 3 | [1, 2, 4, 5] |
| Save and reopen the redo state | [1, 2, 3, 4] |

After the reopen, `compile()` output is equal, `records()` are equal, and a re-save is byte-identical. Selection is therefore deterministic across undo, redo and reload, because `transitions()` is a `BTreeMap` and IDs are preserved. New transitions always receive IDs above the high-water mark, so adding a stair can never displace an existing flight. Displacement happens only through:

- re-enabling an older run;
- `SetDimensions`;
- moving a node, which changes riser counts.

**First-fit.** IDs 1–3 have 1,024 risers each, ID 4 has 1,000 and ID 5 has 1,024. ID 6 has 24 and uses a separate pair of cells. The result was that 1, 2, 3, 4 and 6 derive, and only 5 is rejected. Selection is first-fit, not "until the budget is spent" (F2).

**Is ID-order rejection acceptable?** As a provisional guard against adversarial input, yes. It is deterministic, stable across history and reload, and new content cannot displace old. Two things are missing: the documentation of first-fit and of non-local displacement (F2), and any acknowledgement that legitimate maps reach the limit (F1).

### N2 evidence (mutation, throwaway copy, release)

| Mutation | `malformed_spatial_payloads_are_rejected_on_open` |
|---|---|
| Remove `spatial.dimensions.validate()` from `Dungeon::from_records` | **FAILED** (`tests/project.rs:331`) |
| Guard `(1, false) \| (CARDINAL_VERSION, true)` changed to `(CARDINAL_VERSION, _)` | **FAILED** (`tests/project.rs:331`) |
| Unmutated | ok |

Mutations of the N1 test, `derived_stair_risers_are_budgeted_per_map_in_transition_order`:

| Mutation | Result |
|---|---|
| Budget `.filter` removed | FAILED, "flight 5" `left: Some(Stair)` |
| `<=` changed to `<` | FAILED, flight 4 `Blocked(InvalidStairRun)` |
| `derived_risers +=` removed | FAILED |

The budget test takes 1.05 s in debug and 0.06–0.08 s in release. Its 10 s wall-clock assertion is generous, and the deterministic per-ID assertions carry the real check.

## New findings

### F1 · Medium · The per-map budget silently rejects valid stairs in plausible large maps, with an indistinguishable diagnostic

- **Location:**
  - `src/navigation.rs:186-189` (`MAX_MAP_STAIR_RISERS`) and `:362-376` (the filter);
  - `Obstruction::InvalidStairRun`, which is reused for budget exhaustion;
  - `docs/ARCHITECTURE.md:42` and the A03 row, which list the `InvalidStairRun` causes without the budget.
- **Evidence:** probe `realistic`, release build. The dimensions are realistic: `elevation_mm = 3000` (one storey per level), `step_mm = 170` and `tread_min_mm = 250`, which gives 18 risers per flight. The n flights are separate, each between its own pair of floors three cells apart, on rows three cells apart. None overlaps another.

  | n | With the budget | With the budget filter removed |
  |---|---|---|
  | 200 | 200 `Stair`, 0.072 s | 200, 0.081 s |
  | 227 | 227, 0.092 s | 227, 0.106 s |
  | 228 | **227** (#228 is `InvalidStairRun`), 0.094 s | 228, 0.089 s |
  | 300 | **227**, 0.098 s | 300, 0.148 s |
  | 1,000 | **227**, 0.140 s | 1,000, 1.936 s |

  At default dimensions, a 3 m storey is 12 levels, which allows 12 risers per flight and so 341 storey flights per map. With the n = 300 map, the budget turns a 0.15 s compile into one where 73 valid staircases report `Blocked(InvalidStairRun)`. That is the same diagnostic as a noncardinal or over-steep run. Enabling an older run can also invalidate a newer flight that previously worked (see the determinism evidence).
- **Why it matters:**
  - Master line 118 asks to "disconnect invalid navigation relationships safely and provide repair tools". UI.md step 4 asks the editor to "diagnose disconnected endpoints".
  - With one shared obstruction, a user or the P2 editor cannot tell "this stair is malformed" from "this map has too many stair risers".
  - The capacity is not documented anywhere. ARCHITECTURE:42, the authoritative description of flight validity, still lists only geometric causes.
  - The brute-force sweep is genuinely quadratic for separate flights too (1,000 flights take 1.9 s without the budget). So the budget is defensible until A13's index lands, but only as a documented capacity limit.
- **Recommended correction:**
  1. Give budget exhaustion its own `Obstruction` variant (for example `StairBudgetExceeded`), or a compiled diagnostic, so that it differs from geometric invalidity.
  2. Document the capacity in ARCHITECTURE:42, A03 and DATA-MODEL. State the realistic-dimension capacity (about 227 storey flights at 170 mm risers, 341 at defaults), the first-fit ID order, and the non-local effect of re-enabling a run.
  3. In A13's completion criterion, require that separate flights stop counting against a global budget once the spatial index exists. Any remaining budget would then apply only to overlapping or coincident flights. A cheap interim alternative is a per-flight AABB pre-filter of solids before the segment sweep, which would make separate flights near-linear now.

  If (1) is deferred, record the deferral and its justification in A13 or A15.
- **Regression test:**
  - Five flights over budget: assert that the fifth reports the budget-specific cause, not `InvalidStairRun`.
  - If an AABB pre-filter or index is adopted: 300 separate 18-riser flights all derive within a stated budget.

### F2 · Low · The selection rule is first-fit, not "until the budget is spent", and the comment and docs misstate it

- **Location:**
  - `src/navigation.rs:364`: "Flights are derived in transition-ID order until the map budget is spent."
  - `navigation.rs:186-188`, the A13 row and the R1-resolution N1 row: "flights beyond it (in transition-ID order) report `InvalidStairRun`".
- **Evidence:** in the first-fit probe, flight 5 (1,024 risers) is rejected and the later flight 6 (24 risers) derives. In the displacement probe, enabling the run on transition 1 silently invalidates the working flight 5. Undo restores it.
- **Why it matters:** both behaviors are legitimate, but anyone who designs the editor diagnostic from the comment would get them wrong. The non-local displacement is the user-visible part.
- **Recommended correction:** state "first-fit in transition-ID order: a flight that would exceed the remaining budget is rejected, and later smaller flights may still derive". Note that re-enabling a run, changing dimensions or moving a node can invalidate higher-ID flights. Alternatively, switch to prefix semantics and reject every flight after the first overflow. That rule is monotone and easier to explain. Either way, pin it with a test.
- **Regression test:** the first-fit or prefix case above, with explicit per-ID expectations.

### F3 · Suggestion · Over-budget flights are fully derived before rejection

- **Location:** `src/navigation.rs:365-366`. `stair_flight(..)` allocates up to 1,024 treads and about 2,049 route points, and only then does `.filter` discard them.
- **Evidence:** 100,000 rejected capped runs compile in 1.259 s. 100,000 unmarked (abstract) stair transitions between the same cells compile in 0.017 s, so the rejected runs cost about 74 times more.
- **Why it matters:** the cost is linear and not a hang. It is avoidable waste on exactly the inputs the budget exists for.
- **Recommended correction:** compute the riser count, `ceil(rise / step)`, before deriving the flight, and skip derivation when it cannot fit. This could be a small helper shared with `stair_flight`.
- **Regression test:** optional. A count-based assertion is possible if the helper is exposed internally.

### F4 · Low · A13 understates the stair sweep term, which the budget does not bound against walls and surfaces

- **Location:** `docs/AUDIT-FOLLOW-UP.md`, A13: "Stacked stair flights are a second quadratic term (each flight's route against every tread); it is bounded by a per-map budget".
- **Evidence:** each route segment is swept against every solid in `collision.solids`, not only treads (`navigation.rs:401-406` → `Collision::obstruction`). The budget caps the route segments at about 8,000–12,000. The cost is therefore about segments × (treads + walls + surfaces).
  - 2 floors, 4 capped flights and 100,000 custom surfaces: 3.58 s, against 0.015 s without the flights.
  - 96² grid: 0.887 s without flights, 1.618 s with them.

  The term is linear in the file, so it is not a hang, but the A13 text implies it is fully bounded.
- **Recommended correction:** reword A13: "each flight's route against every solid; the budget bounds route length (~2× budget segments), so this term is linear in the solid count with a constant of about 8k". Record the measurements above. The planned cell-bucketed index addresses it, so no further correction is needed.
- **Regression test:** none required. The A13 equivalence test should include flights.

### F5 · Low · Review-state and tracking wording slightly ahead of evidence

- **Locations and evidence:**
  - `docs/TEST-PLAN.md`, last row: "R1b PASS WITH FOLLOW-UPS (1 new Medium, fixed)". `R1-resolution.md` marks N1 and N2 "Fixed". Both were written before any reinspection of `9794096`.
  - The audit rows A02–A06 and A08 say "independently reviewed (R1, R1b)". For their content this is accurate: R1b reinspected `141f95a`, and this commit changes only the status labels of those rows. However, A03's limits now depend on the per-map budget, which only this review (R1c) covers, and A03 does not mention the budget at all.
  - A16 summarizes the R1 L5 malformed-`spatial` list as "the remaining … payloads" without enumerating it. That list covers a stair run on a portal, duplicate or missing runs, odd or zero subdivisions, surface IDs that are zero or above `last`, an inverted rectangle, unknown fields, and allocations below the IDs present. It also omits R1b N2's positional v2 four-element-records case.
  - The S3 deferral says "A15 scope", but A15 does not list it.
- **Why it matters:** the register is the source of truth for outstanding work. "Fixed" before reinspection, and unenumerated criteria, make closure hard to audit.
- **Recommended correction:**
  - After R1c, update TEST-PLAN and the resolution to cite R1c, for example "fixed, reinspected R1c".
  - Mention the per-map budget in A03 and mark A03 as reviewed by R1c.
  - Enumerate A16's malformed-payload cases, or link R1 L5 explicitly, and add the positional v2 four-element case.
  - Add S3 to A15.

### F6 · Suggestion · The load-guard test asserts only `is_err()`

- **Location:** `tests/project.rs:313-343`.
- **Evidence:** each case checks only `Project::open(..).is_err()`. Mutation shows that each guard is currently the reason for rejection. A future change that rejects these files for an unrelated reason, such as a serde shape change, would still pass while the guard silently disappeared.
- **Recommended correction:** assert the error text. Dimension cases should contain `InvalidDimensions`, and the `spatial` cases `unsupported cardinal version 2`, or S3's improved message once adopted.

## Regressions

I found none:

- every required check passes;
- the `walk` example routes are unchanged (cardinal 10→20→30→40, archive 1→2 (Door 1)→4→5→1 (Portal), archive 5 refused with exit 1);
- the budget does not affect any existing test, fixture or default-dimension map;
- reload is byte-stable.

## Checks performed (actual results)

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0 |
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | **46 passed**, 0 failed: lib 2, kernel 11, layout 4, movement_routes 1, project 10, storage 4, structural_history 4, traversal 10. This matches TEST-PLAN. |
| The same with `--release` | 46 passed, 0 failed |
| `RUSTFLAGS="-D warnings" cargo check --workspace --all-targets --locked --offline --target wasm32-unknown-unknown` | exit 0 |
| `python3 editor/build.py && node tests/workshop.mjs && node tests/workshop-ui.mjs`, in a throwaway copy | Built. 13/13 and 10/10 passed. |
| `walk` example (cardinal, archive, blocked archive 5) | As listed under Regressions |
| N1 probe for k = 1, 4, 5, 10, 100, 1,000, 10,000 and 100,000 | See the N1 evidence |
| Stacked shorter flights (1, 4, 16, 64, 256 and 1,024 risers per flight) | See the N1 evidence |
| Flights with grids (32², 64², 96²) and with 10k, 50k and 100k custom surfaces | See the N1 evidence and F4 |
| Determinism across undo, redo, removal, save and reopen, and re-save | See the N1 evidence |
| First-fit probe | See F2 |
| Realistic-dimension capacity, with and without the budget filter | See F1 |
| Mutations: two load guards and three budget mutations | All caught (N2 evidence) |
| Doc cross-check | A02–A06, A08, A13–A16, specialist evidence, ROADMAP P1, DATA-MODEL:31, TEST-PLAN Stage 1, ARCHITECTURE:42, UI.md step 4, R1 L5 list against A16. I viewed the desktop screenshot. |

## Checks not performed

- **Bend 2:** not installed. This commit makes no formal claims.
- **Desktop probe:** not rebuilt or rerun. I checked only that the committed screenshot matches the docs. Pointer input remains unverified.
- **Browser:** no visual inspection of the workshop. The headless Node suites ran, and the workshop sources are unchanged by `9794096`.
- **Platforms:** no Windows or macOS runs, and no debug-mode timing of the probes apart from the repo test.
- **R1 grid measurements:** I re-measured only the 32², 64² and 96² grids, as part of F4.

## Uncertainties

- **F1 severity** depends on the intended scale of a single map, which no requirement states. I rated it Medium because the failure is silent, non-local and indistinguishable from a geometric error, and because UI.md step 4 requires diagnosing disconnected endpoints. If the lead judges that more than about 200 storey staircases per map is out of scope before A13, documentation plus a distinct diagnostic is enough.
- **Persistence:** the budget and the 1,024 cap are code constants, not persisted. A future version that changes either will change which stored flights derive, with no migration signal. A13's "re-evaluated riser budget" implies such a change. It should be recorded as a compatibility consideration.
- **Timing:** all timings are single runs on one 8-core Linux machine and are indicative only.

## Recoverable checkpoint

- The reinspection is against `9794096`. The worktree is clean apart from this report.
- Scratch material is in the session scratchpad and may be cleared:
  - `copy/examples/r1c.rs`, with modes `capped`, `short`, `firstfit`, `displace`, `grid`, `surfaces` and `abstract`;
  - `realistic.rs`;
  - the `mut/` mutation copy, restored to the original sources;
  - `checks.log` and `ws.log`.
- The essential parameters are restated above, so every case can be rebuilt.
