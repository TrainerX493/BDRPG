#!/usr/bin/env bash
# Run from a clean checkout with cached pinned dependencies and a memory-limited scope.
# Pass the absolute path of a fresh private output directory on each run.
set -euo pipefail
umask 077
scratch=$(cd "$(dirname "$0")" && pwd)
out=${1:?pass a fresh absolute output path}
[[ "$out" == /* ]]
mkdir "$out" "$out/tmp"
export TMPDIR="$out/tmp" CARGO_TARGET_DIR="$out/target" CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2
head=$(git rev-parse HEAD)
[[ -z $(git --no-optional-locks status --porcelain) ]]
printf 'head=%s\n' "$head"
rustc --version
sha256sum examples/history_cost.rs Cargo.lock src/chunked.rs
(cd "$scratch" && sha256sum run.sh probe.rs)
cargo build --offline --quiet --locked --release --lib -p bdrpg -p editor-model
lib=$CARGO_TARGET_DIR/release
deps=()
for d in "$lib"/deps "$lib"/build/*/*/out; do
    if [[ -d "$d" ]]; then deps+=(-L "dependency=$d"); fi
done
{ sed '/^fn main(/,$d' examples/history_cost.rs; cat "$scratch/probe.rs"; } > "$out/combined.rs"
rustc --edition=2021 -O -C overflow-checks=yes -A dead_code --extern bdrpg="$lib/libbdrpg.rlib" \
  --extern editor_model="$lib/libeditor_model.rlib" "${deps[@]}" "$out/combined.rs" -o "$out/probe"
(cd "$out" && sha256sum combined.rs probe && ulimit -v 1048576 && ./probe && sha256sum fixture/project.json)
