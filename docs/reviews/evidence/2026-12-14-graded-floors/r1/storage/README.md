# R1 · create-only graded projects

Reviewed 8927b57b695cff70c757e132d9d7af97ec0837b5, tree 6d8a5aa042e55fd5ed1c91bdaaa71c7055a3e00b on Linux x86_64. The two focused stock commands passed 5 + 7 and 1 tests respectively, in debug with default features. The standalone script links those same freshly built Rust libraries. Use the pinned compiler, cached locked dependencies, a local Linux filesystem with no-replace publication and directory sync, and a single capped scope. No graphical session is needed.

Run from a clean checkout. Set P to a fresh absolute disposable scratch directory containing only probe.rs and run.sh from this bundle. Set FIXTURE to the absolute path of replay-fixture/legacy-lane from the PR evidence commit 0282dd43aec8196b3a1f3a63beb767dafec05e8d. The script reads the supplied synthetic project.json only. Do not use other projects.

```bash
export P FIXTURE
export TMPDIR="$P/tmp" CARGO_TARGET_DIR="$P/target"
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
mkdir -m 700 "$TMPDIR"
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- bash -eu -c '
cargo test --offline --locked -p bdrpg --test graded_project --test create_project -- --test-threads=1
cargo test --offline --locked -p editor-model --test session graded_copy -- --test-threads=1
bash "$P/run.sh" final
'
```

The fault cases are simulated inside the disposable executable using local link-time doubles. They return EIO at each of three sync calls or EOPNOTSUPP at each of two no-replace publications. They do not simulate a crash or prove physical durability.

The last observation uses redundant ./ components to keep the exact entered directory path near 4,090 bytes without a deep tree. The unmodified build reported success and a clean session; reopening via the session path failed with InvalidFilename. A shorter spelling opened the complete project. Directory length can vary by one byte. This observation is printed, not asserted: a corrected build should refuse an unusable path before publication or record a usable path. The checksummed source and generated copy match the evidence hashes. results.txt omits local path prefixes.
