set -euo pipefail
export SLOT="$(pwd)"
export WT=$WORKTREE_STEM
export CARGO_HOME="$HOME/.cache/bdrpg/cargo" RUSTUP_HOME="$HOME/.cache/bdrpg/rustup"
export PATH="$CARGO_HOME/bin:$PATH"
export CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
pin=1.100.1
exec 8>"$SLOT/slot.lock"
flock -n 8
guarded() { systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
one() {
 local key=$1
 shift
 (export CARGO_TARGET_DIR="$SLOT/flow/${key:0:1}"
 cd "$WT-${key:0:1}/desktop"
 guarded python3 "$SLOT/flow.py" "$key" "$@")
}
pair() { one "$1-D" "${@:2}"; one "$1-R" "${@:2}"; }


test ! -e "$SLOT/flow"
sha256sum --check freeze.sha256
one A-build-D
pair A-after
one B-build-D
pair B-after
one B-fmt-D
pair B-check
sha256sum --check freeze.sha256
