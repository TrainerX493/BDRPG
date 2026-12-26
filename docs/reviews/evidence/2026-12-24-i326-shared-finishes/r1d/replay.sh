#!/usr/bin/env bash
# Run from the repository root after a clean release Desktop build.
set -euo pipefail
probe=$(cd "$(dirname "$0")" && pwd)
root=$(realpath "${CARGO_TARGET_DIR:-$PWD/desktop/target}/release/build")
work=$(mktemp -d)
echo "Output in $work"
cp -r desktop/src/preview/{scene,scene.rs,pose.rs} "$work"
cp "$probe/check.rs" "$probe/roof.rs" "$work"
cd "$work"
args=()
while IFS= read -r -d '' path; do args+=(-L "dependency=$path"); done < <(find "$root" -type d -name out -print0)
for name in bevy_egui bdrpg; do
    lib=$(find "$root/$name" -name "lib${name}*.rlib" -printf '%T@ %p\n' | sort -rn | sed -n '1s/^[^ ]* //p')
    args+=(--extern "$name=$lib")
done
for name in check roof; do
    rustc --edition 2021 -C opt-level=1 "${args[@]}" "$name.rs" -o "$name"
    "./$name" | tee "$name.txt"
done
for file in *.ppm; do magick "$file" -strip "${file%.ppm}.png"; done
if [ "${1:-}" = --check ]; then
    grep -A2 '^cell_mm=2001 x=1 ' check.txt | grep -q 'edge void between filled neighbors: 0 rows'
    grep -A2 '^cell_mm=2000 x=1 ' check.txt | grep -q 'edge void between filled neighbors: 0 rows'
fi
