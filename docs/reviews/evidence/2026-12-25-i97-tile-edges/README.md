# #97: the edges of Tile Spaces, before and after the fix

The game worked out the edge of a Tile Space as a number of subdivisions times the rounded size of one. With 30 subdivisions the edge at 2,000 mm came to 2000.0000000000002 mm, where a wall starts at 2000 mm. [Section 2 of the record](../../I97-PRODUCTION-CORRESPONDENCE.md#2-two-differences-from-the-contact-law) has the details.

**Before** is `master` at `a6ce8ce`, after #360 changed the ramps. The error was still there. **After** is `fa8de0f`. [Review R1](https://github.com/TrainerX493/BDRPG/pull/361#issuecomment-8066436569) had two of the new tests changed, but no game code. The results that rest on those two are with the changed tests: `every-side.patch` and [each place alone](#each-place-alone). After [review R2](https://github.com/TrainerX493/BDRPG/pull/361#issuecomment-8067116427) the results under *Which positions change*, *Both searches agree* and *Each place alone* were made again, from fresh copies, and came out the same. From 2026-12-25, on a 4-core x86_64 Linux machine with Rust 1.100.1 and Bend 2.0.41.

## Results

| Check | Before | After |
| --- | --- | --- |
| The known difference on a step beside a wall | Fails: the wall blocks the step up | Passes, with the same pinned answer. `maps.txt` has not changed |
| [`every-side.patch`](every-side.patch): every case of two new tests, one with a wall and a roof on one edge and one with a step | 36 of the 96 with a wall and a roof fail, 8 of the 12 for the front of the step and 6 of the 8 for its route. Each of the three fails on all four sides | None fails |
| [`wider-maps.patch`](../2026-12-25-i97-correspondence/wider-maps.patch): 53,994 walks against the model | 26 differ: 24 name another solid, 2 refuse a clear step | None differ |
| The same maps: 54,451 answers about standing | None differ | None differ |
| [`finer-answers.patch`](finer-answers.patch): the 2,531 finer maps of the suite, with the model asked about each of them | Not run | None differ |

A standing body can't meet this error. It is narrower than its Tile Space, so it never reaches an edge.

**The finer maps are counted.** The suite's test `finer_subdivisions_change_no_answer` now expects 1,273 maps with 15 times as many subdivisions and 1,258 with 19 times. Until review R2 it had no count, and it passed even with every map left out. Three changes to the test's own filter, `Map::finer`, each alone:

| `Map::finer` leaves out | Maps compared, 15 and 19 times | Without the count | With it |
| --- | --- | --- | --- |
| Every map | 0 and 0 | Passes | Fails |
| Every map with 19 times as many | 1,273 and 0 | Passes | Fails |
| Maps from a quarter of the distance on | 1,072 and 987 | Passes | Fails |

**Which positions change.** [`positions.rs`](positions.rs) compiles 40,000 generated maps with steps, roofs, walls, doors and Custom Surfaces, 28,490 of them with ramps too. It writes one line for each map:

- **A fingerprint of its positions.** The bits of every position that the compiled map gives out, folded into one number of 64 bits: walls, parts of doors, ramps, flat parts of floors at a ramp, fronts of steps, places to stand and routes. The positions themselves aren't kept.
- **Its blocked floors,** with what blocks each.
- **Its walks,** by ID, with the answer to each.

So a file can show that a map's positions changed, but not which ones or how far. Two equal fingerprints aren't a proof of equal positions, though a match by accident is very unlikely. The edges of floors and Custom Surfaces in the search aren't in the fingerprint, because the compiled map doesn't give them out. They show only in what they block.

[`compare.py`](compare.py) compares two such files. It stops if a map doesn't have the same walks in both.

| 20,000 maps each, with | Fingerprints | Blocked floors | Answers to 397,118 walks |
| --- | --- | --- | --- |
| Powers of two: 2, 4, 8, 64, 1,024 or 32,768 subdivisions (`powers.txt`) | The same | The same | The same |
| Other numbers: 6, 22, 30, 38, 66, 480, 1,002 or 4,560 (`others.txt`) | Another one for 4,993 maps | The same | 186 name another solid, and 32 are clear that were refused. None is newly refused |

Both sets come from the same random numbers. Only the subdivisions and what depends on them differ, so both have the same walks.

**With a power of two, no edge moves.** That rests on the formula, not on the fingerprints. At an edge the old one is exact as well, because a double holds both the size of a subdivision and the edge. For corners inside a Tile Space the rule hasn't changed. The same probe compares both formulas for each power of two up to 32,768, every width of a Tile Space from 1 to 100,000 mm and 40 corners, out to both ends of the map. All 60,000,000 positions are bit-identical.

**Both searches agree.** With [`one-search.patch`](../2026-12-25-i97-correspondence/one-search.patch) on top of the fix, every walk uses the exact search. The blocked floors and the answer to every walk are then the same as with the fix alone, on all 40,000 maps. That covers ramps and the maps where both searches meet too. Maps far enough out for the [faraway roof](../../../../verification/production-97/README.md#known-difference) are left out.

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
# the 38 rows of breaks.txt: first the six in this folder's breaks.json, then the 32 others from
# the earlier folder's. breaks.py skips a name that results.txt has already. 10 minutes
old=$here/../2026-12-25-i97-correspondence
python3 -I $old/breaks.py $here/breaks.json results.txt
python3 -I $old/breaks.py $old/breaks.json results.txt $(cut -d' ' -f1 $here/breaks.txt)
diff results.txt $here/breaks.txt

git apply $here/route-rounded.patch && cargo test --workspace --locked --offline --no-fail-fast; git checkout src

# the test must fail when no finer map is left
sed -i 's/all(fine)/all(|c| fine(c) \&\& false)/' tests/bend_models.rs
cargo test --locked --test bend_models finer_subdivisions; git checkout tests

# in a copy of each revision, with tests/traversal.rs and tests/ordinary_elevation_routes.rs from this one
git apply $here/every-side.patch
cargo test --locked --test traversal a_wall_and_a_roof -- --nocapture
cargo test --locked --test ordinary_elevation_routes subdivisions_do_not -- --nocapture

# in a copy of each revision, $before and $after, and in one of the fix with one-search.patch
cp $here/positions.rs tests/ && cargo test --release --locked --test positions -- --nocapture
# then, for the two revisions
python3 -I $here/compare.py $before/target/tmp/powers.txt $after/target/tmp/powers.txt
python3 -I $here/compare.py $before/target/tmp/others.txt $after/target/tmp/others.txt

git apply $here/finer-answers.patch
cargo test --locked --test bend_models finer_maps_write -- --ignored
mkdir target/tmp/finer && split -C 10000 -a 3 target/tmp/finer.txt target/tmp/finer/
$BEND verification/production-97/contact.bend target/tmp/finer/* > target/tmp/finer-answers.txt
cargo test --locked --test bend_models finer_maps_check -- --ignored --nocapture
```

The [earlier folder](../2026-12-25-i97-correspondence/README.md#again) has the commands for `wider-maps.patch`. It needs `tests/bend_models.rs` as it is in `a6ce8ce`.
