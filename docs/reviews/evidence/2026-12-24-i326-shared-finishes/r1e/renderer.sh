set -eu
root="${CARGO_TARGET_DIR}/release/build"
work=$(mktemp -d)
cp -r desktop/src/preview/{scene,scene.rs,pose.rs} "$work"
cat "$(dirname "$0")/wall.rs" >> "$work/scene.rs"
sed -e '/fn main() {/a\    scene::verify_wall();' -e '/e.push(Edit::PaintFinish/i\        if cell_mm==2029 \&\& std::env::var_os("FILL").is_some(){e.push(Edit::Paint(N(6), Cell::new(x+1,-1,3)));}' -e 's/if x == 1 \&\& name == "edge"/if cell_mm==2029 \&\& name=="edge"/' docs/reviews/evidence/2026-12-24-i326-shared-finishes/r1d/check.rs > "$work/check.rs"
echo "$work"
cd "$work"
args=()
while IFS= read -r -d '' path; do args+=(-L "dependency=$path"); done < <(find "$root" -type d -name out -print0)
for name in bevy_egui bdrpg; do
    lib=$(find "$root/$name" -name "lib${name}*.rlib" -printf '%T@ %p\n' | sort -rn | sed -n '1s/^[^ ]* //p')
    args+=(--extern "$name=$lib")
done
rustc --edition 2021 -C opt-level=1 "${args[@]}" check.rs -o check
./check > open
magick 2029.ppm -strip open.png
FILL=1 ./check > filled
magick 2029.ppm -strip filled.png
cat open |head -1
grep -A2 'cell_mm=2029' open filled
