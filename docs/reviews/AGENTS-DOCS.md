# Agent docs cleanup

The pull request [#232](https://github.com/TrainerX493/BDRPG/pull/232) rewrites AGENTS.md, trims the docs it points to, retires the audit register and the 12-06 manager handoff, and removes owner stops the owner approved dropping on 2026-12-19. Moved and new work is in [#229](https://github.com/TrainerX493/BDRPG/issues/229), [#230](https://github.com/TrainerX493/BDRPG/issues/230), [#231](https://github.com/TrainerX493/BDRPG/issues/231) and [#233](https://github.com/TrainerX493/BDRPG/issues/233). All reviews were GPT-6.3 Astra in Codex at xhigh.

| Review | Candidate | Result |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/232#issuecomment-7873058104) | d0086ea | Changes required: the cleanup script could delete a `review-*` worktree (H1), branch deletion had no open-PR safeguard (H2), and six Medium and four Low findings on the scale check, Bend signing scope, review scope, the audit skill, owner-only evidence and the stacked-flight cost sentence. |
| [R1b](https://github.com/TrainerX493/BDRPG/pull/232#issuecomment-7873159611) | 680eca1 | Changes required: branch checks could still pass unpublished work (H1), the merge rule ignored the review verdict (M1), and the evidence guide described a private repository (M2). |
| [R1c](https://github.com/TrainerX493/BDRPG/pull/232#issuecomment-7873295530) | d9cc3a1 | Changes required: a manual `git worktree remove` could erase `.evidence/` and unreachable commits (H1), the remote delete could race a push (M1), and retargeting a dependent PR could carry abandoned changes (M2). |
| [R1d](https://github.com/TrainerX493/BDRPG/pull/232#issuecomment-7873408947) | 5508f80 | Changes required: the leased delete could remove a same-named tag (H1), could act on another repository's branch (M1), and the shared-head recovery didn't reopen PRs (M2). |
| [R1e](https://github.com/TrainerX493/BDRPG/pull/232#issuecomment-7873494714) | fc380dc | Pass with follow-ups, after merging master at c23d93a (#208). One Low: say that automatic deletion covers this repository's branches, not forks'. |

Fixes: worktrees live under `~/.cache/bdrpg/worktrees/`; local worktrees and branches are left to `tools/clean-scratch.sh`; a closed PR's branch is deleted only with a fully qualified leased push to this repository; one branch per PR; merging needs a passing verdict; the repository is public. R1e-L1 is fixed in the commit that adds this summary, without another round.

Deferred: the script defects R1 and R1c exposed are [#231](https://github.com/TrainerX493/BDRPG/issues/231) and [#233](https://github.com/TrainerX493/BDRPG/issues/233). Nothing else is deferred or awaiting reinspection.

Checkpoint: `checkpoint/agent-docs-cleanup`.
