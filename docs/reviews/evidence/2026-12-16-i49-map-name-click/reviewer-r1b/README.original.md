# Independent R1b edit-lifetime replay

Use a fresh disposable source copy with the repository’s locked Rust 1.100.1 dependencies. Run from this directory to verify the input:

```sh
sha256sum -c SHA256SUMS
```

Set `KIT` to this directory, `DEST` to a fresh empty scratch directory and `REV` to `de82bbd0dbf3eb9e7d611394565302498c557f70`. Run from the repository root:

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
replay = (kit / "session-edges.rs").read_bytes()
p.write_bytes(source.replace(anchor, replay + b"\n" + anchor, 1))
PY
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true CARGO_TARGET_DIR="$PWD/target"
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- \
    cargo +1.100.1 test --manifest-path desktop/Cargo.toml --locked --offline -- i49_repeat_ --test-threads=1 --nocapture
)
```

Both tests use actual widget events. They check stale Redo when a new project has the same map ID and original name, then batch a click release with text Undo. They also check that a Unicode blank rejected at release does not displace the next intended keyboard action.

These checks used temporary synthetic projects, not native project switching or physical typing. See the [R1 archive](../reviewer/README.md) for the previous failing pins.
