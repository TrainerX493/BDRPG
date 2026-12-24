#!/usr/bin/env bash
# run.sh BIN_DIR CARDINAL OUT BEFORE_SHA AFTER_SHA [CASE...]: every case at every size on both builds, two at a time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 project=$2 out=$3
for stamp in "before $4" "after $5"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
shift 5
cases=${*:-focus resume reload input}
for size in 1280x720 1366x768; do
    for scale in 1 1.5; do
        for case in $cases; do
            for side in before after; do
                python3 "$here/drive.py" "$bin/editor-$side" "$project" "$out/$side/$size@$scale/$case" "$size" "$scale" "$case" &
            done
            wait -n && wait -n
        done
    done
done
