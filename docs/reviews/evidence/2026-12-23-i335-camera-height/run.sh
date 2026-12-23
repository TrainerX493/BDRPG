#!/usr/bin/env bash
# run.sh BIN_DIR FIXTURE ABBEY OUT BEFORE_SHA AFTER_SHA: every case on both builds (editor-before,
# editor-after), four editors at a time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 fixture=$2 abbey=$3 out=$4
for stamp in "before $5" "after $6"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
{
    for size in 1280x720 1366x768; do
        for scale in 1 1.5; do echo "$size $scale heights $fixture heights"; echo "$size $scale title_hint $fixture title_hint"; done
    done
    echo "1366x768 1 walk $fixture walk:RUUUUULLUUUUUR"
    echo "1366x768 1 abbey $abbey walk:UUUUUUU"
    echo "1366x768 1 input $fixture input"
    echo "1366x768 1 dismiss $fixture dismiss"
} | while read -r size scale name project case; do
    for side in before after; do
        [[ $side$case == before@(dismiss|title_hint) ]] && continue
        echo "$here/drive.py $bin/editor-$side $project $out/$size@$scale/$side/$name $side $size $scale $case"
    done
done | xargs -P 4 -L 1 python3
