# Ramps that wind around one corner · #162

| Review | Revision | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/448#issuecomment-8269835356) | `7a7dcdd9` | PASS WITH FOLLOW-UPS |

R1 compared the old kernel with the new one on 420,000 generated maps. All 340,037 without a full turn of ramps are the same in every shape, route and stand. A separate set of 45,791 random maps with a full turn has 1,183,900 ways. There, ways that ramps shut although steps leave them open fell from 103,153 to 18,443, and 453 ways that were open are shut. R1 also compared 624,260 walks with the drawn floors and took 169,272 samples of the gaps between the two floors of a ramp, 5,244 of them in doorways. Each sampled gap is closed exactly once.

| Finding | What was done |
|---|---|
| M1 (Medium): no page said which case stays shut | The register and UI.md do: a Step with exactly three ramps right above it, at even rises of 0.24 to 0.31 and default dimensions |
| L1: 453 ways that were open in those maps are shut now. At default sizes that takes rises of 0.24 to 0.26 | Left as it is, and named in the PR. Of the even spirals tested (5, 6, 7, 9 or 13 floors, rises of 0.24 to 0.40), none that was open from end to end is shut |
| L2: Preview worked out both sides of every ramp for each picture, with about 5 ms for 12,420 ramps | It stops early where a ramp's two floors agree |
| L3: two mistakes in the drawing passed the tests | The test also numbers the floors from the top and has a door on a ramp. Both mistakes fail it now |
| L4: UI.md called the teal face small | It says as high as a step |
| S1 (suggestion): no recorded map of the signed laws has a full turn | For the law about stacked floors |

Opening the case of M1 too takes another rule: count the floor that an open way leads on to at each end of the ramps. It changes more maps, and the owner chose on 2027-01-01 to leave this case shut. It is a known limit.
