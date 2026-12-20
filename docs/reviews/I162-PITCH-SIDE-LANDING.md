# #162: side landing at a change in Smooth pitch

One synthetic map has 2,000 mm square cells and a 500 mm square body. The
authored eastward line is toe #11 at (0,0), 0 mm; turn #27 at (1,0), 150 mm;
and crest #43 at (2,0), 250 mm. Smooth is set on #11 and #27. The side landing
#61 at (1,1) is flat at 150 mm. The two pitches are independently derived as
75 and 50 mm per metre. The uphill edge of the standing footprint is 250 mm
ahead of its center, giving support at 18.75 mm on #11 and 162.5 mm on #27.
Lateral support holds until the trailing footprint clears z = 2,000 mm at
center z = 2,250 mm, then drops 12.5 mm to the flat landing.

The test compares these public route points in authored millimetres
(x, foot height, z), allowing only the representation error of converting
the public metre readback:

| Exact directed Neighbor / Walk | Ordered public route points (mm) | Actual committed tile and independent standing check |
| --- | --- | --- |
| #11 → #27 | (1000, 18.75, 1000) → (2750, 150, 1000) → (3000, 162.5, 1000) | #27; (3000, 162.5, 1000), standable |
| #27 → #61 | (3000, 162.5, 1000) → (3000, 162.5, 2250) → (3000, 150, 2250) → (3000, 150, 3000) | #61; (3000, 150, 3000), standable |
| #61 → #27 | The preceding four points in reverse order | #27; (3000, 162.5, 1000), standable |
| #27 → #43 | (3000, 162.5, 1000) → (4750, 250, 1000) → (5000, 250, 1000) | #43; (5000, 250, 1000), standable |

All four Walks use the same Preview, starting from standable #11. The test
also checks two distinct eastward Smooth runs and that #61 remains
unprofiled. [#111’s original kernel evidence](evidence/2026-12-14-graded-floors/corrections/plane/extra_cases.rs)
checked a straight pitch change and uniform-pitch side steps separately;
this test combines a pitch change, side detour, return and onward Walk.

The author ran the single [focused test](../../tests/graded_pitch_landing.rs)
with Rust 1.100.1, locked/offline, and it passed **1/1** on base
`d6e1e2565446568661044a6c200a24202293c768` and staged tree
`1b5ac2e0f5da3b12ffc2dc05a26d040ef32af712`. Author log SHA-256:
`9ca065bc24411570184d30ceb2ae93dd4d3621c6082ed5c6e22c0eab81470683`.
The test blob is unchanged on the later documentation-only base, but the
refresh was not a rerun. This records one finite game-kernel fixture, not
general slope behavior, internal sweep arguments, editor or visual
behavior, or a formal proof.

### Downhill continuation

A follow-up extends that same Preview from #43 back through #27 to #11. Both directed Walks must commit, reverse the authored support paths, and finish at independently standable heights of 162.5 mm and 18.75 mm, respectively. The independent positive check of this exact test function passed within an inadvertently broader ordinary kernel run, not an isolated focused run. A later focused wrong-anchor control under the corrected guard failed at the intended route-point assertion. This is finite Rust kernel evidence only, not a production behavior change, native editor check, or proof. On base `b4a62ceaff98de64d51516581978089280680843`, the author and a fresh independent reviewer each ran only `a_pitch_change_keeps_supported_arrival_through_a_side_landing_round_trip` and passed 1/1.
