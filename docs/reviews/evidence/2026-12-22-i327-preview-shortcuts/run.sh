#!/usr/bin/env bash
# run.sh BIN_DIR ABBEY OUT BEFORE_SHA AFTER_SHA: every case on both builds, up to three editors at a time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 abbey=$2 out=$3
for stamp in "before $4" "after $5"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
{
    for size in 1280x720 1366x768; do for scale in 1 1.5; do
        for case in before:stills after:stills before:by_button before:one_by_one after:by_button after:by_key after:one_by_one after:rebind; do
            echo "${case%:*} ${case#*:} $size $scale"
        done
    done; done
    echo "after typing 1366x768 1"
    echo "after running 1366x768 1"
    echo "before input_check 1366x768 1"
    echo "after input_check 1366x768 1"
} | xargs -P3 -L1 bash -c 'python3 "$0/drive.py" "$1/editor-$4" "$2" "$3/$4/$6-$7/$5" "$5" "$6" "$7"' "$here" "$bin" "$abbey" "$out"
