# #162/#286: Mixed ordinary ramp and Step contact

| Round | Reviewed source tree | Verdict | Review |
| --- | --- | --- | --- |
| R1 static | `ce5f70a916ee5ca0ba614e8f5f17577e8c5de4f4` | PASS WITH FOLLOW-UPS | [Report](https://github.com/TrainerX493/BDRPG/pull/293#issuecomment-7937993044) |
| R1b static and independent execution | `b8bee4e6652e5c12ed97a034609a3a1d3cf492e0` | PASS | [Report](https://github.com/TrainerX493/BDRPG/pull/293#issuecomment-7937993044) |

The one Low recommendation was applied before execution: check the 2,500 mm case with both obstacles present, where the earlier roof wins outbound and the earlier Wall wins on return. No outstanding findings. The exact reviewed test remains byte-identical in the summary commit.

Author formatting, focused type check, and Clippy passed. The author and independent reviewer each passed all three tests (eight fixed cases) with Rust 1.100.1. The three independently compiled controls rejected their intended traversal assertion, distinguishing exact tangency, equal-entry ranking, and earlier obstruction over insertion order. The initial rank-first control stopped at a compiler diagnostic; only its separately pinned corrected run counts. [Immutable evidence and exact receipts](https://github.com/TrainerX493/BDRPG/tree/4648499307bd507f711acd114b4c37e6f0dad0a5/branch-codex-162-mixed-profiled-walk).

This is a fixed ordinary typed Rust movement result. It does not measure contact coordinates, run native UI, change or prove a Bend law, or retire Stair. #162 and #286 stay open. Final hosted checks are recorded on [PR #293](https://github.com/TrainerX493/BDRPG/pull/293).
