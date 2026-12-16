# Stale commit label from `desktop/build.rs` with a shared target folder (S2-P11)

Found by the round 4 independent review of pull request #116, while checking the S2-D1 captures. The "after" editor binary in [2026-12-16-audit-unsaved-copy-save](../2026-12-16-audit-unsaved-copy-save/README.md) holds the `806129b` code but labels itself `625431f`, because both sides were built in separate worktrees into one `CARGO_TARGET_DIR`.

`build-rs-stale-probe.sh` reproduces it without BDRPG's dependencies. It copies the real `desktop/build.rs` into a toy crate, makes commits A and B, checks each out in its own worktree, and builds A and then B into one target folder. Usage: `build-rs-stale-probe.sh BDRPG_CHECKOUT EMPTY_DIR`. It builds offline.

`build-rs-stale-probe.out` is its output from the reviewer's run: worktree B's binary reports A's commit and prints A's message, so both the label and the code are stale.

The likely cause, inferred from the probe and the target folder rather than traced in Cargo's source: the build script's `rerun-if-changed` paths are absolute and point at the first worktree's git folder, Cargo checks them by modification time, and files in a worktree checked out before the last build look older than that build.

| File | sha256 |
| --- | --- |
| `build-rs-stale-probe.sh` | `f7a4798572306753f89746ac0adda9e588f337037a51c9fd0669744a02278360` |
| `build-rs-stale-probe.out` | `08ff0c0cb723dfc8d0740f53bb11f9c4ad5ea2057060fdbea649cf7f9e8cb7c3` |
