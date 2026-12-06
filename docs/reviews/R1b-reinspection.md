# R1b · Independent reinspection of the R1 corrections

- **Commit reinspected:** `141f95a` ("Resolve R1 review findings for P1 kernel stabilization"), diffed against `3ed9832`. The checkout branch is `t3/r1b-reinspect-kernel-corrections`, at the same commit as `stabilize/p1-checkpoint-recovery`.
- **Reviewer role:** independent review agent. I did not implement these changes or the original R1 review. I edited no implementation files. All probes and mutations ran in throwaway `git archive` copies with separate target directories in the session scratchpad. This report is the only repo file I created.
- **Inputs read:**
  - `docs/INDEPENDENT-REVIEWER-PROMPT.md` and `AGENTS.md`;
  - `docs/reviews/R1-stage1-kernel.md` and `docs/reviews/R1-resolution.md`;
  - the full diff of `141f95a`;
  - `src/{metrics,navigation,project,records}.rs` in the regions affected, plus the transition and dimension edit paths in `src/dungeon.rs`;
  - the corrected docs: `ARCHITECTURE`, `DESIGN-DECISIONS`, `ROADMAP`, `DATA-MODEL`, `AUDIT-FOLLOW-UP`, and `TEST-PLAN` (new section);
  - Master Directive §P1 (line 481).
- **Date:** 2026-12-05.

## Verdict

**PASS WITH FOLLOW-UPS.**

M1, M3, M5 and L4 are resolved. I checked each one independently, and the details are below. The deferrals of M2, M4, L1–L3, S1 and S2 are acceptable under AGENTS.md, because each is recorded with evidence in A13–A15.

There are no Critical or High findings. The corrections introduce no regression in the required checks.

This reinspection raises one **new Medium** finding (N1). The per-flight riser cap does not bound compile cost per map. A file of a few kilobytes with 100 maximal flights compiles in about 2 minutes in release mode, and the A13 completion criterion would not fix that. Under AGENTS.md, N1 must be corrected, or recorded in the audit register with a justification, before integration. It does not block on its own. The remaining new findings are Low: a missing load-path test, which mutation confirms, an untracked L5 deferral, and three doc nits.

## Status of R1 findings

| R1 finding | Claimed | Reinspection result |
|---|---|---|
| M1 unbounded stair flights | Fixed | **Resolved for the reported probe.** See the evidence below. A residual per-map variant is raised as N1. The load-path guard has no test (N2). |
| M2 compile scaling | Deferred (A13) | **Deferral acceptable.** The evidence and completion criterion are recorded, and there is no per-edit recompile consumer yet. A13 needs to be amended for N1. |
| M3 positional v1 regression | Fixed | **Resolved.** 15 manifest variants were probed; see below. A v2 map without `spatial` is still rejected, but no test protects that (N2). |
| M4 exterior walls block stairs | Deferred (A14) | **Deferral acceptable.** The behavior is documented in ARCHITECTURE, pinned by `generated_exterior_walls_block_a_stair_until_both_edges_are_opened`, and recorded as an open design decision. See S1 below for when it must be decided. |
| M5 inaccurate docs | Fixed | **Resolved.** All six R1 items are corrected and match the code. Three new or remaining minor doc inaccuracies are listed as D1–D3. |
| L1–L3, S1, S2 | Deferred (A15) | **Acceptable** for Low and Suggestion findings. A15 lacks completion criteria (D3). |
| L4 walk.rs formatting | Fixed | **Resolved.** I scanned `src`, `tests`, `examples` and `fixtures` for lines over 100 columns. The only one is `examples/history_cost.rs:191` (136 columns), which matches the stated exception. |
| L5 missing tests | Partly addressed | **Partly.** The M1, M3 and M4 tests were added. The remainder is said to be "a follow-up ticket", but no such ticket or audit row exists (N3). |

### M1 evidence (release build, throwaway copy)

This is the R1 probe rebuilt. It sets `elevation_mm = N`, `step_mm = 1` and `tread_min_mm = 1`, with a stair from `(0,0,0)` to `(1_000_000, 0, 1)`. The cells are far enough apart that run length never constrains the flight. Each case went through `SetDimensions` and also through `Project::open` of a saved cardinal v2 manifest, with only `spatial.dimensions` patched.

| N | `validate` / `SetDimensions` | Edit path compile | Load path (`Project::open`) |
|---|---|---|---|
| 1,024 | Ok | 4.3 ms, `Stair`, 1,024 treads | Ok; 5.0 ms, `Stair` |
| 1,025 | Ok | 3 µs, `Blocked(InvalidStairRun)` | Ok; `InvalidStairRun` |
| 10,000 | Ok | < 1 µs, `InvalidStairRun` | Ok; `InvalidStairRun` |
| 100,000 | Ok (= `MAX_DIMENSION_MM`) | < 1 µs, `InvalidStairRun` | Ok; `InvalidStairRun` |
| 100,001 | `InvalidDimensions("every dimension must be at most 100000 mm")` | — | rejected `map 1: InvalidDimensions(…)` |
| 1,000,000 | rejected (same message) | — | rejected |
| `u32::MAX` | rejected (same message) | — | rejected |

The four values the brief requires (10,000, 100,000, 1,000,000 and `u32::MAX`) produced no abort and no hang. The cap boundary is correct: 1,024 risers derive a flight and 1,025 report `InvalidStairRun`. In the repo test, the 1,025 case is rejected by the cap rather than by the run check, because a 4,000 mm run leaves 2,500 mm available against 1,024 mm required. The defaults validate, and both fixtures and every repo test still pass under the new bounds. `step_mm = 0` is rejected, which makes the `allowance == 0.0` branch in `stair_flight` a harmless dead guard. The riser count stays below 2⁵³ before the cap comparison, so the `f64` comparison is exact.

### M3 evidence (release build, open → save → reopen → save again)

I generated each case from `fixtures/cardinal-project-v1.json` or from a freshly created v2 project. For the positional cases, every JSON object was converted to an array in writer field order.

| Manifest | Result |
|---|---|
| v1 named (fixture) | Opens. The first save writes `project.pre-v2.json` identical to the original. The reopened map equals the opened map. The second save leaves the backup unchanged. The output is named, with `cardinal_version: 2`. |
| v1 fully positional | Same as above. |
| v2 fully positional (two maps, positional `spatial`, `dimensions` and `layout`) | Opens and saves with no backup. Reopens equal. The output is named. |
| v2 named | Same as above. |
| Named manifest with a positional map row | Same as v1 (backup written, identical). This is the R1 "trailing characters" case, now fixed. |
| Named manifest and row with positional 4-element `records` | Same as v1. |
| Positional manifest with named rows | Same as v1. |
| Positional manifest mixing a positional v2 map, a named v1 map and a named v2 map | Opens all 3 maps. Backup written (one v1 map is present). Reopens equal. |
| v1 positional with metadata at map and project level, including the integer 123456789012345678901234567890 | Opens and saves. Both metadata payloads are preserved byte-exact in the output. |
| v1 positional records with an explicit fifth `null` | Opens as v1, with backup. |
| **v2 named without `spatial`**, **v2 with `spatial: null`**, **v2 positional with 4-element records** | **All rejected:** `map 1: unsupported cardinal version 2`. |
| v1 with `spatial` present | Rejected (`unsupported cardinal version 1`). |
| Positional `cardinal_version: 3` | Rejected on open. As a save destination: `cannot overwrite a project with an unsupported version`, with no write. |
| Save destination `["other-format",1,0,[]]` | Refused, with no write. |

The relaxed `serde(default)` therefore does not let a cardinal v2 map without `spatial` load. I also built `3ed9832` and checked the named-form case. Before the change, the named "v2 without `spatial`" case already reached the same runtime guard, because Serde fills missing `Option` fields with `None` in map form. The runtime check in `Project::open` was, and remains, the only protection, and no test pins it (N2).

## New findings

### N1 · Medium · The per-flight riser cap does not bound compile cost per map

- **Location:**
  - `src/navigation.rs:183-185` (`MAX_STAIR_RISERS`, per flight);
  - `src/navigation.rs:346-367` (every enabled flight adds up to 1,024 tread solids);
  - `src/navigation.rs:388-395` (every route segment of every flight sweeps every solid);
  - `src/dungeon.rs:354-364` (any number of stair transitions may join the same two nodes).
- **Evidence:** this is probe `r1b_m1 multi k`, built in release. The dimensions are `elevation_mm = 1024`, `step_mm = 1` and `tread_min_mm = 1`, all valid. Floors are at `(0,0,0)` and `(2,0,1)`, joined by k stair transitions, each with `SetStairRun` enabled and each exactly at the cap.

  | k flights | compile (release) |
  |---|---|
  | 1 | 5.0 ms |
  | 10 | 0.58 s |
  | 50 | 15.4 s |
  | 100 | **116.5 s** |

  The cost is about k² × 2,049 route segments × 1,024 treads, so 1,000 flights would take hours. A 100-transition file is a few kilobytes and passes every load validation. M1's original concern, that a validated shared project hangs `walk project …` and the future editor or playtest (§12), therefore still holds per map, although not per flight.

  The A13 completion criterion would not fix this. A "cell-bucketed solid index" puts all k × 1,024 coincident treads in the same few buckets.
- **Why it matters:** the R1 remedy targeted hangs on validated input, and the resolution describes the result as "bounding allocation and sweep cost". The bound holds only per flight. Legitimate maps are unaffected: at default dimensions a flight has one riser per level.
- **Recommended correction:** choose one of the following.
  1. Add a per-map budget on derived tread solids (for example, total risers across enabled flights ≤ 4 × `MAX_STAIR_RISERS`). Report `InvalidStairRun` for the flights beyond it, in deterministic ID order.
  2. Add to A13 the adversarial measurement, the statement that the cap is per flight, and a completion criterion that covers coincident flights. The criterion could be a tread budget, or excluding a flight's sweep from treads that are not its own when the flights coincide.

  Option 1 is small and closes the M1 class of issue. Option 2 is the acceptable deferral if option 1 is rejected.
- **Regression test:** many capped flights between two nodes either compile within a stated time or exceed the budget and report `InvalidStairRun`. Use a deterministic count assertion rather than wall-clock time where possible.

### N2 · Low · The two load-time guards behind M1 and M3 are not protected by any test

- **Location:** `src/records.rs` (`spatial.dimensions.validate()` in `from_records`) and the `(1, false) | (CARDINAL_VERSION, true)` guard in `src/project.rs` (`Project::open`). The new tests are in `tests/traversal.rs` and `tests/project.rs`.
- **Evidence:** in a throwaway copy I made two mutations together. The first removed the `validate()` call from `from_records`. The second changed the guard to `(CARDINAL_VERSION, _)`. All 44 tests still passed. `dimensions_reject_unbounded_or_zero_lengths` exercises only `validate` and `SetDimensions`. R1's M1 regression test asked for "`SetDimensions` **and `from_records`** reject out-of-range values." No test opens a v2 map without `spatial`, which is the risk created by relaxing `MapRecords.spatial` to `serde(default)`.
- **Why it matters:** these are the guards that keep hostile files out (M1) and keep the v2 contract intact (M3, DATA-MODEL "required `spatial` object"). A refactor could silently drop either one.
- **Recommended correction:** add two cases to `invalid_second_map_future_schema_and_malformed_files_are_rejected`, or a sibling test:
  - `/maps/1/records/spatial/dimensions/elevation_mm` set to 100001, and `step_mm` set to 0;
  - `/maps/1/records/spatial` removed, and set to `null`.

  Also add one positional v2 map with 4-element records.
- **Regression test:** as described above. Each mutation I applied should make at least one test fail.

### N3 · Low · The L5 deferral is not tracked anywhere

- **Location:** `docs/reviews/R1-resolution.md`, row L5 ("remaining cases listed in the R1 report are a follow-up ticket"), and `docs/AUDIT-FOLLOW-UP.md`.
- **Evidence:** no audit row, issue or roadmap entry names L5. A15 lists only L1–L3, S1 and S2. A `grep` for `L5` and "follow-up ticket" in `docs/` finds only the resolution file and the R1 report.
- **Why it matters:** AGENTS.md uses the audit register for outstanding work. Untracked deferred tests tend to be lost, and several of the untested cases are safety cases: the undo cap with ID retirement, `u64::MAX` exhaustion through `Open`, and malformed `spatial` payloads.
- **Recommended correction:** add an audit row, or extend A15, that lists the remaining L5 cases (N2 covers part of them). Give a completion criterion such as "each case in R1 L5 has a named repo test".

### D1 · Low · The audit register's specialist evidence contradicts newer entries

- **Location:** `docs/AUDIT-FOLLOW-UP.md`, "Specialist evidence".
- **Evidence:**
  - **Spatial:** "Lower wall bounds … were [1.94, 0, 0] to [2.06, 3, 2] meters." These are 0.12 m walls. The A05 row on the same page and `metrics.rs` use 0.20 m, which gives [1.90 … 2.10]. This is the same stale-thickness issue M5 fixed in DESIGN-DECISIONS.
  - **Desktop:** "exited 101 with Wayland NoCompositor before creating a window … No graphical … result was observed." The new TEST-PLAN 2026-12-05 entry and `reviews/evidence/2026-12-05-desktop-probe-window.png` show that a window was created. I viewed the screenshot: the egui panel reads "Clicks: 0".
- **Recommended correction:** date or label these bullets as historical, and update the desktop bullet: a window was observed on 2026-12-05, and pointer input is still unverified.

### D2 · Low · ROADMAP P1 lists remaining work as if the list were complete

- **Location:** `docs/ROADMAP.md`, P1 row.
- **Evidence:** "Remaining P1 work is tracked in the audit register: compile scaling (A13), exterior walls at stairs (A14) and the Bend verdict." The list omits the open part of A03 (support under flights, which ARCHITECTURE line 42 flags), A15, the L5 tests, and now N1. The row's column is also meant to give a "next acceptance check", and the row no longer states one. Including the Bend verdict in P1 does match Master §P1 ("initial Bend verification").
- **Recommended correction:** use "Remaining P1 work includes …", or point to the register without listing items. State the next acceptance check, for example R1b closure followed by a decision on A14.

### D3 · Low · Doc gaps around the new constraints and deferrals

- **Locations and evidence:**
  - `docs/DATA-MODEL.md:31` says only "`SetDimensions` validates them". Loading now rejects any cardinal v2 file with a dimension above 100,000 mm or `step_mm = 0`. Those bounds are part of the persisted-data contract that DATA-MODEL owns. A v2 file written by `3ed9832` with such values no longer opens, which is acceptable because `3ed9832` was never accepted.
  - A15 has no completion criterion, although the register's column is "Evidence and completion criterion".
- **Recommended correction:** add one sentence on the load-time bounds to DATA-MODEL, noting that the riser cap is derived and not persisted. Give A15 a per-item criterion, or a criterion that each item gets a fix or an explicit "won't fix".

## Suggestions

- **S1 · A14 decision trigger:** A14 does not say when the decision must be made. UI.md step 4 ("Set lower and upper stair anchors") is P2 editor work. Record "decide before P2 stair authoring ships", so that the editor does not hard-code the two-`Open` recipe.
- **S2 · Coupling in the version probe:** `backup_before_migration` mirrors the field order of `Manifest` and `CardinalMap` by hand, using `IgnoredAny` and `#[allow(dead_code)]`. The current tests would catch a reordering, because the positional v1 test exercises both levels. A comment-level contract is fragile, though. A test that converts the writer's full output to positional form, as my probe did, would guard all nested records, including `spatial`, against future field additions.
- **S3 · Diagnostic wording (pre-existing):** a v2 map missing `spatial` reports "unsupported cardinal version 2". "cardinal v2 map requires `spatial` records" would point the user at the actual defect.

## Regressions

I found none:

- every required check passes;
- both fixtures and the default `Dimensions` validate;
- the `walk` routes are unchanged, and the manifest digest did not change after exploration;
- the workshop suites are unchanged;
- the `walk.rs` refactor is behavior-preserving, including the usage text and exit codes.

## Checks performed (actual results)

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0 |
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | 44 passed / 0 failed: lib 2, kernel 11, layout 4, movement_routes 1, project 9, storage 4, structural_history 4, traversal 9. This matches the TEST-PLAN breakdown. |
| The same with `--release` | 44 passed / 0 failed |
| `RUSTFLAGS="-D warnings" cargo check --workspace --all-targets --locked --offline --target wasm32-unknown-unknown` | exit 0 |
| `python3 editor/build.py && node tests/workshop.mjs && node tests/workshop-ui.mjs`, run in a throwaway copy so the worktree stayed clean | Built. 13/13 and 10/10 passed, 0 failed. |
| `walk cardinal 20 30 40` | 10→20→30→40, exit 0 |
| `walk archive 2 4 5 1` | 1→2 (Door 1)→4→5→1 (Portal), exit 0 |
| `walk archive 5` | "No connection from 1 to 5", exit 1 |
| `walk create <new>`, then `walk project <dir> 2 2 4 5 1` | Created with mode 0600. Same route, exit 0. SHA-1 unchanged after exploration. `create` on an existing directory exits 1, and the usage path exits 1. |
| M1 probe (edit and load paths, 7 values of N) | See the table above |
| N1 probe (k = 1, 10, 50, 100 capped flights) | See N1 |
| M3 probe (15 manifests, plus 3 save-into destinations) | See the table above |
| Comparison against `3ed9832` (build of the old commit) | Positional v1 fails at `3ed9832` with "invalid length 4", confirming the new test detects the regression. Named v2 without `spatial` already reached the runtime guard. |
| Mutation test (load-time `validate` and v2 `spatial` guard removed together) | All 44 tests still pass (N2) |
| Doc cross-check against the code | ARCHITECTURE link and flight rules (`navigation.rs:300-320, 346-367`); DESIGN-DECISIONS dimensions; A03, A05 and A11 rows; DATA-MODEL positional claim (now true, verified); TEST-PLAN counts. Visual check of the evidence PNG. |

## Checks not performed

- **Bend 2:** not installed. The corrections make no formal claims, and none were checked.
- **Desktop probe:** I did not rebuild or rerun it. I checked only that the committed screenshot matches the TEST-PLAN description. Pointer input is still unverified, as TEST-PLAN states.
- **Browser:** no visual inspection of the workshop. Only the headless Node suites ran. The workshop sources are unchanged by `141f95a`.
- **Platforms:** no Windows or macOS runs, and no filesystems without hard links (L2 remains a hypothesis).
- **Remaining R1 cases:** I did not re-run the R1 grid performance measurements (A13 numbers) or the exhaustive `painted_continuation` equivalence, because `141f95a` touches neither path.

## Uncertainties

- N1 severity depends on how far shared or hostile projects are in scope before P2. I rated it at the same level as M1, because the failure mode and the input class are the same.
- The 5-second wall-clock assertion in `stair_flights_are_capped_at_the_maximum_riser_count` is very generous: the rejected case runs in microseconds. It is unlikely to flake, but it would not detect a moderate performance regression.

## Recoverable checkpoint

- The reinspection is against `141f95a`. The worktree is clean apart from this report.
- Scratch probes are in the session scratchpad and may be cleared:
  - `copy/examples/r1b_m1.rs`, `r1b_m3.rs` and `r1b_saveinto.rs`;
  - `gen_m3.py` and the `m3/` manifests;
  - the `old/` (`3ed9832`) and `mut/` (mutation) copies.
- The essential inputs are restated in the findings above, so every case can be rebuilt.
