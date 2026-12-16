# Independent Map List replays

Use a fresh disposable source copy with the repository’s locked Rust 1.100.1 dependencies. Run from this directory to verify the two inputs:

```sh
sha256sum -c SHA256SUMS
```

Set `KIT` to this directory, `DEST` to a fresh empty scratch directory and `REV` to the exact git revision. Run from the repository root:

```sh
(
set -eu
: "${KIT:?Set KIT to the checked inputs}"
: "${DEST:?Set DEST to a fresh empty scratch directory}"
: "${REV:?Set REV to the source pin}"
git archive "$REV" Cargo.toml Cargo.lock rust-toolchain.toml src crates/editor-model desktop fixtures | tar -x -C "$DEST"
cd "$DEST"
python3 -IB - "$KIT" <<'PY'
from pathlib import Path
import sys
kit = Path(sys.argv[1])
p = Path("desktop/src/workspace.rs")
source = p.read_bytes()
anchor = b"    /// Opens the context menu of the map row"
assert source.count(anchor) == 1
replay = (kit / "name-history.rs").read_bytes()
p.write_bytes(source.replace(anchor, replay + b"\n" + anchor, 1))
PY
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$PWD/target"
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- \
    cargo +1.100.1 test --manifest-path desktop/Cargo.toml --locked --offline -- i49_r1_name_history --test-threads=1 --nocapture
)
```

Compare the text Undo draft, committed name and dirty state at both scales, not only the test status. On the base `4ea4d8f2`, the cross-project case restores Gate. On R1 `7d967fd5`, it instead commits the other project's cancelled draft. The same-project repeat prints an inherited bug on both pins. The probe uses temporary projects and checks that disk bytes remain unchanged.

For the additional row controls, use `row-controls.rs` and filter `i49_r1_` in a **different** disposable copy. It checks real grouped and split widget events, focus, row identity, undo, exact heights and a synthetic save. These are widget inputs, not physical or unrestricted native-device tests.
