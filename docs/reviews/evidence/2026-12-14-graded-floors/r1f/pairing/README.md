# Save binding document pairing

Linux x86_64. Review-pending candidate ad27ace169b5c1cd783410e63c7aa69e066f32dd, parent 8c4f238d4772e628c1495a8cc125512e5308f97c and tree b74b650cd429e8fba6375a361d9c4d29be7ec8cc.

The guarded writer checks that the open Project instance owns the opaque binding before touching storage or encoding. The private identity is an allocation retained by both objects. It survives moving or editing the model. A separately opened model always gets a separate identity, even if its path, bytes, map IDs and names match. Wrong-model use returns NotSaved(InvalidInput). It does not authorize capture, authenticate the manifest or change its format. A correctly paired but stale file still returns Changed. Two copies explicitly created from one model can both retain bindings, with a separate guarded file baseline for each.

## Replay

Use a disposable checkout, the pinned Rust toolchain, cached locked dependencies, and a local Linux filesystem. For the fault controls, place copy-faults.rs and replay-marked-faults.sh in the checkout's ignored .evidence directory. Set CARGO_TARGET_DIR and TMPDIR to private locations in that checkout. Run serially under the usual cap:

```sh
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true RUSTFLAGS="-D warnings"
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- bash -eu -c '
cargo test --locked --offline -p bdrpg --test marked_copy --test create_project --test graded_project
cargo clippy --locked --offline -p bdrpg --test marked_copy --test create_project --test graded_project -- -D warnings
bash .evidence/replay-marked-faults.sh
cargo test --locked --offline -p bdrpg --test marked_copy --test create_project --test graded_project --release
'
```

Place pair.rs and run.sh side-by-side outside tracked files. From the checkout root, in the same capped environment, run `bash <receipt-directory>/run.sh`. This is the reviewer’s unmodified early probe. Its pair.rs SHA-256 is 1242e04b64cdb6151987fc74cc6b7ddf5662efc41c726d8de47817c29d293a9f. It generates two fresh synthetic copies. Assert all three mismatches are reported as `accepted=false changed=false`, stale same-document refusal retains Alpha-2, and the legitimate saves succeed. The exact observed outcomes and manifest digests are in INDEPENDENT.txt.

The three wrong-model tests went RED before implementation. The same-document multiple-copy control passed then and after. Final focused debug and release each passed all 24, strict Clippy passed, and all six simulated storage fault cases passed. The tests assert exact bytes and unchanged inode on refusals, valid original map and Tile Space IDs, paired writes after moving and reopening, and unfettered stale detection. No existing saver, recovery, older confirmation, UI or other platform was exercised. The existing cooperative-writer limits are unchanged.
