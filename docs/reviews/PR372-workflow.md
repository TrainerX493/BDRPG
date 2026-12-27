# Workflow instructions · #368

| Round | Reviewed revision | Verdict |
|---|---|---|
| [Original source](https://github.com/TrainerX493/BDRPG/pull/372#issuecomment-8111007334) | `f8c803b9` | PASS |
| [Original judge](https://github.com/TrainerX493/BDRPG/pull/372#issuecomment-8111007579) | `f8c803b9`, responses `e84dc6d1` | Failed W02 and W11 |
| [R2](https://github.com/TrainerX493/BDRPG/pull/372#issuecomment-8113110992) | `3d141bce` | PASS WITH FOLLOW-UPS |
| [Revised judge](https://github.com/TrainerX493/BDRPG/pull/372#issuecomment-8114041257) | `3d141bce`, responses `130ba3f8` | PASS WITH FOLLOW-UPS |
| [R2b](https://github.com/TrainerX493/BDRPG/pull/372#issuecomment-8114113137) | `079d95ed` | PASS WITH FOLLOW-UPS |

The first source review clarified capture protection, setup exports and preflight links. The [first comparison](../development/evals/workflow-v2-368/results.md) still failed. The revised instructions put branch ownership, browser evidence limits and required records beside the relevant tasks. The [revised comparison](../development/evals/workflow-v2-368/revised/README.md) passed all gates. Both W07 answers omitted the window size and UI scale already required by the evidence guide. All scores stand.

`5b864b9a` identifies who chose a demo option (R2-L1) and permits read-only inspection within the review brief (R2-L2). The matched results apply to the earlier freeze. R2b confirmed both corrections and the recorded scores.

`da7852d3` keeps the base revision and fixture conditional on the demo ticket (R2b-L1). The W11 ticket requires both. Ordinary demos still record the selection and who made it. Capture requirements remain separate.

The instruction checkpoint is `da7852d3`. See [#372](https://github.com/TrainerX493/BDRPG/pull/372) for the separate Second Lead verdict on the final correction and exact PR head. No findings were deferred.
