# Local experiment on Desktop selection tests

The report gives the results and caveats. A and B are the clean baseline and candidate on the same source. P and Q contain the same diagnostic patch, first with the baseline profile and then with the prototype. Q is a separate behavioral control. No diagnostic run enters the primary comparison.

## Recheck the evidence without building

Extract the archive and run these commands in its root with Python 3.11 or newer. The analysis scripts rewrite derived CSV, Markdown tables and scores from the included records. The checksum list covers the original files.

```sh
sha256sum -c SHA256SUMS
python3 analyze.py
python3 score.py
python3 phase_summary.py
python3 auditfinal.py
```

The results use wall seconds unless the column says otherwise. RSS is the maximum child resident set in KiB from wait4. The scope peak is in MiB and includes charged page cache. CPU is user plus system seconds. CSV times are UTC. The numeric suffixes 2 and 3 identify Escape and held-key in shortlist.json. Each raw diagnostic file begins with Unix time and monotonic elapsed time in nanoseconds. It then has 80 rows, one per case in source loop order. See cases-ns.csv for the column names. Callback durations are nested within initialization or interaction. Counts are calls to the workspace closure and can include multiple passes per frame.

The events files timestamp incoming libtest and Cargo lines in nanoseconds from spawning rustup. The last completion minus the last completion outside these two tests gives after_other. The last minus the third-last completion gives final_two. Positions count back from the last successful test line as one. P and Q include an additional comparison of test entry timestamps against observed completion. The observed delay includes writing the diagnostic record and stdout delivery.

## Reproduce with a new quiet reservation

Use four clean detached worktrees at the pinned commit with private, empty target directories, one per specimen. Use git apply on phases.patch only in P and Q. The editor and kernel in A and B must be clean. Set CARGO_HOME and RUSTUP_HOME to the installed offline toolchain, add Cargo's bin directory to PATH, use Cargo and Rust 1.100.1 and run serially under the following settings. Use a new disposable target per side again for the build-first control.

```bash
cd "$worktree/desktop"
export CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR="$private_target"
guarded() { systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
guarded rustup run 1.100.1 cargo test --locked --offline --jobs 4
guarded rustup run 1.100.1 cargo --config "$evidence/B/test.toml" test --locked --offline --jobs 4
```

Use the first form for A and P, the second for B and Q. Each command has a subsequent remote variant with --features remote. Preparation adds --no-run and inventory adds -- --list. The exact probes use -- --exact with one full name. The diagnostic tests require BDRPG_MEASURE_DIR to name an existing empty output directory for that invocation. Keep default libtest behavior. Follow runs.csv in order. The regular editor build, formatting and type checks use standard settings. Only test commands use the experimental configuration.

The original scripts document the session and rely on its own scratch paths and deadline. Do not replay them verbatim. The archive removes private path prefixes. freeze-original.txt preserves the pre-trial hashes. The archive's freeze.sha256 accounts for substituting the worktree stem in compare.sh. The test profile, recorded results, diagnostic patch and measurement logic are unchanged. No compiler, target directory or environment dump is included.
