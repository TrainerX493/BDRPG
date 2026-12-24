# Walking and running in Preview

[PR #353](https://github.com/TrainerX493/BDRPG/pull/353) covers [movement controls](https://github.com/TrainerX493/BDRPG/issues/130) and [running in every direction](https://github.com/TrainerX493/BDRPG/issues/119).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1, GPT-6.3 Astra on high](https://github.com/TrainerX493/BDRPG/pull/353#issuecomment-8025481307) | [`0d462920`](https://github.com/TrainerX493/BDRPG/commit/0d462920b5053db55ffbe7ddd11699aa0c338819) | PASS |

The reviewer found no defects. No corrections, deferrals or reinspections remain. The checkpoint is `checkpoint/preview-movement-130-119`.

The [native checks and recordings](evidence/2026-12-24-pr353-preview/README.md) cover Linux on private Sway at two scales. Tests cover denied traversal. We did not check other platforms, keyboard layouts, the light theme or the owner's desktop.
