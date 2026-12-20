# R1c navigation, cancellation and units replay

These diagnostics print observations. An exit code alone does not establish a pass.

Run from this directory with `REPLAY` set to an unused empty private directory outside the repository:

```sh
(
: "${REPLAY:?Set REPLAY to an empty private directory}"
test -d "$REPLAY" || exit 1
set -eC
for i in r1c117_nav.rs r1c117_cancel.rs r1c117_layout.rs r1c117.rs r1c117_tick.rs r1c117_guides.rs; do
sed '1,/^```rust$/d; /^```$/,$d' "$i.md" > "$REPLAY/$i"
printf '%s  %s\n' "$(sed -n 's/^R1c input. SHA-256: `\([0-9a-f]\{64\}\)`.*/\1/p' "$i.md")" "$REPLAY/$i" | sha256sum -c -
done
)
```

From the source checkout, for each of `b80ad6d1`, `1fc4fc0c`, `150b4381` and the proposed correction, use a fresh disposable directory `DEST` outside all checkouts. Pin the revision as `REV`. Use the project's locked offline toolchain.

```sh
(
set -eu
: "${DEST:?Set DEST to a fresh empty disposable directory}"
: "${REV:?Set REV to the exact commit to examine}"
git archive "$REV" Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures | tar -x -C "$DEST"
unset R117_RAW_BASE
if test "$(git rev-parse "$REV")" = b80ad6d1ebe1f6b412776f7f234a4d7dbf2b180e; then export R117_RAW_BASE=1; fi
target="$DEST/desktop/src/workspace/tests/pending.rs"
cat "$REPLAY/r1c117_nav.rs" "$REPLAY/r1c117_cancel.rs" >> "$target"
case "$(git rev-parse "$REV")" in
  b80ad6d1*|1fc4fc0c*) ;;
  *)
    cat "$REPLAY/r1c117_layout.rs" "$REPLAY/r1c117.rs" >> "$target"
    cat "$REPLAY/r1c117_tick.rs" >> "$DEST/desktop/src/workspace/elevation.rs"
    cat "$REPLAY/r1c117_guides.rs" >> "$DEST/desktop/src/preview/scene.rs"
    ;;
esac
cd "$DEST"
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$PWD/target"
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
  cargo +1.100.1 test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- r1c117_ --nocapture --test-threads=1
)
```

The [navigation input](r1c117_nav.rs.md) checks distinct Tab presses. Compare forward/forward, forward/reverse and reverse/reverse against the split controls. With two forward presses, Space should change Smooth for new floors, not Exterior walls, with no map revision. In the [cancel input](r1c117_cancel.rs.md), 1 followed by Escape should preserve Floor at 0.4. The shortcut pressed before release remains a separate control.

The [layout](r1c117_layout.rs.md) and [dispatch](r1c117.rs.md) inputs cover timing and focus, including held-click and drag cases. The [tick sweep](r1c117_tick.rs.md) and [wall guide controls](r1c117_guides.rs.md) check conversion and guide geometry. These are deterministic widget events, not physical typing or a fresh OS input test. Compare each run against the independent report and the correction record.
