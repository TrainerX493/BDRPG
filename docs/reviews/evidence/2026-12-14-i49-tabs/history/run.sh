#!/usr/bin/env bash
# From the repo root, inside a memory cap; see README.md.
set -euo pipefail
umask 077
[[ -z $(git --no-optional-locks status --porcelain) ]]
printf 'head=%s utc=%s\n' "$(git rev-parse HEAD)" "$(date -u +%FT%TZ)"
rustc --version
here=$(cd "$(dirname "$0")" && pwd -P)
tmp=$(mktemp -d)
trap 'rm -f -- "$tmp"/{combined.rs,probe,project.json}; rmdir -- "$tmp"' EXIT
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to an absolute scratch directory}"
[[ "$CARGO_TARGET_DIR" == /* ]]
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true
cargo build --quiet --locked --offline --release --lib -p bdrpg -p editor-model
{ sed '/^fn main(/,$d' examples/history_cost.rs; cat "$here/probe.rs"; } > "$tmp/combined.rs"
lib=$CARGO_TARGET_DIR/release
deps=()
for d in "$lib"/deps "$lib"/build/*/*/out; do
    if [[ -d "$d" ]]; then deps+=(-L "dependency=$d"); fi
done
rustc --edition=2021 -O -A dead_code --extern bdrpg="$lib/libbdrpg.rlib" \
    --extern editor_model="$lib/libeditor_model.rlib" "${deps[@]}" \
    "$tmp/combined.rs" -o "$tmp/probe"
sha256sum examples/history_cost.rs Cargo.lock
(cd "$here" && sha256sum run.sh probe.rs)
cd "$tmp"
sha256sum combined.rs probe
ulimit -v 1048576
for n in 1 4 8; do
    ./probe prepare "$n" .
    hash=$(sha256sum project.json)
    printf 'maps=%s %s\n' "$n" "$hash"
    ./probe ordinary "$n" .
    if [[ $n == 8 ]]; then ./probe bands "$n" .; fi
    [[ $(sha256sum project.json) == "$hash" ]]
    rm -- project.json
done
echo 'checked=all manifests=unchanged'
