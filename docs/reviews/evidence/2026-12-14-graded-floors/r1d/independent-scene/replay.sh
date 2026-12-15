#!/bin/bash
set -euo pipefail
umask 077
test "$(git rev-parse HEAD)" = 73958d1ac9c7d2cc64c04b100cf22e28165a8de9
test "$(git rev-parse 'HEAD^{tree}')" = a9f3835f00066bd7c50b2553aaae4805c2b273a4
proof=$(realpath "$(dirname "$0")")
past=$(realpath "$1")
(cd "$past"; sha256sum -c SHA256SUMS)
scratch=$(mktemp -d "$proof/../scene.XXXXXX")
mkdir "$scratch/src"
cp -R desktop/src/preview/{scene.rs,scene} "$scratch/src/"
sed -e 's/^name = "bdrpg-editor"$/name = "grade-scene-r1d-independent"/' -e "s|path = \"\.\.|path = \"$PWD|g" desktop/Cargo.toml > "$scratch/Cargo.toml"
sed 's/^name = "bdrpg-editor"$/name = "grade-scene-r1d-independent"/' desktop/Cargo.lock > "$scratch/Cargo.lock"
for file in "$past/scene.rs.txt" "$proof/probe.rs.txt"; do
    cp "$file" "$scratch/src/main.rs"
    sha256sum "$scratch/src/main.rs" | cut -d ' ' -f 1
    cargo run --release --offline --locked --manifest-path "$scratch/Cargo.toml" --target-dir "$PWD/desktop/target"
    cmp "$file" "$scratch/src/main.rs"
done
cmp desktop/src/preview/scene.rs "$scratch/src/scene.rs"
cmp desktop/src/preview/scene/grade_walls.rs "$scratch/src/scene/grade_walls.rs"
