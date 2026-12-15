#!/bin/bash
set -euo pipefail
P=$(dirname "$(realpath "$0")")
archive=$1
work=$2
test "$(git rev-parse HEAD)" = eaf915fa10726845b3618fd4fa2c44d41ef95265
test "$(git rev-parse HEAD^{tree})" = 3ab067945d45f73870fbe3d44df8ae885071b6c2
test -z "$(git status --porcelain)"
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$work/tmp"
mkdir -p "$TMPDIR"
run() {
    local step=$1;shift
    date -u +"%T $step start"
    local status=0
    "$@" > "$work/$step.log" 2>&1 || status=$?
    if [[ "$status" -gt 0 ]]; then tail -22 "$work/$step.log"; fi
    date -u +"%T $step end status=$status"
    return "$status"
}
if [[ ${3:-} != extra ]]; then
    run stage python3 -I "$P/stage.py" "$archive" "$work/stage"
    run core bash tools/verify.sh
    run format cargo fmt --manifest-path desktop/Cargo.toml -- --check
    run lint cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked --offline -- -D warnings
    run debug cargo test --manifest-path desktop/Cargo.toml --locked --offline
    run release cargo build --manifest-path desktop/Cargo.toml --release --locked --offline
    sha256sum desktop/target/release/bdrpg-editor
    run desktop bash tools/verify-desktop.sh
fi
export CARGO_TARGET_DIR="$PWD/desktop/target"
probe() {
    cargo test --manifest-path "$work/stage/desktop/Cargo.toml" --locked --offline -- "$@" --test-threads 1 --nocapture
}
run independent probe workspace::tests::ux_probe
run frozen probe review_r1c_ check_r1d_ indep_ workspace::tests::boundaries workspace::tests::adapter
run compare python3 -I "$archive/r1f/keyboard/compare.py" "$archive/r1e/independent-ui" "$work/frozen.log"
run additional probe workspace::tests::r1f_
git diff --check master..HEAD
test -z "$(git status --porcelain)"
