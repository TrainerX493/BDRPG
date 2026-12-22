999 finished Verify runs. Seconds are medians unless stated; nothing was skipped.

| Event | Source | Prediction | Runs | Queue | Total | npm ci | Chromium setup | Tests | Setup failures | Retried |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| pull_request | live | would run | 1 | 2 | 161 | 2 | 28 | 4 | 0 | 0 |
| pull_request | replayed | would run | 393 | 2 | 110 | 2 | 21 | 3 | 0 | 0 |
| pull_request | replayed | would skip | 13 | 2 | 126 | 2 | 31 | 3 | 0 | 0 |
| push | live | would run | 2 | 2 | 152 | 2 | 20 | 3 | 0 | 0 |
| push | live | would skip | 2 | 2 | 112 | 2 | 14 | 2 | 0 | 0 |
| push | replayed | would run | 416 | 2 | 111 | 2 | 20 | 3 | 2 | 2 |
| push | replayed | would skip | 3 | 2 | 122 | 2 | 28 | 3 | 0 | 0 |
| push to master | replayed | would run | 169 | 2 | 114 | 2 | 21 | 3 | 0 | 0 |

Would skip: 18 runs, 535 s of browser steps in all.
Missed cases (would skip, but the browser tests failed): 0. Unproven (would skip, but they never finished): 0.

- [51147566788](https://github.com/TrainerX493/BDRPG/actions/runs/51147566788) push on `i278-browser-scope-shadow`, live: browser tests success, 20 s
- [51147032160](https://github.com/TrainerX493/BDRPG/actions/runs/51147032160) push on `i278-browser-scope-shadow`, live: browser tests success, 18 s
- [51013758097](https://github.com/TrainerX493/BDRPG/actions/runs/51013758097) pull_request on `codex/162-formal-index-refresh`, replayed: browser tests success, 35 s
- [50769756986](https://github.com/TrainerX493/BDRPG/actions/runs/50769756986) pull_request on `codex/i162-nav-evidence-index`, replayed: browser tests success, 37 s
- [50731207136](https://github.com/TrainerX493/BDRPG/actions/runs/50731207136) pull_request on `dots/i162-coverage-map-refresh`, replayed: browser tests success, 37 s
- [50727724922](https://github.com/TrainerX493/BDRPG/actions/runs/50727724922) pull_request on `dots/i162-signed-spatial-law-index`, replayed: browser tests success, 19 s
- [50577908372](https://github.com/TrainerX493/BDRPG/actions/runs/50577908372) push on `test/162-two-pitch-downhill-return`, replayed: browser tests success, 38 s
- [50577277830](https://github.com/TrainerX493/BDRPG/actions/runs/50577277830) pull_request on `docs/227-historical-map-list-evidence`, replayed: browser tests success, 39 s
- [50576407913](https://github.com/TrainerX493/BDRPG/actions/runs/50576407913) pull_request on `docs/227-historical-map-list-evidence`, replayed: browser tests success, 24 s
- [50541166207](https://github.com/TrainerX493/BDRPG/actions/runs/50541166207) pull_request on `docs/i227-ordinary-history-evidence`, replayed: browser tests success, 22 s
- [50348925411](https://github.com/TrainerX493/BDRPG/actions/runs/50348925411) pull_request on `docs/i161-history-evidence-scope`, replayed: browser tests success, 18 s
- [50342622350](https://github.com/TrainerX493/BDRPG/actions/runs/50342622350) pull_request on `docs/i160-signed-r2-coverage`, replayed: browser tests success, 45 s
- [50338742601](https://github.com/TrainerX493/BDRPG/actions/runs/50338742601) pull_request on `docs/i160-signed-r2-coverage`, replayed: browser tests success, 24 s
- [50269284785](https://github.com/TrainerX493/BDRPG/actions/runs/50269284785) pull_request on `docs/i161-private-history-coverage`, replayed: browser tests success, 41 s
- [50250141122](https://github.com/TrainerX493/BDRPG/actions/runs/50250141122) push on `docs/i161-production-coverage`, replayed: browser tests success, 32 s
- [50249555298](https://github.com/TrainerX493/BDRPG/actions/runs/50249555298) pull_request on `docs/i160-wall-height-coverage`, replayed: browser tests success, 37 s
- [50249549207](https://github.com/TrainerX493/BDRPG/actions/runs/50249549207) push on `docs/i160-wall-height-coverage`, replayed: browser tests success, 24 s
- [50249170204](https://github.com/TrainerX493/BDRPG/actions/runs/50249170204) pull_request on `docs/i160-wall-height-coverage`, replayed: browser tests success, 25 s

| Why it would run | Runs |
| --- | ---: |
| a path is not on the allowlist | 628 |
| a new branch has no earlier run | 179 |
| master always runs | 169 |
| a path was not simply edited | 3 |
| the baseline's Verify run had not finished | 1 |
| a forced push | 1 |

Identical trees tested more than once: 342 trees, 493 repeat runs, 57004 s of job time, 15992 s of it browser steps. This is an observation, not part of the prediction.
