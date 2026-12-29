# PR #396 / issue #395 — independent correction review R1d

**PASS — M1 (Medium) resolved.** No open findings in the correction. No missing assigned checks or owner decision. I reviewed the test independently of the author and ran the clean and negative cases myself. The PR owner is TrainerX493, branch `codex/i395-geometry-navigation`, managed by the Second Lead. The correction touches only tests and crosses no owner threshold.

## Revisions and scope

- Draft head `b7323f05618efd1d1822d670cf6bc0269f20a262`, master `1202b69735161b305410baf28c04d9da60442207`. GitHub's actual `refs/pull/396/merge` was `0375590d5b48c1339ab63ee11cba7fa79a159337`, with those parents in master/head order and tree `7954e1ce6cbe380ba27c2f9671540fe76e1bd619`. I checked the live refs and clean detached checkout before and after the runs.
- R1c head `e52c3371deedec2dffca69f5cc768fccb6a29781`, clean trial `0add997f07f086eebf72d0ffd2946f438157e9d7` with the same master. Both the head and trial comparisons show only `desktop/src/preview/panel/tests/geometry.rs` (+22/−2). The diff excluding that file is empty. `desktop/src/preview/panel.rs:1545–1546` gates the module with `#[cfg(test)]`. `correction.log` contains the exact trial diff, SHA-256 `c1a93e3b6abcb89d229ea01ac34f57e80e17acda2a6fadb76553994768c95a7b`.
- The issue's intended-failure requirement and Test Plan #395 cover blocked input, split gestures, recovery and preservation of editor state. I checked M1 against the prior report and held-motion receipts, and read the independent audits. [R1c primary review](https://github.com/TrainerX493/BDRPG/pull/396#issuecomment-8198357247) · [R1c native and control audit](https://github.com/TrainerX493/BDRPG/pull/396#issuecomment-8198370498) · [R1d source review](https://github.com/TrainerX493/BDRPG/pull/396#issuecomment-8198377536)

## M1 — denied middle drag on the next frame

The old test released on the next step, clearing a prospective drag before egui could assign it to the divider. The corrected test sends a second motion while the middle button remains down. Each batch advances one harness step (lines 63–66). The test reads the registered `id.with("__resize")` handle, confirms the first destination lies inside its interaction rectangle and checks both drag and drag-stop IDs after the held motion. It checks the image key including camera, pixels and stored panel size before release and after settling. Release occurs at the moved position.

The clean named test ran all eight denied cases. The loops at lines 1282–1315 run both refusal reasons for every row, with no skipped combinations. The harness sizes come from lines 725–746.

| Scale / physical size | Divider | Active paste, lines 1353–1359 | Stale image after Undo, lines 1413–1422 |
| --- | --- | --- | --- |
| 1.0 / 1280×720 | right | pass | pass |
| 1.0 / 1280×720 | preview_geometry | pass | pass |
| 1.5 / 1366×768 | right | pass | pass |
| 1.5 / 1366×768 | preview_geometry | pass | pass |

Paste disables Fit and retains paste, clipboard and revision through release. The Undo case establishes an edited visible key, undoes before layout and checks restored model, Redo and clipboard through the second held step. Its post-release assertions cover the image, pixels, panel size and map camera. The test also exercises an allowed camera gesture, a complete batched paste gesture and a genuine primary resize that takes the same handle and shrinks the panel by more than ten points.

In a fresh detached copy I inserted only `if !allowed { return; }` after `nav.refused_middle = Some(frame);` and before `match ctx.dragged_id()` in `desktop/src/preview/panel/geometry.rs:354`. This matches the production hunk in R1c's `helddenied.patch` and preserves the refusal flag while bypassing protection against a prospective divider drag. The corrected test bytes matched the clean checkout.

**The mutant compiled and failed at the intended assertion.** At `src/preview/panel/tests/geometry.rs:1354:13`, `assert_ne!(h.ctx.dragged_id(), Some(handle))` compared two identical values, `Some(id_851F)`. The first failing case was active paste, right divider, scale 1.0, on the second held motion. The prior diagnostic independently identifies that handle. The mutant stopped there, so its failure establishes this one witness. The other seven combinations have clean coverage. The test checks stored size and ownership, without measuring the outer visible panel rectangle separately. This witness establishes prospective drag acquisition, without proving a resize occurred or testing a drag already active on the first press.

## Execution and receipts

All commands ran serially. Rust 1.100.1 (`20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`), `CARGO_HOME=<cargo-home>`, `RUSTUP_HOME=<rustup-home>`, Cargo bin first on PATH, `CARGO_BUILD_JOBS=4`, `CARGO_NET_OFFLINE=true`. Guard prefix `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --`. The logs and exact commands with paths, exits and elapsed times are in `<review-evidence>/`. The two worktrees under `<worktrees>/` are `review-i395-b7323f05-trial` and `review-i395-b7323f05-denied`.

Each private target started with a guarded Cargo initialization. I compared manifests, locks, config, toolchain and build script against R1c. I verified the original registry files against `release-units.sha256` (SHA-256 `d9a66d4aad03ba13622063c332070db89ea3c38b0fd0b100493d7f00cc043a3f`) before copying only registry units with `cp -a --reflink=always`. Both targets matched all 4,426 hashes across 427 directories, with preserved mtimes, distinct inodes and link count one. Cargo freshly compiled bdrpg, editor-model and bdrpg-editor in each target. Both test executables contain the trial SHA. I checked the binary digests before and after running the tests.

| Guarded command | Clean exit / elapsed | Mutant exit / elapsed |
| --- | --- | --- |
| `rustup run 1.100.1 cargo fmt -- --check` (desktop) | 0 / 1.00 s | — |
| `rustup run 1.100.1 cargo check --locked --offline -p bdrpg --lib --target-dir TARGET` (root) | 0 / 4.02 s | 0 / 4.02 s |
| `rustup run 1.100.1 cargo test --release --locked --offline --no-run` (desktop) | 0 / 51.28 s | 0 / 50.26 s |
| `timeout 45 EXE --exact preview::panel::tests::geometry::geometry_middle_press_cannot_resize_previous_or_final_hover_dividers --nocapture` | 0 / 0.50 s, 1 passed | 101 / 0.50 s, 1 failed |

- Clean executable SHA-256 `e44909f4b76588565db54652133800a1df58e473ae6b5c874c3cb41cddec6089`. `clean-test.log` SHA-256 `601f8cd415c9845eea174220e109b183d41962cf0f0956e1a713246efd99a697`.
- Mutant executable SHA-256 `16d9821ca112b6f9b70966d419cd4471d2fa23432dc260af8737d37737db794b`. `mutant-test.log` SHA-256 `8ea142a3f7867deabe848dce17af0a13eb9d51cfc74d69dbd3f64b9c1eec3e06`. `denied.patch` SHA-256 `80d32f3da0bc1ddcb944878950842ef22df79eac142db34d861d462f2bf023a4`.
- `progress.txt`, `check.py`, the build and assertion logs, both patches and the private binaries at the recorded paths support the result. The live guards found no competing build or editor. Conservative free space went from 9,073,528,832 to 8,885,415,936 bytes, above the 6 GiB floor. Final statfs free was 11,514,195,968 bytes. Ordinary allowance remained available. [Private usage details omitted.] The draft remained open and the trial clean. The only tracked change in the disposable mutant was the recorded hunk.
- Hosted checks, separate from my runs. Both Verify jobs passed. I checked the checkout logs for the exact head on push and the actual merge trial on the PR, and verified successful pinned toolchain setup, `tools/verify.sh` and Playwright steps. Both desktop jobs were still running at inspection. The manager handles final CI. [Push Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52603724767/job/162775977827) · [PR Verify](https://github.com/TrainerX493/BDRPG/actions/runs/52603733384/job/162776008724) · [Desktop push](https://github.com/TrainerX493/BDRPG/actions/runs/52603724766) · [Desktop PR](https://github.com/TrainerX493/BDRPG/actions/runs/52603732788)

I limited local execution to the correction. The full 658-test run, standalone editor release, native captures, stock smoke and other controls belong to R1c. The last native execution was the R1c stock smoke. `desktop/build.rs:18–30` embeds commit and dirty metadata used by `desktop/src/capture.rs:92–94`, so the prior binaries retain their original identities. The test-only diff supports carrying forward the product evidence. I made no new native, visual or proof claims.

**PASS**
