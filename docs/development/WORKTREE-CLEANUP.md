# Worktree and scratch cleanup

Read this when inspecting or retiring caches, worktrees or closed PR branches. Follow [WORKFLOW § Checkpoints](WORKFLOW.md#checkpoints); never delete protected refs or unique evidence.

## Scratch cleanup

`tools/clean-scratch.sh` lists BDRPG review and probe scratch with sizes and removes it only with `--apply` (`--help` lists the options). It looks only at this repository's session scratchpads under `/tmp/claude-$UID/` and at `review-*` and `probe-*` directories in `~/.cache/bdrpg/`, skips anything changed in the last 24 hours, and never deletes tags. It skips any session scratchpad or `review-*` or `probe-*` directory that is or holds a registered worktree, or has a `.git` file at most three levels below it (a worktree moved there by hand; `git worktree repair` reconnects one), and stops without removing anything if git can't list the worktrees. Worktrees still belong under `~/.cache/bdrpg/worktrees/`, not under those names. It also lists linked worktrees whose HEAD and reflog name only commits that are on `master` or reachable from the head of a merged or closed PR. It removes those only with `--worktrees --apply`, and keeps any that are locked, recently used, dirty, holding captures in `.evidence/`, holding another worktree or clone, in the middle of a rebase, merge or bisect, or holding `refs/worktree/` refs or files marked `assume-unchanged` or `skip-worktree`. Every other ignored file, such as build output or anything in `/lead/`, goes with the worktree, so keep nothing there that exists nowhere else. A worktree without commits of its own, such as a reviewer's, is listed as unused and never removed. With each worktree it removes, it deletes the local branch that was checked out there if the same rule holds for the branch and its reflog; it never deletes `master`, `z-stack-evidence` or any other branch.

PRs are squash-merged, so their commits never reach `master`. When a worktree has commits that aren't there, the script asks GitHub (`gh`, signed in) which PRs are merged or closed and fetches the PR heads into `refs/remotes/origin/pr/`, also when it only lists. If either fails, it says so and only commits on `master` count. An amend, rebase or reset leaves the old commits in the reflog, so a worktree with one that was never pushed to its PR is kept while any reflog entry names it.

Nothing runs it automatically. Claude Code fires its `SessionEnd` hook whenever its process exits, and T3 Code resumes the same session, with the same scratchpad, in a new process, so a session-end hook would delete a live conversation's scratchpad.

## Generated targets

[Generated-target retirement](GENERATED-CLEANUP.md) is a separate opt-in, report-only prototype for exact newly registered Cargo targets. It does not change the manual scratch/worktree procedure, enable live removal or treat a process exit or age as handback.

## Closed PR branches

- **PRs closed without merging.** Delete the head branch only when it belongs to this repository (`gh pr view <n> -R TrainerX493/BDRPG --json headRepositoryOwner --jq .headRepositoryOwner.login` prints `TrainerX493`) and no open PR uses it as its base (`gh pr list -R TrainerX493/BDRPG --state open --base <branch>` is empty). Name every ref in full, so the push fails if the branch moved or is gone and can never touch a tag: `git push --force-with-lease="refs/heads/<branch>:<PR head>" git@github.com:TrainerX493/BDRPG.git --delete "refs/heads/<branch>"`. The lease only adds that check; it is not a force-push. Leave branches in forks alone.
