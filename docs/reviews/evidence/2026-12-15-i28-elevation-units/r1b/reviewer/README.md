# R1b input-order replay

The [exact diagnostic](r1b117.rs.md) exercises the first character after switching fields, Enter and Tab on click release, and a rebound digit. It prints observations, not a verdict.

Run from this directory with `REPLAY` set to an unused empty private directory outside the repository:

```sh
(
: "${REPLAY:?Set REPLAY to an empty private directory}"
test -d "$REPLAY" || exit 1
set -C
sed '1,/^```rust$/d; /^```$/,$d' r1b117.rs.md > "$REPLAY/r1b117.rs"
printf '%s  %s\n' 24eb18f57ec2b9d7e0277e234b1421b554c49825e325aaa733b385376c36d1b9 "$REPLAY/r1b117.rs" | sha256sum -c -
)
```

From the source checkout, for each of `b80ad6d1`, `555b4f08`, `1fc4fc0c` and the proposed correction, use a fresh disposable directory `DEST` outside all checkouts. Pin the revision as `REV`. Use the project's locked offline toolchain.

```sh
(
set -eu
: "${DEST:?Set DEST to a fresh empty disposable directory}"
: "${REV:?Set REV to the exact commit to examine}"
git archive "$REV" Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures | tar -x -C "$DEST"
unset R117_RAW_BASE
if test "$(git rev-parse "$REV")" = b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e; then export R117_RAW_BASE=1; fi
cat "$REPLAY/r1b117.rs" >> "$DEST/desktop/src/workspace/tests/pending.rs"
cd "$DEST"
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$PWD/target"
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
  cargo +1.100.1 test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- r1b117_ --nocapture --test-threads=1
)
```

Look for an entry of −0.1 after a transfer from Exterior walls or Find. Find should keep its prior text. Check that submitting 1 with Enter or Tab uses 1.0, that focus moves correctly, that a rebound digit stays text, and that undo restores the map. Compare the same-update results to the delayed controls at both scales. These are deterministic widget events, not keystrokes from a physical keyboard.
