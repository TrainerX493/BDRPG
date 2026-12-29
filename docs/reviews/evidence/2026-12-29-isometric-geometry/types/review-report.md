# PR #398 / #397 — independent desktop type-check correction

Both standalone desktop all-target checks passed on the clean GitHub merge trial. Cargo reported no type errors, including in unrelated targets. No findings in this scope.

The owner-authorized Second Lead manages this work. I reviewed only the two outstanding WORKFLOW/PREFLIGHT commands as a fresh independent Codex Xhigh reviewer. Hosted Clippy has separate provenance. The primary review in `~/.cache/bdrpg/review-i397-5c75337d-full/review-report.md` covers the normal release, 661 verify-desktop successes, nine intended failures, independent probe and matched native evidence. I ran none of those again. The primary stock smoke remains the last actual native run. No owner-only check arose here.

## Identity and execution

Before and after each command, GitHub showed PR #398 open, draft and CLEAN. The live refs and local detached checkout matched throughout.

- Head and second parent `5c75337d9cff06f08325318cc127419f0e112231`
- Master and first parent `db37bdefaf9c9111b9b4b6ef6ac5853de5524765`
- Merge trial `d68faca7d9469afabfe829b119c563f1f143f5ab`
- Tree `30b8193fe68bf6aca8b88e63d460003790b01a98`
- `desktop/target/release/bdrpg-editor` SHA-256 before and after both checks `6e95b00d86dd8a6fd23a7dee591e1e9b618313ed27d7ef5796949c86af4f28db`

The worktree stayed clean, including untracked files. The primary unit `bdrpg-pr398-full-r1b.service` was inactive and dead with exit 0. The first process scan matched my launcher text before execution. Checking executable names and native scripts directly confirmed an idle slot with no competing Cargo, compiler, editor or native reviewer. Each command ran once. No source edits, delegation, external writes or merge.

Working directory `~/.cache/bdrpg/worktrees/review-i397-5c75337d-trial/desktop`. Rust reported `rustc 1.100.1 (20ddd0171 2026-11-25)`, matching the pin. Both commands used the existing private `desktop/target` with a cold debug profile and the following process environment.

```sh
export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup
export PATH="$CARGO_HOME/bin:$PATH" CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 cargo check --locked --offline --all-targets
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 cargo check --locked --offline --all-targets --features remote
```

| Features | Scope | Exit | Wall time | Minimum available RAM | Minimum statfs available | Minimum Btrfs pessimistic free |
|---|---|---:|---:|---:|---:|---:|
| Default | run-p2958032-i2955112.scope | 0 | 86.58 s | 24,190,382,080 B | 9,932,578,816 B | 7,840,669,696 B |
| Remote | run-p2962999-i2966887.scope | 0 | 47.26 s | 23,803,904,000 B | 9,698,410,496 B | 7,606,501,376 B |

The live allowance was positive at each gate. Both scopes reported MemoryMax 6,442,450,944 bytes and MemorySwapMax 0. I sampled host MemAvailable, statfs available blocks and Btrfs estimated minimum free at roughly half-second intervals. Each stayed above 6 GiB.

The prior #396 checks with matching manifests and desktop lock used about 458 MB and 112 MB of physical space. I budgeted 1.5 GiB for default and another 0.5 GiB for remote above the 6 GiB floor. Initial Btrfs minimum and statfs available were 8,190,550,016 and 10,282,459,136 bytes. Before remote they were 7,716,335,616 and 9,808,244,736 bytes. The trial debug directory accounted for 1,341,440,000 bytes after default and 1,717,391,360 bytes after remote.

## Receipts

`~/.cache/bdrpg/review-i397-5c75337d-types/` contains this report, timestamped `progress.txt` and the two raw logs. Both logs show a completed dev profile and no error or warning diagnostics.

- `default.log` SHA-256 `356b89c0f935b9f9dc0c71be78f1808f87c937e7bbafda0cff1b054b7d19f1ad`
- `remote.log` SHA-256 `9915e49cd95b9c7a0be3aeab177566a042c349e2574b9e137341a5bccc5911f9`

**PASS**
