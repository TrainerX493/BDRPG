# R1e independent replay

The [widget replay](r1e117.rs.md) exercises 96 cancellation cases and 144 focus transfers at a synthetic 120 Hz. The [guide sampler](r1e117_rows.py.md) checks rows from the published Preview captures against the packaged projection.

Run from this directory with `REPLAY` set to an unused empty private directory outside the repository:

```sh
(
: "${REPLAY:?Set REPLAY to an empty private directory}"
test -d "$REPLAY" || exit 1
set -eC
i=r1e117.rs
sed '1,/^```rust$/d; /^```$/,$d' "$i.md" > "$REPLAY/$i"
printf '%s  %s\n' "$(sed -n 's/^R1e input. SHA-256: `\([0-9a-f]\{64\}\)`.*/\1/p' "$i.md")" "$REPLAY/$i" | sha256sum -c -
i=r1e117_rows.py
sed '1,/^```python$/d; /^```$/,$d' "$i.md" > "$REPLAY/$i"
printf '%s  %s\n' "$(sed -n 's/^R1e input. SHA-256: `\([0-9a-f]\{64\}\)`.*/\1/p' "$i.md")" "$REPLAY/$i" | sha256sum -c -
)
```

From a clean BDRPG checkout, set `DEST` to another unused, empty directory outside all checkouts. Use the project's locked offline toolchain.

```bash
(
set -euo pipefail
: "${DEST:?Set DEST to a fresh empty disposable directory}"
: "${REPLAY:?Set REPLAY to the extracted inputs}"
git archive f8d30eb66b1ddd857a077a91a732fde8766625ea Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures | tar -x -C "$DEST"
cat "$REPLAY/r1e117.rs" >> "$DEST/desktop/src/workspace/tests/pending.rs"
cd "$DEST"
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$PWD/target"
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
  cargo +1.100.1 test --manifest-path desktop/Cargo.toml --locked --offline --bin bdrpg-editor -- r1e117_ --nocapture --test-threads=1
)
```

Inspect the tool, height, text and revision as well as the test result. Compare the same input with either one or two passes at each scale. The updates are deterministic widget inputs, not a recording of live typing.

For the guide check, use Python 3 with Pillow. Set `PACKET` to the `branch-p2-i28-elevation-units` directory of the evidence commit `510c79ce718509bcd38510d69bcfa39663ea43fb`, linked in the review summary.

```sh
python3 -IB "$REPLAY/r1e117_rows.py" "$PACKET"
```

The public replay uses 52 marks at x=1105 and 1616 on the rulers, and x=1089 on the short grades. Use the exact evidence files rather than recaptured PNGs. The optional extra input is not required.
