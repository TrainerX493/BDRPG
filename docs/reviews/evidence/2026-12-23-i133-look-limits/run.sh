#!/usr/bin/env bash
# run.sh BIN_DIR OUT BEFORE_SHA AFTER_SHA: every case on editor-before and editor-after, two at a time.
# Run from the repository root. OUT must not exist.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd) bin=$1 out=$2
fixture=$here/../2026-12-23-i335-camera-height/fixture
for stamp in "before $3" "after $4"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
for size in 1366x768 1280x720; do
    for scale in 1 1.5; do
        for side in before after; do
            mkdir -p "$out/$size@$scale/$side"
            for case in same look menu limits wall taps key; do
                [[ $side/$case == before/@(limits|wall|taps|key) ]] && continue
                [[ $case == @(wall|taps|key) && $size@$scale != 1366x768@1 ]] && continue
                echo "$bin/editor-$side $fixture $out/$size@$scale/$side/$case --steps $here/steps.py --size $size --scale $scale"
            done
        done
    done
done | xargs -P 2 -L 1 python3 tools/native-check.py | grep -v ' \.\.\.$' || true
failed=$(grep -L '"status": "passed"' "$out"/*/*/*/result.json || true)
[[ -z $failed ]] || { echo "not passed: $failed" >&2; exit 1; }
echo "every run passed"
