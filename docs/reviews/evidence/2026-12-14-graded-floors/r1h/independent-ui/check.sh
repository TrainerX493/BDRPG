#!/bin/bash
set -euo pipefail
umask 077
A=$1
W=$2
P=$(dirname "$(realpath "$0")")
cd "$(git rev-parse --show-toplevel)"
test "$(git rev-parse HEAD^{tree})" = 94fadb1f4444e45d3e0fad0a976aa14d4ef9d8ac
test -z "$(git --no-optional-locks status --porcelain)"
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$W/tmp"
mkdir -p "$TMPDIR" "$W/raw"
run() {
  local title=$1
  shift
  local status=0
  date -u +"%T $title start"
  test ! -e "$W/raw/$title.log"
  "$@" > "$W/raw/$title.log" 2>&1 || status=$?
  if [[ $status -gt 0 ]]; then tail -45 "$W/raw/$title.log"; fi
  date -u +"%T $title end $status"
  return "$status"
}
probe() {
  CARGO_TARGET_DIR="$PWD/desktop/target" cargo test --manifest-path "$W/probe/desktop/Cargo.toml" --locked --offline -- "$@" --test-threads 1 --nocapture
}
case "$3" in
  first)
    run stage python3 -I "$P/stage.py" "$A" "$W/probe"
    run first probe grade_h_first grade_g_pending_fill grade_g_hover grade_g_absolute
    ;;
  keyboard)
    run frozen probe review_r1c_ check_r1d_ indep_ workspace::tests::boundaries workspace::tests::adapter
    run compare python3 -I "$A/r1f/keyboard/compare.py" "$A/r1e/independent-ui" "$W/raw/frozen.log"
    run keys probe workspace::tests::r1f_ grade_g_keys
    ;;
  target)
    run extend python3 -I "$P/extend.py" "$W/probe"
    run supplement probe grade_h_edges grade_h_capacity grade_h_repeat
    run layout probe grade_g_geometry grade_g_limits
    ;;
  stock)
    run core tools/verify.sh
    run fmt cargo fmt --manifest-path desktop/Cargo.toml -- --check
    run lint cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
    run debug cargo test --manifest-path desktop/Cargo.toml --locked --offline
    run build cargo build --manifest-path desktop/Cargo.toml --release --locked --offline
    sha256sum desktop/target/release/bdrpg-editor
    run desktop tools/verify-desktop.sh
    ;;
esac
git diff --check a553bb85db7043ac52cc24bfbee22d78d5fda7a0..HEAD
test -z "$(git --no-optional-locks status --porcelain)"
