# Evidence for #162: a door on a step counts from the higher tile

Rust 1.100.1, Linux x86-64, 2026-12-29. The tests that guard the rule are in [door_openings.rs](../../../../tests/door_openings.rs).

[doors_on_steps.rs](doors_on_steps.rs) makes a hall that goes up from 0.0 to 0.2 and then to 0.7. Both steps have a door painted on the lower tile, with walls beside it. The release editor walked the same [route](tour.json) through it with `--tour` before (`79ec069c`) and after (`b2d23157`), on a private headless Sway display at 1366×768.

| | Before | After |
| --- | --- | --- |
| The walk | [stops at the first door](walk-before.txt) | [goes through both doors](walk-after.txt) |
| Diagnostics | 4 blocked ways | no problems |
| Door from 0.0 to 0.2 | [picture](https://github.com/TrainerX493/BDRPG/blob/969ccad9c990e15a4cc77b7d51247826fdbd5cf5/branch-i162-door-height/before/1-door-between-0-and-0.2.png) | [picture](https://github.com/TrainerX493/BDRPG/blob/969ccad9c990e15a4cc77b7d51247826fdbd5cf5/branch-i162-door-height/after/1-door-between-0-and-0.2.png): the bar is thinner |
| Door from 0.2 to 0.7 | [picture](https://github.com/TrainerX493/BDRPG/blob/969ccad9c990e15a4cc77b7d51247826fdbd5cf5/branch-i162-door-height/before/2-door-between-0.2-and-0.7.png) | [picture](https://github.com/TrainerX493/BDRPG/blob/969ccad9c990e15a4cc77b7d51247826fdbd5cf5/branch-i162-door-height/after/2-door-between-0.2-and-0.7.png): no bar, two posts |
| After six moves | [picture](https://github.com/TrainerX493/BDRPG/blob/969ccad9c990e15a4cc77b7d51247826fdbd5cf5/branch-i162-door-height/before/3-after-six-moves.png): still at the first door | [picture](https://github.com/TrainerX493/BDRPG/blob/969ccad9c990e15a4cc77b7d51247826fdbd5cf5/branch-i162-door-height/after/3-after-six-moves.png): at the second door |

The two text files are the last line of each step of `trace.jsonl`, put into columns.

## Other records

- [compared.txt](compared.txt): the old kernel against the new one on generated maps, by the author and by reviewer R1.
- [broken.txt](broken.txt): each fault that was put into the code on purpose, and the tests that failed.
