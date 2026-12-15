# Second integrated candidate

Public review round: **R1b**. In the [plane controls](../corrections/plane/README.md), **R2** means the second geometry candidate, not an independent verdict.

- The [first contact fixes](../corrections/kernel/README.md) on the old shape are kept separately. For the final shape, use [the new numerical controls](../corrections/plane/README.md), the [support and camera checks](../corrections/camera.md) and the [scene checks](../corrections/scene.md).
- The [first-click and storage corrections](../corrections/README.md) include direct-entry replay and the protected project header.
- The [first integrated run](../corrections/host-lint.md) stopped at a misplaced test module. After the module moved to EOF, host and Wasm Clippy passed, but the default debug suite stopped because a test called **3** an unsupported future version. A recognized v3 header now returns a protective refusal, not the previous “unreadable” classification. At `b8a474cdf9f19573587e54a246f96527f400d4f3`, only three digits changed in `tests/project.rs` (119, 722 and 725): use 4 as the still-unsupported version, including its expected error. Existing malformed-v3 controls remain separate.
- [Integrated gate](worker-gates.txt): `b8a474cdf9f19573587e54a246f96527f400d4f3`, tree `19919823a18860db8ceb5cfa33133cda61848115` on master `a553bb85`. The corrected run includes both build profiles, the Workshop and the standard desktop input and folder-picker checks. No new formal guarantee follows from this evidence.

## Independent checks on this candidate

- **Kernel:** in an empty scratch area make a detached checkout named `review-grade-r1b-kernel` at `b8a474cdf9f19573587e54a246f96527f400d4f3`. Copy [this small probe](kernel/) to a sibling directory. Run `cargo run --locked --offline --release --quiet` from that copy with the pinned toolchain. See [the original output](kernel/result.txt) and the [verdict](https://github.com/TrainerX493/BDRPG/pull/111#issuecomment-7717277784). Deliberate mismatches do not change the exit status. The reference measures both the pre-existing ordinary check and the new seam disagreement. Timings are observations on one machine, not an acceptance claim.
- **Storage:** [independent procedure](storage/README.md) for a synthetic source, exact format and path limits, first publication and failure handling.
- **Editor:** [native replay](ui/README.txt). The input cases demonstrate the failing drafts. [The data-only check](ui/compare.py) compares the two 64-frame streams without launching an editor. It is not a second feature build. The other trace controls cover starts, turns, reverse motion, side entry and a lower wall that obstructs or clears the upper route.
- **Hosted runs:** [checkout and job record](hosted-failure.json) reports the actual workspace successes and editor failures on the branch and trial tree. These are not passes on a corrected revision. The [review index](../../../GradedFloors.md) links to each verdict.

In a scratch copy of `ui/`, place the [18 original UI-2 captures](https://github.com/TrainerX493/BDRPG/tree/9cd3ec06b4815c4616c8fa468f91f7f4886279ab/pr-111/r1b-ui-original) directly in `input/` beside `project.json`. Run `sha256sum -c SHA256SUMS` there from the `ui/` root to check all 35 items. Keep the original files separate from the later corrected captures.
