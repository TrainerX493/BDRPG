# R1 · Independent review of Stage 1 P1 kernel stabilization

- **Commit reviewed:** `3ed9832`. The review range is `f5d8d0d..3ed9832`, which covers `83a209d` and `3ed9832` (44 files, +3726/−509).
- **Reviewer role:** independent review agent. I did not implement this change. I edited no implementation files. All probes ran in a throwaway copy (`git archive HEAD`) with a separate target directory.
- **Governing documents read:** `docs/INDEPENDENT-REVIEWER-PROMPT.md`, `AGENTS.md`, Master Directive §4–§6, §12, §14 and §16, and the changed docs (`DATA-MODEL`, `ARCHITECTURE`, `AUDIT-FOLLOW-UP`, `DESIGN-DECISIONS`, `ROADMAP`, `TEST-PLAN`, `MOVEMENT-CORRESPONDENCE`).
- **Date:** 2026-12-05.

## Verdict

**CHANGES REQUIRED.** There are no Critical or High findings. Five Medium findings remain. Three of them are small and should be fixed before acceptance because they fail a stated acceptance criterion or crash on validated input:

- **M1:** a crash or hang on validated input.
- **M3:** a compatibility regression against documented persistence behavior (AC 6).
- **M5:** inaccurate docs (AC 8).

M2 (compile scaling) and M4 (generated walls vs. stairs) may be deferred, but only with a written justification and an entry in the audit register.

Bend 2 is not installed, so no formal proof claims could be checked. The change makes no new proof claims, and `FORMAL-VERIFICATION.md` correctly says the native lattice laws "await proof".

## Acceptance criteria status

| AC | Status | Basis |
|---|---|---|
| 1 · A02 physical traversal | **Met** | Repo tests pass. I also checked that the lower-wall block is reproduced at negative and at extreme i32 cells (`(i32::MIN, i32::MIN)` and `(i32::MAX-1, i32::MAX)`). Grazing contact holds both vertically (roof exactly at 1.8 m walks, 1.7 m blocks) and horizontally (a slab edge exactly at the body half-width walks, one subgrid unit closer blocks). The physical check precedes the permission closure, and a rejected move leaves the player in place. See L1 for how the cause is chosen. |
| 2 · A03 stairs (partial) | **Met for stated scope** | In all four cardinal directions, ascending and descending, at negative levels, at extreme cells and at `i16::MIN` levels, the flight is valid, every riser is ≤ 0.25 m and every tread is ≥ 0.15 m. A 2 m rise between adjacent cells gives `InvalidStairRun`. An unmarked stair stays `AbstractStair`. Portals are distinct. See M4 and M5 for the doc mismatch about "neighbor". |
| 3 · A04/A05 dimensions, layout | **Met, with a validation gap** | Rescale is exact or rejected and atomic. It works at the domain extremes, including 4→65534→4 round-tripping a full-domain surface. Odd, zero and one subdivisions are rejected, and so is one unit beyond the domain. See M1 for missing upper bounds on dimensions. |
| 4 · A06 identity | **Met** | Verified across deletion, an abandoned branch, the 60-commit/50-undo cap, a rejected batch (correctly *not* retiring IDs it never committed), reopen, `u64::MAX` exhaustion (`IdExhausted`), and None vs `Some(0)`. |
| 5 · A08 Opening | **Met** | The ID is retained through Open; a cleared ID cannot be reused; an opening survives moving its neighbour away; undo and reopen are covered by the repo tests. |
| 6 · Persistence | **Partially met** | The named-form v1 fixture, the backup, an abort on a differing backup, a mixed v1/v2 manifest (backed up), a read-only directory, a directory or symlink at the backup path, and an unsupported destination version all behave correctly. **Positional v1 input regressed (M3).** |
| 7 · Workshop compatibility | **Met** | Workshop JS tests pass. The new `painted_continuation` matches the old JS bend rule on all **524,288** inputs (16 wanted headings × 2¹⁶ exit masks with the wanted bit clear). Legacy exports are intact (`add, clear, connection, position, vector, walk`, plus the new `painted_continuation`). Rejecting duplicate painted walls is an intentional, documented tightening (A10). The writer never emits duplicates, because it serializes a `Map` and a `Set`. |
| 8 · Docs | **Not met** | See M5 and M3. |

## Findings

### M1 · Medium · Validated dimensions allow unbounded stair flights, which hang or abort `compile`

- **Location:** `src/metrics.rs:42-76` (`Dimensions::validate`), `src/navigation.rs:196-250` (`stair_flight`), `src/records.rs:105-109` (load accepts the dimensions).
- **Evidence:** `validate` bounds only `cell_mm` (≤ 100000). It accepts any `elevation_mm`, any `tread_min_mm` ≥ 1 and **`step_mm = 0`**. `stair_flight` computes `count = ceil(rise/step)` and calls `Vec::with_capacity(count)`. The only limit is the available run, which can reach ~4×10¹⁴ mm across the i32 domain. Every route segment is then swept against every solid, including all of its own treads, so the cost is quadratic in `count`. I ran a release build with `elevation_mm = N`, `step_mm = 1`, `tread_min_mm = 1`, a one-level rise and cells far enough apart:
  - N = 10,000 risers: compile **0.44 s**.
  - N = 100,000 risers: compile **85 s**.
  - N = 1,000,000 risers: exceeded a 120 s timeout.
  - N = 4,294,967,295 risers: **process aborted** (memory allocation failure, exit 134, under `ulimit -v 8 GB`).

  `Dungeon::from_records` accepts these dimensions (my malformed-payload probe: "huge elevation: Ok", "step 0: Ok"). A project file that passes validation can therefore hang or crash any consumer that compiles it (`walk project …`, and the future editor and playtest).
- **Why it matters:** §12 says the editor must reject unsafe required data. Shared or library projects are an expected input. An abort loses unsaved work in every open map. The `validate` comment ("Keeps half-millimeter offsets representable…") implies domain safety that only covers `cell_mm`.
- **Remedy:**
  - Add upper bounds for `elevation_mm`, `step_mm`, `tread_min_mm`, wall and door heights and body sizes, for example ≤ 100000 mm, matching `cell_mm`.
  - Require `step_mm ≥ 1`, or explicitly document 0 as "automatic steps disabled" and report a distinct diagnostic.
  - Cap the riser count per flight (for example ≤ 1024) and return `InvalidStairRun` beyond it.
  - Replace `with_capacity(count)` with a checked size.
- **Regression test:** `SetDimensions` and `from_records` reject out-of-range values. A flight with more risers than the cap reports `InvalidStairRun` and compiles in a bounded time.

### M2 · Medium · `compile` is O(links × solids) and becomes interactive-hostile at modest map sizes

- **Location:** `src/navigation.rs:174-181` (`Collision::obstruction` is a linear scan) and its callers at 374-412.
- **Evidence:** filled square grids with exterior walls on, measured in the scratch example `adv_perf grid`:

  | Grid | Floors | Links | Release | Debug |
  |---|---|---|---|---|
  | 16² | 256 | 960 | 1.0 ms | 11 ms |
  | 32² | 1,024 | 3,968 | 12 ms | 153 ms |
  | 64² | 4,096 | 16,128 | **179 ms** | **2.34 s** |
  | 96² | 9,216 | 36,480 | **0.97 s** | **11.9 s** |

  The growth is roughly quadratic (×4 cells gives ×14 time). Every floor surface is a solid, so each link sweeps against every floor in the map.
- **Why it matters:** the architecture compiles a fresh revision for exploration after edits. At 64² cells a debug build already takes seconds per edit. A09 (history cost) measured 128² maps, a size at which this compile would take many seconds even in release.
- **Remedy:** add a broad phase. A `BTreeMap<(x, z), Vec<solid index>>` bucketed by cell, queried with the swept AABB, is enough, because every current solid is axis-aligned and cell-bounded. As a cheaper alternative, cull by the level range `[foot − body_height, foot + body_height]` first. If deferred, record the measurement and a size budget in `AUDIT-FOLLOW-UP.md`.
- **Regression test:** a release-mode bench or `#[ignore]` test asserting that 128² compiles under a stated budget. Add a correctness test showing that the broad-phase result equals the brute-force result on randomized maps.

### M3 · Medium · Positional (array-form) v1 records no longer load, and positional manifests cannot be saved

- **Location:** `src/records.rs:43-49` (`MapRecords.spatial` has no `#[serde(default)]`), `src/project.rs:74-86` (the `Versions` probe in `backup_before_migration`), and `docs/DATA-MODEL.md`, the last paragraph ("The reader also accepts those records in Serde's positional field order and normalizes them to named objects on save").
- **Evidence:** `AUDIT-FOLLOW-UP` A11 records that positional input was accepted and reinspected for cardinal v1. Adding a fifth field without `default` changes serde's sequence arity. I wrote and opened four probe manifests:
  - A v1 map whose `records` is `[floors, boundaries, transitions, start]`: `invalid length 4, expected struct MapRecords with 5 elements`.
  - A fully positional manifest with 4-field records: the same error.
  - A positional map row `[2,"P",1,[…,null]]`: **opens**, but `save` fails with `trailing characters`, because `Versions`/`MapVersion` read the row positionally. No backup is written.
  - A fully positional v2 manifest `["bendy-dungeon-project",1,0,[]]`: opens, but `save` fails with `invalid type: integer 0, expected a sequence`.

  These failures are closed (no data is lost), but the documented "normalizes on save" behavior does not happen, and v1 positional input regressed.
- **Why it matters:** AC 6 requires the reader to accept cardinal v1, and the docs promise positional acceptance. A previously accepted file now fails to open.
- **Remedy:**
  - Add `#[serde(default)]` to `MapRecords.spatial`. The cardinal-version check in `Project::open` already requires `Some` for v2.
  - Probe destination versions through the same `Manifest`/`CardinalMap` types, or a `serde_json::Value` walk that handles both forms. As an alternative, drop the positional claim from `DATA-MODEL.md` and A11.
- **Regression test:** a fixture with a positional v1 manifest (4-field records) that opens, saves with a backup, and reopens equal to the named-form fixture. A positional v2 manifest that saves and normalizes to named form.

### M4 · Medium · Generated exterior walls block every marked stair until the author opens two edges

- **Location:** `src/navigation.rs:316-339` (generated walls depend only on whether a same-level neighbor exists).
- **Evidence:** I added `SetExteriorWalls(true)` to a valid flight from (0,0,0) to (1,0,4):
  - With nothing opened: `Blocked(GeneratedWall(edge x=1, level 0))`.
  - After `Open(A, East)`: `Blocked(GeneratedWall(edge x=1, level 4))`.
  - Only after also running `Open(B, West)` does it give `Stair`.

  No repo test or doc covers this interaction. The only stair tests run with exterior walls off, which is the `Default`.
- **Why it matters:** exterior-wall generation is the normal room-painting workflow (§5). A designer who marks a stair will see it blocked and must know to author openings at both elevations, including one on the upper cell's edge, which is not visibly "inside" the stair. The cause is reported, so nothing fails silently, but this is a discoverability trap and is untested.
- **Remedy:** suppress generated walls on edges crossed by a valid derived flight, using the edge at each endpoint's level. Alternatively, have `SetStairRun` require or insert explicit `Opening`s. If the current behavior is intended, document it in `ARCHITECTURE.md` and the audit register and add a test.
- **Regression test:** stair + exterior walls gives `Stair` (or the documented two-`Open` recipe gives `Stair`, and either opening alone stays blocked).

### M5 · Medium · Docs are inaccurate or stale against the implementation (AC 8)

- **Evidence:**
  - `docs/DESIGN-DECISIONS.md`, Dimensions row: "Native walls currently measure 0.12 m thick." The code (`metrics.rs:33`) and the AUDIT A05 row say 0.20 m.
  - `docs/DESIGN-DECISIONS.md`, Traversal row: "Native stair records currently establish a directed elevation change only." `SetStairRun` now derives physical flights.
  - `docs/ARCHITECTURE.md`, "Geometry, physical traversal and permission": "A flight requires a **cardinal neighbor** at a different level." `stair_flight` accepts any straight cardinal run. My probe shows (0,0,0)→(3,0,8), three cells apart, gives `Stair` with 8 treads that float across cells that have no floor.
  - `docs/ARCHITECTURE.md`: "Graph connectivity ignores geometry." An authored `Wall` removes the neighbor link (`navigation.rs:342`), and the same document says "walls block them". State precisely that only *physical* geometry (solids) is excluded, and that construction boundaries still shape links.
  - `docs/ROADMAP.md` P1: "Next, establish non-reuse of structural IDs … (A06)." AUDIT marks A06 as implemented.
  - `docs/DATA-MODEL.md`: the positional-input claim (see M3).
- **Why it matters:** AGENTS.md makes these documents the contract and evidence base for later agents. Stale numbers in the decision register will mislead later work on geometry.
- **Remedy:** correct each statement. In AUDIT A03, note that support under a multi-cell flight is not checked (treads float over empty cells).
- **Regression test:** not applicable. Recheck the docs during reinspection.

### L1 · Low · The reported obstruction is the first solid in insertion order, not the first contact along the path

- **Location:** `src/navigation.rs:174-181` (`find_map` over `solids`, which are ordered authored → generated → surfaces → treads).
- **Evidence:** a walk A(0,0,4)→B(1,0,4) with a custom slab at 2.25 m beginning 0.25 m ahead of A (contact at t≈0.125) and a generated lower wall at x=2 m (contact at t≈0.33) reports `Blocked(GeneratedWall(...))` (probe `adv_cause`).
- **Why it matters:** the cause is meant for diagnostics ("right obstruction cause"). When several obstructions exist, the user is pointed at a farther one, so after fixing it they are told about a second one.
- **Remedy:** return the slab-test entry parameter from `obstructs` and choose the minimum `enter`, breaking ties deterministically. Alternatively, report every obstruction.
- **Regression test:** the probe above, asserting `Surface(Custom(1))`.

### L2 · Low · Create-only backup depends on `fs::hard_link`

- **Location:** `src/storage.rs:134-136`.
- **Evidence (hypothesis, not executed):** filesystems without hard links (FAT/exFAT, some SMB/FUSE mounts) return `EPERM` or `ENOTSUP`. That makes `backup_before_migration` fail, so a v1 project there cannot be saved at all.
- **Remedy:** fall back to `OpenOptions::create_new(true)` + write + `sync_all` + directory sync, or use `renameat2(RENAME_NOREPLACE)` where it is available. Map "unsupported" to a clear error.
- **Regression test:** hard to automate portably. At minimum, unit-test the fallback path behind a seam.

### L3 · Low · A corrupt destination manifest blocks every save into that directory

- **Location:** `src/project.rs:80` (`serde_json::from_reader` in the version probe).
- **Evidence:** `save` over `{ not json` returns `BeforeReplace(InvalidData "key must be a string")`. Failing closed is defensible, but the user cannot repair a damaged project by saving the in-memory copy over it. The "existing migration backup differs" error also gives no recovery guidance.
- **Remedy:** offer an explicit "replace damaged manifest" path that first copies the bytes to a create-only `project.damaged-<n>.json`. Make the error messages name the file to inspect or move.

### L4 · Low · `examples/walk.rs` is not actually rustfmt-formatted

- **Location:** `examples/walk.rs:18-37`, seven lines over 100 columns, for example 135 at line 37.
- **Evidence:** `cargo fmt --check` passes only because rustfmt silently skips match arms it cannot fit. The commit message says rustfmt was applied.
- **Remedy:** split the long expressions so rustfmt can format the arms. Optionally add `error_on_line_overflow` in CI on nightly.

### L5 · Low · Several verified behaviors are not protected by repo tests

My scratch tests in this review covered the following, but the suite does not:

- descending and negative-direction stairs, stairs at extreme cells and levels;
- stair + exterior walls (M4);
- door on the lower vs. upper edge of a flight (lower blocks, upper is clear);
- a perpendicular exit from the foot of a stair being clear;
- horizontal grazing contact;
- the undo cap (50) with ID retirement;
- `u64::MAX` exhaustion through `Open`;
- None vs. `Some(0)` with an ID-0 floor;
- each malformed `spatial` payload: stair run on a portal, duplicate or missing stair run, odd or zero subdivisions, surface ID > last or = 0, inverted rectangle, invalid dimensions, unknown field, allocations below the IDs present;
- read-only directory, and a backup path that is a directory or a symlink;
- the exhaustive equivalence of `painted_continuation` with the old bend rule.

**Remedy:** port these cases into `tests/traversal.rs`, `tests/structural_history.rs`, `tests/project.rs` and `tests/workshop.mjs`. The equivalence check costs about 0.5 s in Node.

### S1 · Suggestion · Inconsistent within-transaction ID ordering

Nodes, boundaries and transitions accept fresh IDs in any order within a batch (`Claims`). Layout surfaces and anchors require strictly increasing IDs (`id ≤ last_*` is rejected immediately, `layout.rs:268,281`). Both policies are safe, but importers and future multi-object paste will see different rules. Pick one and document it.

### S2 · Suggestion · `CompiledMap::boundaries()` omits `Opening` records

`navigation.rs:304` keeps only boundaries that have blocks. A plan view or diagnostics consumer that wants to draw explicit openings, which A08 makes first-class, has to go back to the authored `Dungeon`. Consider keeping them with empty `blocks`.

### Observation (not a defect)

Saving a project that came from a v1 directory into a *different* directory holding a v2 manifest replaces it without a backup. This is standard Save-As overwrite semantics. Overwrite confirmation belongs to the future GUI. The backup policy correctly keys on the destination's contents.

## Checks performed (actual results)

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | exit 0. See L4 for the caveat. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | exit 0 |
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | 39 passed / 0 failed (lib 2, kernel 11, layout 4, movement_routes 1, project 7, storage 4, structural_history 4, traversal 6) |
| `cargo test --workspace --locked --offline --release` | 39 passed / 0 failed |
| `RUSTFLAGS="-D warnings" cargo check … --target wasm32-unknown-unknown` | exit 0 |
| `python3 editor/build.py && node tests/workshop.mjs && node tests/workshop-ui.mjs` | build ok; both suites `fail 0` |
| `walk cardinal 20 30 40` | 10→20→30→40, exit 0 |
| `walk archive 2 4 5 1` | 1→2 (Door 1)→4→5→1 (Portal), exit 0 |
| `walk archive 5` | "No connection from 1 to 5", **exit 1** as expected |
| `walk create <fresh>` then `walk project <dir> 2 2 4 5 1` | created (`project.json` mode 0600); route identical, exit 0 |
| Adversarial Rust probes (11 tests, scratch `tests/adversarial.rs`) | all passed; outputs quoted in the findings and AC table |
| Positional input probes (`adv_positional.rs`) | reproduced M3 |
| Obstruction-cause ordering probe (`adv_cause.rs`) | reproduced L1 |
| Performance and resource probes (`examples/adv_perf.rs`, release and debug) | reproduced M1 and M2 |
| Exhaustive Wasm equivalence of `painted_continuation` against the old JS rule | 524,288 cases, 0 mismatches |
| Code reading | Read `src/{dungeon,layout,metrics,navigation,records,project,storage,spatial,passage,workshop_abi,movement}.rs` in full. Diffed the old `lib.rs` against the new `passage.rs`/`workshop_abi.rs`: logic moved verbatim, validation order in `add` changed with no behavioral effect. |

## Checks not performed

- **Bend 2 proofs:** the toolchain is not installed, so no formal claims were checked. The change makes none.
- **Visual or GUI inspection:** this is a headless kernel change. The workshop painter change was verified only through headless handler tests and the exhaustive Wasm comparison, not in a browser.
- **Platforms:** no Windows or macOS runs, and no filesystems without hard links (L2 is a hypothesis).
- **Concurrency:** no race injection between the version probe and the rename in `Project::save` (a TOCTOU window under the documented single-writer assumption). I did not fuzz the JSON reader. `examples/history_cost.rs` and the A09 measurements were not re-run.

## Uncertainties

- M2 severity depends on the target map size and the recompile cadence of the future editor. Neither is specified yet.
- M4 may be intended behavior. If so, it reduces to a documentation and test task.
- Positional v1 files may never have existed outside review fixtures. The regression is real against the documented contract, but its real-world impact is probably small.

## Recoverable checkpoint

The review is against `3ed9832`, and the working tree was clean apart from this report. The scratch probes live outside the repo, in the session scratchpad (`copy/tests/adversarial.rs`, `adv_positional.rs`, `adv_cause.rs`, `copy/examples/adv_perf.rs` and `equiv.mjs`). They may be cleared. Their essential inputs are reproduced in the findings above so the cases can be rebuilt.
