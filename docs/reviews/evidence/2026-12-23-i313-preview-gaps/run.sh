#!/usr/bin/env bash
# run.sh BIN_DIR STRATA CULVERT DOORS OUT BEFORE_SHA AFTER_SHA: every case on both builds
# (editor-before, editor-after), four editors at a time. DOORS is the project in fixture/.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 strata=$2 culvert=$3 doors=$4 out=$5
for stamp in "before $6" "after $7"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
check() {
    python3 "$here/../../../../tools/native-check.py" "$bin/editor-$1" "$2" "$out/$3" "${@:4}" >/dev/null || echo "$3 did not pass"
}
export -f check; export here bin out
steps="--steps $here/steps.py --size 1366x768"
mkdir -p "$out"
for side in before after; do
    for scale in 1 1.5; do
        echo "$side $strata strata@$side-$scale $steps --scale $scale"
        echo "$side $culvert culvert@$side-$scale $steps --scale $scale"
    done
    for map in 1 2 3 4 5 6 7 8 11; do
        echo "$side $doors door@$side-map$map $steps -- --map $map"
    done
    echo "$side $doors corridor@$side-map9 $steps -- --map 9"
    echo "$side $doors beside@$side-map10 $steps -- --map 10"
done > "$out/cases"
echo "after $strata standard@after-1 --size 1366x768" >> "$out/cases"
echo "after $strata standard@after-1.5 --size 1366x768 --scale 1.5" >> "$out/cases"
xargs -P 4 -I{} bash -c 'check {}' < "$out/cases"
rm "$out/cases"
