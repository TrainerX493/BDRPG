# #278: what the browser tests depend on, and the first shadow report

Measured on 2026-12-22 against `master` `94bec43`, with the tool at `716cb1f` on a Linux container (4 cores, Python 3.13, Rust 1.100.1). [The rules and the dependency map](../../../development/BROWSER-SCOPE.md) are separate. **No check was skipped, and `verify.yml` is unchanged.**

## Findings

- **No missed case.** Of 999 finished Verify runs from 13 to 22 December, 16 would have skipped their browser steps. All 16 really ran them and passed. That alone proves little, because no browser step failed in any of the 999; the next check is stronger.
- **Same page, byte for byte.** For each of the 16, the page was built from a clean target directory at the baseline and at the tested commit. Every pair is identical, and so are the browser tests, Playwright's configuration and packages, and the workflow ([pages.jsonl](pages.jsonl)).
- **The saving is small.** Those 16 runs spent 497 s in browser steps, 1.6% of the 30,855 s all 999 spent there. Most of it is installing Chromium (median 20 s, 95th percentile 40 s); the tests take about 3 s.
- **Repeats cost far more.** 490 runs tested a tree another run in the sample had already tested, usually the push and the pull request for the same commit, or the merge of an up-to-date branch. They spent 56,375 s in all, 15,778 s of it in browser steps. The prediction doesn't act on this, and #279 leaves it to separate work.
- **The map stays current.** 4 of the 137 merges since 15 December would have asked for a map review ([churn.txt](churn.txt)). `tools/verify.sh` changed in 15 commits in that time without needing one.
- **Setup and queueing were healthy.** No npm or Chromium install failed, two runs were retried, and jobs queued for 2 s at the median and 7 s at most. The slowest Chromium setup took 469 s.

On this evidence #279 would save roughly a minute of runner time a day. That is for its own decision; nothing here starts it.

## Live predictions

| Push | Prediction | Verify |
|---|---|---|
| `716cb1f`, a new branch | [would run](https://github.com/TrainerX493/BDRPG/actions/runs/51145951160): a new branch has no earlier run | [passed](https://github.com/TrainerX493/BDRPG/actions/runs/51145950890) |
| `ac1b4c4`, one blank line in `docs/FORMAL-VERIFICATION.md` (since reverted) | [would skip](https://github.com/TrainerX493/BDRPG/actions/runs/51147032188): baseline 51145950890 | [passed, browser tests run](https://github.com/TrainerX493/BDRPG/actions/runs/51147032160) |

The shadow job takes about 5 s, beside Verify and not before it.

## Files

| File | What it holds |
|---|---|
| [opened-files.txt](opened-files.txt) | Every tracked file opened during a clean `editor/build.py` and during `npx playwright test --list`, from `strace -f -e trace=open,openat` through [opened.py](opened.py). |
| [report.md](report.md), [runs.tsv](runs.tsv) | `browser-scope.py report --limit 1000`: the summary, and one row per run. Times are in seconds. |
| [pages.jsonl](pages.jsonl), [pages.py](pages.py) | Page and test hashes at both ends of each would-skip. |
| [mutations.txt](mutations.txt), [mutate.py](mutate.py) | Each guard of the classifier dropped in turn, and 10 other deliberate breakages: the named test caught every one. |
| [churn.txt](churn.txt), [churn.py](churn.py) | Which merges would have needed a map review. |

## Limits

- The 999 predictions are replayed from GitHub's run, job, log and push records, as of each job's start. The map is newer than all of them, so replays skip that one check; the page comparison stands in for it.
- Chromium couldn't be installed on the machine that made this report, so its own browser checks were the hosted ones. The trace stops at loading the tests; what the browser itself reads comes from the test server, which serves only `target/`.
- Verify's timings aren't split by Cargo cache state. Chromium is never cached, so the browser steps don't depend on it.
- 23 of the 999 runs have no browser result: 12 failed earlier in `tools/verify.sh`, and 11 are from before #69 added the tests.
