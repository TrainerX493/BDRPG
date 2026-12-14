#!/usr/bin/env bash
# Run against the candidate only, with the kernel built in CARGO_TARGET_DIR.
set -euo pipefail
umask 077
lib="$CARGO_TARGET_DIR/release"
deps=()
for d in "$lib"/deps "$lib"/build/*/*/out; do
    if [[ -d "$d" ]]; then deps+=(-L "dependency=$d"); fi
done
out=${1:?pass a fresh absolute path}
[[ "$out" == /* ]]
mkdir "$out"
for kind in node boundary edge; do
    case "$kind" in
        node) rule='/impl Bucketed for NodeId {/,/^}/s/>> 5/>> 7/' ;;
        boundary) rule='/impl Bucketed for BoundaryId {/,/^}/s/>> 5/>> 7/' ;;
        edge) rule='s/band(x, z, 2)/band(x, z, 3)/' ;;
    esac
    { echo 'pub use bdrpg::{dungeon, spatial};'; echo 'mod chunked {'; sed "$rule" src/chunked.rs; echo '}'; } > "$out/$kind.rs"
    rustc --edition=2021 -A dead_code --test -C overflow-checks=yes --extern bdrpg="$lib/libbdrpg.rlib" "${deps[@]}" "$out/$kind.rs" -o "$out/$kind"
    if "$out/$kind" --quiet > "$out/$kind.log" 2>&1; then echo "survived $kind"; exit 1; fi
    echo "$kind:"; grep -E 'FAILED|test result:' "$out/$kind.log"
    grep -q '5 passed; 1 failed' "$out/$kind.log"
done
