# #278: what the browser tests depend on, and the first shadow report

Measured on 2026-12-22 against `master` `94bec43`, with the tool at `e574333`, on a Linux container (4 cores, Python 3.13, Rust 1.100.1). [The rules and the dependency map](../../../development/BROWSER-SCOPE.md) are separate. **No check was skipped, and `verify.yml` is unchanged.**

## Findings

- **No missed case.** Of 999 finished Verify runs from 13 to 22 December, 18 would have skipped their browser steps. All 18 really ran them and passed. That alone proves little, because the browser tests failed in none of the 999; the next check is stronger.
- **Same page, byte for byte.** For each of the 18, the page was built from a clean target directory at the baseline and at the tested commit. Every pair is identical, and so are the browser tests, Playwright's configuration and packages, and the workflow ([pages.jsonl](pages.jsonl)).
- **The saving is small.** Those 18 runs spent 535 s in browser steps, 1.7% of the 31,199 s all 999 spent there. Most of it is installing Chromium (median 20 s, 95th percentile 40 s, slowest 469 s); the tests take about 3 s.
- **Setup rarely fails.** Two Chromium installs failed, in [50745043966](https://github.com/TrainerX493/BDRPG/actions/runs/50745043966/attempts/1) and [49749182940](https://github.com/TrainerX493/BDRPG/actions/runs/49749182940/attempts/1). A retry passed both times. The prediction would have run both, so skipping would not have avoided either.
- **Repeats cost far more.** 493 runs tested a tree another run in the sample had already tested, usually the push and the pull request for the same commit, or the merge of an up-to-date branch. They spent 57,004 s in all, 15,992 s of it in browser steps. The prediction doesn't act on this, and #279 leaves it to separate work.
- **The map stays current.** 4 of the 137 merges since 15 December would have asked for a map review ([churn.txt](churn.txt)). `tools/verify.sh` changed in 15 commits in that time without needing one.
- **Queueing is short.** 2 s at the median and 7 s at most.

On this evidence #279 would save about a minute of runner time a day, less than the shadow report itself uses (5 to 11 s for each event, plus about 3 s of tests in Verify). That is for its own decision; nothing here starts it.

## Live predictions

| Push | Prediction | Verify |
|---|---|---|
| `716cb1f`, a new branch | [would run](https://github.com/TrainerX493/BDRPG/actions/runs/51145951160): a new branch has no earlier run | [passed](https://github.com/TrainerX493/BDRPG/actions/runs/51145950890) |
| `ac1b4c4`, one blank line in `docs/FORMAL-VERIFICATION.md` | [would skip](https://github.com/TrainerX493/BDRPG/actions/runs/51147032188) | [passed, browser tests run](https://github.com/TrainerX493/BDRPG/actions/runs/51147032160) |
| `210ce40`, that line taken out again | [would skip](https://github.com/TrainerX493/BDRPG/actions/runs/51147566621) | [passed, browser tests run](https://github.com/TrainerX493/BDRPG/actions/runs/51147566788) |

The two live skips came from the version before review R1. The current rule also asks a push for master's own map, so a branch can't approve its own allowlist. Master has no map until this merges, so until then every push says "would run".

## Files

| File | What it holds |
|---|---|
| [opened-files.txt](opened-files.txt), [opened.py](opened.py) | Every tracked file opened during a clean `editor/build.py` and during `npx playwright test --list`, from `strace -f -e trace=open,openat`. |
| [report.md](report.md), [runs.tsv](runs.tsv), [table.py](table.py) | `browser-scope.py report --limit 1000 --json`: the summary, and one row per run. Times are in seconds. |
| [pages.jsonl](pages.jsonl), [pages.py](pages.py) | Page and test hashes at both ends of each would-skip. |
| [mutations.txt](mutations.txt), [mutate.py](mutate.py) | 67 deliberate breakages: each guard dropped, each watched file and word dropped, and 26 others. The named test caught every one. |
| [churn.txt](churn.txt), [churn.py](churn.py) | Which merges would have needed a map review. |

Each script says how to run it.

## Limits

- 994 of the 999 predictions are replayed from GitHub's run, job, log and push records, as of each job's start. The map is newer than those runs, so replays skip that one check; the page comparison stands in for it.
- No live pull request has said "would skip" yet, and none can until the map is on master.
- Chromium couldn't be installed on the machine that made this report, so its own browser checks were the hosted ones. The trace stops at loading the tests; what the browser itself reads comes from the test server, which serves only `target/`.
- Verify's timings aren't split by Cargo cache state. Chromium is never cached, so the browser steps don't depend on it.
- 12 of the 999 runs never reached the browser tests, because `tools/verify.sh` failed first. None of them would have skipped.
