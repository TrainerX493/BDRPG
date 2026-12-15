#!/bin/bash
# Usage: from a clean checkout, set P, TMPDIR, CARGO_TARGET_DIR and FIXTURE, then run after stock tests.
set -eu
dirs=()
while read -r dir; do dirs+=(-L "dependency=$dir"); done < <(find "$CARGO_TARGET_DIR/debug" -type d \( -name out -o -name deps \))
rlib() { find "$CARGO_TARGET_DIR/debug" -name "lib$1*.rlib" -type f; }
rustc --edition 2021 "${dirs[@]}" --extern "bdrpg=$(rlib bdrpg)" --extern "serde_json=$(rlib serde_json)" --extern "editor_model=$(rlib editor_model)" -C link-arg=-Wl,--wrap=fsync -C link-arg=-Wl,--wrap=renameat2 "$P/probe.rs" -o "$P/probe"
"$P/probe" "$P/$1" "$FIXTURE"
sha256sum "$P/$1/fresh-lane/project.json" "$FIXTURE/project.json" "$P/probe.rs" "$P/run.sh"
