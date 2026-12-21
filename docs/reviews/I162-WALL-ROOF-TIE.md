# #162: Equal Wall and roof entry on an ordinary Walk

Independent review: **PASS** on base
`23de96d0f042b6e86dc97be64cf10aa05420d73e` and exact R1b source tree
`0a785b6738062d7da362ba1419a9da0fd0c1d0b4`.

The [unit test](../../src/navigation/flat_support_trace.rs) adds one
ordinary full-tile roof at `(1, 0, 4)` to the
[W600 fixture](../../tests/common/w600.rs). There is no CustomSurface or
Smooth grade. On the outbound Walk from (1,000, 0, 1,000) to
(3,000, 0, 1,000) mm, both East's south Wall and the roof begin at
x = 2,000 mm. The 750 mm body half-width puts both entry thresholds at
foot x = 1,250 mm: **250 mm along attempted leg 0**, exactly 0.125.

The ordinary indexed sweep records two distinct successful contacts:
the authored Wall at slot 0 and the ordinary roof, Tile Space #3, at
slot 3. Every visit to either source must give the same entry fraction;
the test does not depend on bucket order or the number of visits. The
Wall wins. The stored traversal and the actual Preview return that same
Wall as the cause of refusal. Preview retains West on the same compiled
map and commits zero movement. The 250 mm is a contact distance, not
distance travelled.

## Exact executions

The author and a fresh independent reviewer each ran the same exact
Rust selections with pinned Rust and Cargo 1.100.1, offline and locked.
Each command selected one test and filtered out 37. The three selectors
in `navigation::flat_support_trace` were:

- `ordinary_wall_wins_equal_roof_entry_on_the_compiled_walk`
- `w600_compiled_outbound_contact_matches_the_locked_case`
- `sends_indexed_flat_floor_slots_to_each_directed_walk`

| Tree and selection | Author | Independent |
| --- | --- | --- |
| R1b, Wall/roof tie | 1 passed | 1 passed |
| R1b, retained W600 | 1 passed | 1 passed |
| R1b, retained indexed candidates | 1 passed | 1 passed |
| Disposable D3, Wall/roof tie | 1 intended failure | 1 intended failure |

D3 tree `0a199ee19b75439187c8df782a19c769a54c7d9b` reverses only the
equal-entry slot preference. The roof wins at 0.125. The stored
traversal and Preview report the roof, but the Walk is still refused
and West is still retained on the same map. Both runs reach the final
`equal-entry Wall priority` assertion and report roof slot 3 instead
of Wall slot 0. The control is not part of the candidate.

Receipt SHA-256 pins:

- Author: `8b5b49e545714ba733ad1ad6f60eae5a60eb5ed79747062201840feb1011b0ec`
- Independent: `2a0056a3087a9315055cfae8198f996da65e4b80febe55686120dba2aee12d57`

The [owner-approved #95 statement](https://github.com/TrainerX493/BDRPG/issues/95#issuecomment-7711508809)
and [#109 proof](https://github.com/TrainerX493/BDRPG/pull/109) concern
first contact on an ordered list of supplied integer solids. They do
not prove how Rust compiles an authored map. In this fixture only, the
Wall's Rust slot 0 corresponds to original model rank 0.
[#268](I162-W600-PRODUCTION-CONTACT.md) had one hitting Wall, not a tie.
Neither the
[historic fractional wall/slab tie](evidence/2026-12-14-i95-contact/kernel/first.txt)
nor [#99](https://github.com/TrainerX493/BDRPG/issues/99) was replayed
or repaired. This is one local Rust observation, not a Bend replay,
hosted CI, or a general guarantee. #162 remains open.
