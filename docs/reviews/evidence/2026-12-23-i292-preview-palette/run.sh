#!/usr/bin/env bash
# run.sh BIN_DIR FIXTURE ABBEY BRIDGE OUT BEFORE_SHA AFTER_SHA: every case on both builds
# (editor-before, editor-after), four editors at a time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 fixture=$2 abbey=$3 bridge=$4 out=$5
tours=$here/../../../../fixtures
for stamp in "before $6" "after $7"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
for side in before after; do
    mkdir -p "$out/$side"
    for size in 1280x720 1366x768; do
        for scale in 1 1.5; do
            echo "python3 $here/drive.py $bin/editor-$side $fixture $out/$side/look-$size@$scale $size $scale look:RRRR"
        done
    done
    echo "python3 $here/drive.py $bin/editor-$side $fixture $out/$side/input 1366x768 1 input"
    echo "bash $here/tour.sh $bin/editor-$side $abbey $tours/abbey-tour.json $out/$side/tour-abbey dark 1"
    echo "bash $here/tour.sh $bin/editor-$side $bridge $tours/bridge-tour.json $out/$side/tour-bridge dark 1"
    echo "bash $here/tour.sh $bin/editor-$side $abbey $tours/abbey-tour.json $out/$side/tour-abbey-light light 1.5"
done | xargs -P 4 -I{} bash -c '{}'
