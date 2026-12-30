# A door on a step counts from the higher tile · #162

| Review | Revision | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/401#issuecomment-8203779460) | `0ee66296` | PASS WITH FOLLOW-UPS |
| [Second Lead](https://github.com/TrainerX493/BDRPG/pull/401#issuecomment-8204225660), source only | `9f8ee797` | PASS WITH FOLLOW-UPS |

R1 compared the old kernel with the new one on 1.6 million generated maps, with its own statement of the rule: 742,016 ways opened and none closed. It had four Low findings and a suggestion.

| Finding | What was done |
|---|---|
| R1-1: beside a ramp, a door's sloped top depended on the elevation where it exactly met the opening | Fixed with the slack that the same file already uses, and tested at 61 elevations |
| R1-2: ramps around a corner can also shut a door on a plain step, not only one between level tiles | The register and the PR now say so, and the test has steps of 0.2 and 0.7. It was so before this change |
| R1-3: no test guarded the order of generated walls and floors in the exact search | Added. The order hasn't changed |
| R1-4: the PR linked its evidence by branch name | It links a commit now |
| R1-5 (suggestion): 400,000 km from the middle, one built map closes a way | Left as it is. That is the [known rounding difference](../../verification/production-97/README.md#known-difference), and the new answer is the right one |

The Second Lead had three Low findings, all about wording, and they are fixed. The register and the test now claim only that a frame is never in the way where it wasn't before (that leaves room for R1-5). The [production-97 page](../../verification/production-97/README.md) says that its native run used the older `maps.txt`. [UI.md](../UI.md) says that a new wall height can add or remove a bar. The records it asked for are with the evidence.

Low fixes need no second look. The [evidence](evidence/2026-12-29-i162-door-height/README.md) has the same walk before and after.
