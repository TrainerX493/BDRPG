#!/usr/bin/env bash
# Run in a clean, detached SC-1 checkout with the archived R1c source beside this file.
set -euo pipefail
umask 077
test "$(git rev-parse HEAD)" = 94b4614e8b982172823cf9a235ef616fba1ec297
test "$(git rev-parse 'HEAD^{tree}')" = c386fff386ae6adab4e5f6430029cd280948fdd6
test "$(git rev-parse HEAD^)" = 5679293a65d02e9c6f0bb827dcc42a39bdfb783e
test "$(git diff-tree --no-commit-id --name-only -r HEAD)" = desktop/src/preview/scene.rs
test -z "$(git status --porcelain)"
test -z "$(git branch --show-current)"
probe=$(realpath "$(dirname "$0")")
(cd "$probe"; printf '%s  %s\n' 10856e803672497ebd007dc6521e232e5a6658d9459679d22faf6800c50df1dc scene.rs.txt | sha256sum -c -)
scratch=$(mktemp -d "$probe/../run/oracle.XXXXXX")
mkdir "$scratch/src"
cp "$probe/scene.rs.txt" "$scratch/src/main.rs"
cp -R desktop/src/preview/{scene.rs,scene} "$scratch/src/"
sed -e 's/^name = "bdrpg-editor"$/name = "grade-scene-r1c-oracle"/' -e "s|path = \"\.\.|path = \"$PWD|g" desktop/Cargo.toml > "$scratch/Cargo.toml"
sed 's/^name = "bdrpg-editor"$/name = "grade-scene-r1c-oracle"/' desktop/Cargo.lock > "$scratch/Cargo.lock"
cargo run --release --offline --locked --manifest-path "$scratch/Cargo.toml" --target-dir "$PWD/desktop/target" | tee "$scratch/summary.txt"
grep -F 'frames: 552, wall: 39256212, former_notch: [7048, 6814, 8829, 8159], floor: [1610215, 1656364], flat: 1434565, base_edge: 0, rounding: 290, errors: 0 }; low-angle cutoffs=720' "$scratch/summary.txt" >/dev/null
grep -Fx 'authored opening/door/wall=6; transverse underpass walks=12' "$scratch/summary.txt" >/dev/null
cmp "$probe/scene.rs.txt" "$scratch/src/main.rs"
cmp desktop/src/preview/scene.rs "$scratch/src/scene.rs"
cmp desktop/src/preview/scene/grade_walls.rs "$scratch/src/scene/grade_walls.rs"
test "$(git rev-parse HEAD)" = 94b4614e8b982172823cf9a235ef616fba1ec297
test -z "$(git status --porcelain)"
