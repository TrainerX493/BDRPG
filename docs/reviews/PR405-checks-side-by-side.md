# The checks side by side, with faster desktop tests

[PR #405](https://github.com/TrainerX493/BDRPG/pull/405), for [#391](https://github.com/TrainerX493/BDRPG/issues/391).

| Round | Reviewed commit | Verdict |
|---|---|---|
| [R1](https://github.com/TrainerX493/BDRPG/pull/405#issuecomment-8208522270) | `aee9c99b` | PASS WITH FOLLOW-UPS, three Low and two suggestions |
| [R2, Codex, source only](https://github.com/TrainerX493/BDRPG/pull/405#issuecomment-8208791724) | `2086fe09` | PASS WITH FOLLOW-UPS, two suggestions |

R1 compared the logs step by step and test by test with master's, and broke every step of `tools/verify.sh` in each mode.

- **R1-1 (Low), pull requests that change a manifest are slower.** The [evidence](evidence/2026-12-30-checks-side-by-side/README.md) now has their time and says why.
- **R1-2 (Low), the key misses `desktop.yml` itself.** Added.
- **R1-3 (Low), several such branches could fill GitHub's 10 GB.** Only master saves now. A pull request never could read its branch's caches, so its checks lose nothing.
- **R1-4 and R1-5 (suggestions).** The samples now have a stated period, and the single measurements are marked as such.
- **R2-1 (suggestion), #377 set the libraries' debug assertions and overflow checks outright.** `desktop/.cargo/config.toml` does so again, now for every library. Cargo's unit graph shows the same 367 units and settings as before, and keeps them on in the 366 libraries when `CARGO_PROFILE_TEST_DEBUG_ASSERTIONS` and `CARGO_PROFILE_TEST_OVERFLOW_CHECKS` turn them off.
- **R2-2 (suggestion), only the three desktop caches are saved by master alone.** The evidence says so now. Verify's two are saved as before.

These fixes had no further round. The first run on master after the merge still has to show that it saves the new caches.
