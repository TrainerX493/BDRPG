# #162 / #99: Exact touch at an authored CustomSurface

[Issue #99](https://github.com/TrainerX493/BDRPG/issues/99) ·
[Verification scope #162](https://github.com/TrainerX493/BDRPG/issues/162)

## Independent geometry

On 2,880 mm flat cells, B's 960 mm wide body reaches
`1,440 + 480 = 1,920` mm from B's west face. An authored slab at
whole level 1 has its near face at `index × 2,880 / 66` mm. Its
height is 250 mm, within the standing body, so the horizontal gap
decides whether this fixture fits.

| Near index | Exact gap | Expected on the game kernel |
|---|---:|---|
| 43 | −480/11 mm | Named custom slab blocks before permission; player stays at A. B cannot stand. |
| 44 | 0 | A → B, both B standing checks, and B → A on the same player succeed. |
| 45 | +480/11 mm | Same success, with real clearance. |

The successful round trips require exactly one matching in-game permit
call per leg. The B checks use both direct standing and a copy with B as
its authored Start.

## Baseline red, then bounded correction

On master `a9bda34bf44793d6d18e9b0f01947b0008a25451`, the test-only
baseline tree `c43c00bceec637363bccc02783a6bb22d6eb488d` ran one
selected test. At the original placement, 43 and 45 matched; exact
touch at 44 did not. The player reached B, but both standing checks and
the actual return reported Custom Surface #1, leaving the player at B
without a second permit call. The source-derived rounding analysis was
not an instrumented bounds trace.

The narrow correction restores exact integer or half-millimetre X/Z
coordinates only for **off-cell** authored CustomSurface corners
that are exactly on that lattice. Aligned corners and off-half
coordinates keep their existing floating representation. There is no
epsilon, change to authored records, IDs or height math, or
new link or permission behavior.

Ordinary standing and Walk use the same corrected inputs. A built
legacy Stair reuses the ordinary collision index if the expanded
inputs agree; otherwise its transient view restores the original
raw solid inputs in the original slots before deduplication. If the
precise scene's pre-seam standing inputs differ, the old view also
reconstructs the Stair landing fallback. The precise scene, old
flight route, first-hit policy and permission checks are unchanged.

The original red was a behavior result. A separate implementation R1
attempt stopped at Rust type inference before tests ran; the R2 diff
adds only explicit array types to that code and test helper.

## Exact R2 Rust verification

Code/test tree `1a0050c79b0e80a7b2c0de711f20fea4d196584b`, checked
with Rust and Cargo 1.100.1, offline and locked. The author and a fresh
independent reviewer ran the same three integration programs and then
the same one retained library selector.

| Selection | Author | Independent |
|---|---:|---:|
| `traversal` | 35 passed | 35 passed |
| `graded_seams` | 5 passed | 5 passed |
| `graded_contacts` | 8 passed | 8 passed |
| `navigation::flat_support_trace::ordinary_wall_wins_equal_roof_entry_on_the_compiled_walk` | 1 passed | 1 passed |

The traversal test compares all three faces at the original placement,
two cells east, with X/Z swapped, and at distant B.x = 1,500,000,000.
Other tests keep the earlier overhead Floor as first hit when an
identical aligned CustomSurface is present, keep a real legacy Stair's
first hit while the ordinary Walk clears, and retain the graded
promotion, stop, direction, and first-contact checks. The seam fixture
keeps a real `1/65,534` mm gap that the ordinary float path sees as
`1/4,096` mm overlap. It preserves an exact/ordinary disagreement
without keeping the repaired exact-touch artifact.

Raw log SHA-256 pins:

- Baseline red: `f17abfa7f5a23984e1110c2059e0d221ac47399cd7c3da4ae765740002a6723c`
- Author grouped: `985de66da085bb825c9c5dcbebfb564d039d1051274e166a0d82a50bb68230a7`
- Author retained tie: `7fda18dd88bd49974401e0877b76bae7fdaa96c091f2683cd4ca4ea2a3af03e9`
- Independent grouped: `04b33b12f79971c1483fcffd4cc924cd386780c1e4dc4683efd2dacc8c222452`
- Independent retained tie: `2825124bf1bbbf0dff5d93ce634d69533cf58fe3b534f596fc8d07c2272ce800`
- Independent seal: `2fd78db9f8a2c0d8592d9067ec3a38891e12d0da422ebc7c4921f78d4c398b7f`

Both independent Cargo selections and their isolated scope exited
successfully. A separate outer bookkeeping step failed after the
scope exited; scope shutdown and both lock releases were then
verified without rerunning either selection.

This is finite Rust game-kernel evidence. It does not make arbitrary
sub-ULP custom coordinates exact, establish a general geometry law or
Rust/Bend correspondence, or provide Desktop/editor or hosted CI
results.
