# Guarded Save in a marked graded copy

Linux x86_64. Storage candidate `8c4f238d4772e628c1495a8cc125512e5308f97c`, based on `25d7969a9f6edc0cfc75e5de2aaf2cff41c80c6d`. Tree `5a27dc746c7011dde803a58172832f355de35ff7`. Review pending. No UI or older save path ran in these checks.

The marker `created_copy: 1` is a declaration, not authentication. Only a fully cardinal-v3 copy gets an editable binding. A deliberate reopen binds to the currently validated file and exact bytes. A subsequent save locks the Linux directory and checks the original directory, file identity and bytes before writing and just before an FD-relative atomic publication. Whole-valued edits retain v3. This does not claim compare-and-swap against a program that ignores the lock, or durability through power loss.

## Replay

Use a disposable checkout of the candidate, the pinned toolchain and cached locked dependencies. No owner data is required. Copy copy-faults.rs and replay-marked-faults.sh into the checkout's ignored .evidence directory. Create .evidence/tmp privately. Run one job at a time:

```sh
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
export RUSTFLAGS="-D warnings" TMPDIR="$PWD/.evidence/tmp" CARGO_TARGET_DIR="$PWD/target"
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- bash -eu -c '
cargo test --locked --offline -p bdrpg --test marked_copy --test create_project --test graded_project
cargo clippy --locked --offline -p bdrpg --test marked_copy --test create_project --test graded_project -- -D warnings
bash .evidence/replay-marked-faults.sh
cargo test --locked --offline -p bdrpg --test marked_copy --test create_project --test graded_project --release
'
```

The standalone probe creates a fresh disposable root under .evidence and links only the locally built Rust library. Its wrappers are executable-local. It simulates an initial parent-sync warning, a failed write to staging, a failed staged-file sync, a failed publication, a late external change after staging, and a final directory-sync warning. The first and last sync faults are already-published cases with a working updated binding. The genuine synthetic late write is detected and retained; the application's staged bytes are discarded. The other pre-publication faults leave the exact earlier manifest and no staging file. These are simulated system-call failures, not physical disk evidence.

First test RED found the three proposed APIs absent. Final verification: 20/20 debug, 20/20 release, focused strict Clippy, six fault controls. The test setup creates its own fixtures. It checks an unchanged synthetic source, reopening a moved copy, retained v3 with whole-only edits, missing/symlink/non-file/identically replaced manifests, a different directory with the same inode-backed file, same-length writes with unchanged mtime, active cooperative locking, stale sessions, and no binding for unmarked, mixed or unknown markers. Other platforms, unstable/malicious paths and a full integration run were not exercised.
