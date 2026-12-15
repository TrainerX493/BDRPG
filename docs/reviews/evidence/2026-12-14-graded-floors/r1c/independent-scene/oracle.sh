#!/usr/bin/env bash
set -euo pipefail
umask 077
test "$(git rev-parse HEAD)" = 5679293a65d02e9c6f0bb827dcc42a39bdfb783e
probe=$(realpath "$(dirname "$0")")
scratch=$(mktemp -d "$probe/../run/oracle.XXXXXX")
mkdir "$scratch/src"
cp "$probe/scene.rs.txt" "$scratch/src/main.rs"
cp -R desktop/src/preview/{scene.rs,scene} "$scratch/src/"
sed -e 's/^name = "bdrpg-editor"$/name = "grade-scene-r1c-oracle"/' -e "s|path = \"\.\.|path = \"$PWD|g" desktop/Cargo.toml > "$scratch/Cargo.toml"
sed 's/^name = "bdrpg-editor"$/name = "grade-scene-r1c-oracle"/' desktop/Cargo.lock > "$scratch/Cargo.lock"
cargo run --release --offline --locked --manifest-path "$scratch/Cargo.toml" --target-dir "$PWD/desktop/target"
