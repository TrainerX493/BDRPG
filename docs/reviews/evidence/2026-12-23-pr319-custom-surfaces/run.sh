#!/usr/bin/env bash
# run.sh BIN_DIR OUT BEFORE_SHA AFTER_SHA: every case on both builds (editor-before,
# editor-after), four editors at a time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 out=$2
for stamp in "before $3" "after $4"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
{
    for size in 1280x720 1366x768; do
        for scale in 1 1.5; do echo "$size $scale surface"; done
    done
    echo "1366x768 1 long"
    echo "1366x768 1 input"
} | while read -r size scale case; do
    fixture=$here/fixture; [[ $case != long ]] || fixture+=-long
    for side in before after; do
        [[ $side$case == beforelong ]] && continue
        echo "$here/drive.py $bin/editor-$side $fixture $out/$size@$scale/$side/$case $side $size $scale $case"
    done
done | xargs -P 4 -L 1 python3
