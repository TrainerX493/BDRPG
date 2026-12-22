#!/usr/bin/env bash
# run.sh BIN_DIR ABBEY CULVERT OUT BEFORE_SHA AFTER_SHA: every case on both builds (editor-before, editor-after), two sides at a time.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); bin=$1 abbey=$2 culvert=$3 out=$4
for stamp in "before $5" "after $6"; do
    read -r side sha <<< "$stamp"
    grep -qa "$sha" "$bin/editor-$side" || { echo "editor-$side was not built from $sha" >&2; exit 1; }
done
case_() { # name project case
    for side in before after; do
        python3 "$here/drive.py" "$bin/editor-$side" "$2" "$out/$side/$1" "$3" &
    done
    wait -n && wait -n
}
case_ menu "$abbey" menu
case_ compact "$abbey" compact
case_ abbey "$abbey" walk:UUUUUUU
case_ culvert "$culvert" walk:RUUUUUUUULUUU
case_ open "$abbey" open
case_ hold "$abbey" hold
case_ input "$abbey" input
