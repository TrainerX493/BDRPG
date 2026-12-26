# A ramp never closes a step (#360)

Owner decision, 2026-12-25: a ramp never closes a step you could already walk. Ways beside ramps had kept the 250 mm limit from before [#288](https://github.com/TrainerX493/BDRPG/pull/288) raised steps to 0.7 Elevation. [#360](https://github.com/TrainerX493/BDRPG/pull/360) removes it. The rule is in [ARCHITECTURE](../ARCHITECTURE.md#geometry-physical-traversal-and-permission) and [DESIGN-DECISIONS](../DESIGN-DECISIONS.md) (#126).

| Round | Reviewed | Verdict |
| --- | --- | --- |
| R1 | `c5dc019` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/360#issuecomment-8060410163): three Low, three suggestions. All taken. The reviewer's own exact check agreed with the kernel on 135,000 random maps, and no way was newly blocked. |
| R2, Codex, source and evidence only | `78674f62` | [PASS WITH FOLLOW-UPS](https://github.com/TrainerX493/BDRPG/pull/360#issuecomment-8060689849): three Low on wording and kept evidence, one suggestion. All taken. |

**Fixed after R1:** a stronger test of the lift, which catches both faults that had got past the tests. A desktop test for the wall tops that now slope over an equal step beside a ramp. Texts that still described the old limit.

**A ramp can still close a way by contact.** For example, it can lift the player's head into a door frame painted on the lower floor.

**Evidence:** the [walks, probes and picture recipe](evidence/2026-12-25-i126-ramps-keep-steps-open/README.md). `tools/native-check.py` (paint, pan and zoom) didn't run, because the machine has no sway or grim. No editor input code changes.
