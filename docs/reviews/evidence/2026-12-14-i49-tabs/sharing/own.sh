#!/usr/bin/env bash
# Run from a clean checkout inside the memory-limited scope with the pinned toolchain.
set -euo pipefail
umask 077
here=$(cd "$(dirname "$0")" && pwd)
out=${1:?pass a fresh absolute output path}
[[ "$out" == /* ]]
mkdir "$out" "$out/tmp"
export TMPDIR="$out/tmp" CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$out/target}" CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2
rustc --version
sha256sum examples/history_cost.rs Cargo.lock src/chunked.rs
(cd "$here" && sha256sum own.sh own.rs)
cargo build --offline --quiet --locked --release --lib -p bdrpg
lib=$CARGO_TARGET_DIR/release
deps=()
for d in "$lib"/deps "$lib"/build/*/*/out; do
    if [[ -d "$d" ]]; then deps+=(-L "dependency=$d"); fi
done
{ sed '/^fn main(/,$d' examples/history_cost.rs; cat "$here/own.rs"; } > "$out/combined.rs"
rustc --edition=2021 -O -C overflow-checks=yes -A dead_code --extern bdrpg="$lib/libbdrpg.rlib" \
    "${deps[@]}" "$out/combined.rs" -o "$out/probe"
(cd "$out" && sha256sum combined.rs probe && ulimit -v 1048576 && ./probe)
