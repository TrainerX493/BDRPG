# The checks side by side, with faster desktop tests

[PR #405](https://github.com/TrainerX493/BDRPG/pull/405), for [#391](https://github.com/TrainerX493/BDRPG/issues/391).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/405#issuecomment-8208522270) | `aee9c99b` | PASS WITH FOLLOW-UPS, three Low and two suggestions |

R1 compared the logs step by step and test by test with master's, and broke every step of `tools/verify.sh` in each mode.

- **R1-1 (Low), pull requests that change a manifest are slower.** The [evidence](evidence/2026-12-30-checks-side-by-side/README.md) now has their time and says why.
- **R1-2 (Low), the key misses `desktop.yml` itself.** Added.
- **R1-3 (Low), several such branches could fill GitHub's 10 GB.** Only master saves now. A pull request never could read its branch's caches, so its checks lose nothing.
- **R1-4 and R1-5 (suggestions).** The samples now have a stated period, and the single measurements are marked as such.

These fixes had no further round. The first run on master after the merge still has to show that it saves the new caches.
