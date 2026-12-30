# Manager's exact hosted inspection (not local execution)

2026-12-30 21:41 UTC: actual run successes and each job log inspected down to the `git log -1 --format=%H` output. Push checkout 622f67967b431b9a4ed2b7275eaf0ddd51429234; PR checkout 2d8521d4ddaad39e8fa22715a837e8ce6d63392c (parents d98c7999b3ea5940faa58cabbdaceedba69c8ae4 and 622f67967b431b9a4ed2b7275eaf0ddd51429234; tree 40a209e51670d5ebc3a510f4908d3ca4231cf20d).
| Scope | Push job | PR job | Actual evidence |
|---|---:|---:|---|
| Desktop checks and build | 163588237831 | 163588267221 | PASS |
| Desktop debug default | 163588238299 | 163588266825 | 702/702 both |
| Desktop debug remote | 163588238184 | 163588267403 | 708/708 both |
| Desktop release + stock | 163588238258 | 163588267340 | 702/702 both; full jobs passed |
| Verify | 163588237795 | 163588267319 | both green, Chromium 3/3 each |
| Release tests | 163588238049 | 163588266950 | both green |

All six new tests and existing narrow-short dock test PASS in actual output for all six desktop test/release executions. Prior R1b/R1c narrow layout failures retained in PR comments; R1d no failures. Source R1d independently reviewed exact head, no C/H/M/L. Run links: https://github.com/TrainerX493/BDRPG/actions/runs/52845093589 (desktop push), https://github.com/TrainerX493/BDRPG/actions/runs/52845101590 (desktop PR), https://github.com/TrainerX493/BDRPG/actions/runs/52845093621 (Verify push), https://github.com/TrainerX493/BDRPG/actions/runs/52845101573 (Verify PR).
