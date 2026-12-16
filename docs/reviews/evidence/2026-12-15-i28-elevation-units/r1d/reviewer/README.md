# R1d cancellation and traversal replay

The [cancellation probe](r1d117_cancel_owner.rs.md) prints the active tool, height, revisions and next-click consequences. The [timing probe](r1d117_timing.rs.md) compares grouped and split updates under different pass budgets.

Run from this directory with `REPLAY` set to an unused empty private directory outside the repository:

```sh
(
: "${REPLAY:?Set REPLAY to an empty private directory}"
test -d "$REPLAY" || exit 1
set -eC
for i in r1d117_cancel_owner.rs r1d117_timing.rs; do
sed '1,/^```rust$/d; /^```$/,$d' "$i.md" > "$REPLAY/$i"
printf '%s  %s\n' "$(sed -n 's/^R1d input. SHA-256: `\([0-9a-f]\{64\}\)`.*/\1/p' "$i.md")" "$REPLAY/$i" | sha256sum -c -
done
)
```

From the source checkout, for each of `b80ad6d1`, `b822c695` and the proposed correction, use a fresh disposable directory `DEST` outside all checkouts. Pin the revision as `REV`. Use the project's locked offline toolchain.

```sh
(
set -eu
: "${DEST:?Set DEST to a fresh empty disposable directory}"
: "${REV:?Set REV to the exact commit to examine}"
git archive "$REV" Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures | tar -x -C "$DEST"
unset R117_RAW_BASE
if test "$(git rev-parse "$REV")" = b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e; then export R117_RAW_BASE=1; fi
target="$DEST/desktop/src/workspace/tests/pending.rs"
cat "$REPLAY/r1d117_cancel_owner.rs" >> "$target"
if test "$(git rev-parse "$REV")" != b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e; then
  cat "$REPLAY/r1d117_timing.rs" >> "$target"
fi
cd "$DEST"
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$PWD/target"
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
  cargo +1.100.1 test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- r1d117_ --nocapture --test-threads=1
)
```

Compare the printed rows, not just the exit code. With Floor selected, cancelling a digit while pressing inside the already focused spinner must not change the tool, the three floors under the next click or the revision. Confirm the same for the canvas press and the stock B binding. A genuine 1 before initial release when no field owns it should still reach its binding; W after cancellation should activate Wall. Inspect any changed revision and exact undo result. Compare each grouped traversal with its split control at the same timing and scale.

These are deterministic events in the editor’s widgets, not physical typing.
