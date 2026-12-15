# R1b: independent storage and graded-copy replay

Linux x86-64. Reviewed `b8a474cdf9f19573587e54a246f96527f400d4f3`, tree `19919823a18860db8ceb5cfa33133cda61848115`, relative to `a553bb85db7043ac52cc24bfbee22d78d5fda7a0`. Use a clean checkout with the repository's pinned Rust toolchain and cached dependencies, default features and a trusted local filesystem with atomic no-replace directory moves. All projects are disposable synthetic fixtures. Do not point the scripts at an existing project or use an occupied scratch area.

1. Copy this replay bundle to a fresh private reviewer scratch directory. Set `S` to its absolute path. Set `ASSET` to the local directory containing the [pinned PR evidence](https://github.com/TrainerX493/BDRPG/tree/7f0ab37d5ad5e443a1184f64739165073f565b09/pr-111) (all 111 files including proof-hashes.json, no extra files). `r1.rs` is the original R1 storage probe, byte-identical to `probe.rs` in that round.
2. From the reviewed checkout with Cargo, rustc, Python 3, GNU binutils and systemd-run on PATH, run serially:

```sh
export S FIXTURE="$ASSET/replay-fixture/legacy-lane"
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- bash "$S/run.sh"
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- python3 "$S/asset-check.py" "$ASSET"
```

3. Compare assertions, not test ordering or elapsed times. The two classifier tests are pure, and the graded session uses a new temporary project. The Rust probes use only first creation of new synthetic copies. The original R1 long directory length can be 4,089 or 4,090 depending on scratch path parity. Expect `published=false dirty=true` and no canonical destination. The new checks demand pre-encoder refusal at 4,096 and 4,102 bytes and successful exact-spelling reopen at 4,095 bytes, including `/project.json`. The three unlabeled hashes are source, independent first copy, and R1 replay first copy, in that order. The two copies must match byte for byte.
4. Retain only the small bundle and results. The private build and probe-data directories and executables are disposable. Synthetic source folders inside probe-data are mode 0500 and their files 0400; restore owner write access on those temporary folders before cleanup.

First local invocation reached all 16 passing stock tests, then a runner-only artifact-path assumption stopped linking. The included runner resolves Rust artifacts from the actual build layout; the clean results are from its successful invocation. Simulated sync and publish faults are local linker doubles in a disposable executable, not a power-loss or hardware test. The trace check uses an independent support formula for the specified lane. No native UI, old replacement, migration, recovery, later save, unrelated workflows or proof checker are part of this replay.
