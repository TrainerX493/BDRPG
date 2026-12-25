# #97: the edges of Tile Spaces, before and after the fix

The game worked out the edge of a Tile Space as a number of subdivisions times the rounded size of one. With 30 subdivisions the edge at 2,000 mm came to 2000.0000000000002 mm, where a wall starts at 2000 mm. [Section 2 of the record](../../I97-PRODUCTION-CORRESPONDENCE.md#2-two-differences-from-the-contact-law) has the details.

**Before** is `master` at `a6ce8ce`, after #360 changed the ramps. The error was still there. **After** is `fa8de0f`. [Review R1](https://github.com/TrainerX493/BDRPG/pull/361#issuecomment-8066436569) had two of the new tests changed, but no game code. The results that rest on those two are with the changed tests: `every-side.patch` and [each place alone](#each-place-alone). From 2026-12-25, on a 4-core x86_64 Linux machine with Rust 1.100.1 and Bend 2.0.41.

## Results

| Check | Before | After |
| --- | --- | --- |
| The known difference on a step beside a wall | Fails: the wall blocks the step up | Passes, with the same pinned answer. `maps.txt` has not changed |
| [`every-side.patch`](every-side.patch): every case of two new tests, one with a wall and a roof on one edge and one with a step | 36 of the 96 with a wall and a roof fail, 8 of the 12 for the front of the step and 6 of the 8 for its route. Each of the three fails on all four sides | None fails |
| [`wider-maps.patch`](../2026-12-25-i97-correspondence/wider-maps.patch): 53,994 walks against the model | 26 differ: 24 name another solid, 2 refuse a clear step | None differ |
| The same maps: 54,451 answers about standing | None differ | None differ |
| [`finer-answers.patch`](finer-answers.patch): the 2,531 finer maps of the suite, with the model asked about each of them | Not run | None differ |

A standing body can't meet this error. It is narrower than its Tile Space, so it never reaches an edge.

**Which positions change.** [`positions.rs`](positions.rs) compiles 40,000 generated maps with ramps, steps, roofs, walls, doors and Custom Surfaces, and writes down every position, blocked floor and walk. 28,490 of them have a ramp.

| 20,000 maps each | Before against after |
| --- | --- |
| 2, 4, 8, 64, 1,024 or 32,768 subdivisions | The same, bit for bit |
| 6, 22, 30, 38, 66, 480, 1,002 or 4,560 | 4,993 maps have a position that moved, in its last digits. Of 397,118 walks, 186 name another solid and 32 are clear that were refused. None is newly refused. The blocked floors are the same |

The same probe compares the old and the new formula for each power of two up to 32,768, every width of a Tile Space from 1 to 100,000 mm and 40 corners, out to both ends of the map. All 60,000,000 positions are bit-identical.

**Both searches agree.** With [`one-search.patch`](../2026-12-25-i97-correspondence/one-search.patch) on top of the fix, every walk uses the exact search. All 40,000 maps then give the same two files, so ramps and the maps where both searches meet are covered too. Maps far enough out for the [faraway roof](../../../../verification/production-97/README.md#known-difference) are left out.

## Each place alone

Each place put back to the old rounding, alone, against all Rust tests of the root workspace. Without a change, 367 pass.

| Place | Revert | Tests that fail |
| --- | --- | --- |
| Floors, and Custom Surfaces that end on an edge | `edge-of-solids-rounded` in [breaks.json](breaks.json) | `a_wall_and_a_roof_on_one_tile_edge_tie_with_rounded_subdivisions`, `finer_subdivisions_change_no_answer` |
| The same, but only where the distance in millimeters times the subdivisions is 2^50 or more | `far-edges-rounded` | `a_wall_and_a_roof_on_one_tile_edge_tie_with_rounded_subdivisions` |
| Where a step rises | [route-rounded.patch](route-rounded.patch) | `authored_maps_match_the_first_contact_model`, `finer_subdivisions_change_no_answer`, `subdivisions_do_not_move_the_front_or_the_route_of_a_step` |
| The drawn front of a step, its place | `step-front-face-rounded` | `subdivisions_do_not_move_the_front_or_the_route_of_a_step` |
| The drawn front of a step, its two ends | `step-front-ends-rounded` | The same |

[breaks.txt](breaks.txt) has the four named here and the 34 [recorded breaks](../2026-12-25-i97-correspondence/breaks.json) of `navigation.rs` and `grade.rs`. Every one still fails a test. `custom-edge-inexact` and `half-mm-corners-rounded` are written anew in `breaks.json`, because the fix changed the line that they edit. `standing-without-ramp` and `blocked-still-moves` fail fewer tests than recorded. That is from #360: on `a6ce8ce` they fail 12 and 28.

## Rounded sizes that stay

- **Corners between two half millimeters.** No double holds them all, so `axis_mm` still multiplies by the rounded size there. A body and a wall are always on half millimeters, and the rounding is far smaller than the distance to the nearest one, except very far out. That is the faraway roof.
- **`Layout::subgrid_meters`.** It gives the size of one subdivision, not a position. Only tests call it.
- **The Map View** (`desktop/src/inspect.rs`) divides by the number of subdivisions, so an edge comes out whole.

Preview draws floors at whole Tile Spaces already. The fronts of steps now end exactly there too.

## Again

From the root of a disposable copy, with this folder in `$here`:

```sh
python3 -I $here/../2026-12-25-i97-correspondence/breaks.py $here/breaks.json results.txt
git apply $here/route-rounded.patch && cargo test --workspace --locked --offline --no-fail-fast; git checkout src

# in a copy of each revision, with tests/traversal.rs and tests/ordinary_elevation_routes.rs from this one
git apply $here/every-side.patch
cargo test --locked --test traversal a_wall_and_a_roof -- --nocapture
cargo test --locked --test ordinary_elevation_routes subdivisions_do_not -- --nocapture

# in a copy of each revision, then compare powers.txt and others.txt from target/tmp
cp $here/positions.rs tests/ && cargo test --release --locked --test positions -- --nocapture
python3 -I $here/compare.py before.txt after.txt

git apply $here/finer-answers.patch
cargo test --locked --test bend_models finer_maps_write -- --ignored
mkdir target/tmp/finer && split -C 10000 -a 3 target/tmp/finer.txt target/tmp/finer/
$BEND verification/production-97/contact.bend target/tmp/finer/* > target/tmp/finer-answers.txt
cargo test --locked --test bend_models finer_maps_check -- --ignored --nocapture
```

The [earlier folder](../2026-12-25-i97-correspondence/README.md#again) has the commands for `wider-maps.patch`. It needs `tests/bend_models.rs` as it is in `a6ce8ce`.
