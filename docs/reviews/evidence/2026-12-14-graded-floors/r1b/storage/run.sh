#!/usr/bin/env bash
# Linux, from a clean review checkout. Set S to private reviewer scratch (with probe.rs and R1's unchanged probe as r1.rs).
# Set FIXTURE to the pinned R1b replay-fixture/legacy-lane. Use an offline toolchain and a 6 GiB scope.
set -euo pipefail
: "${S:?}" "${FIXTURE:?}"
export TMPDIR="$S" CARGO_TARGET_DIR="$S/build"
cargo test --offline --locked -p bdrpg --lib destination_version_tests
cargo test --offline --locked -p bdrpg --test create_project --test graded_project
cargo test --offline --locked -p editor-model --test session graded_copy
deps="$S/build/debug"
dirs=()
while read -r dir; do dirs+=(-L "dependency=$dir"); done < <(find "$deps" -type d \( -name deps -o -name out \))
for src in probe r1; do
    flags=("${dirs[@]}")
    for lib in bdrpg editor_model serde_json; do
        mapfile -t paths < <(find "$deps" -type f -name "lib$lib*.rlib")
        [[ "${#paths[@]}" == 1 && -f "${paths[0]}" ]]
        flags+=(--extern "$lib=${paths[0]}")
    done
    if [[ $src == r1 ]]; then flags+=(-C link-arg=-Wl,--wrap=fsync -C link-arg=-Wl,--wrap=renameat2); fi
    rustc --edition 2021 "${flags[@]}" "$S/$src.rs" -o "$S/$src"
    "$S/$src" "$S/$src-data" "$FIXTURE"
done
for file in "$FIXTURE/project.json" "$S/probe-data/lane/project.json" "$S/r1-data/fresh-lane/project.json"; do
    sha256sum <"$file"
done
cmp "$S/probe-data/lane/project.json" "$S/r1-data/fresh-lane/project.json"
