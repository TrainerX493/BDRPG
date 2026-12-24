#!/usr/bin/env bash
# run.sh BEFORE_EDITOR AFTER_EDITOR PROJECT OUT: the save on both sides, with and without a failed sync.
# Every run happens in OUT/run, so the paths in the pictures match, and is then renamed.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); project=$(realpath "$3"); mkdir -p "$4"; out=$(realpath "$4")
cc -shared -fPIC -Wall -Werror -o "$out/failsync.so" "$here/failsync.c" -ldl
check() {
    printf '#!/bin/sh\nLD_PRELOAD="%s" FAILSYNC_DIR="%s" exec "%s" "$@"\n' "$3" "$out/run/projectx" "$2" > "$out/editor.sh"
    chmod +x "$out/editor.sh"
    python3 "$here/../../../../tools/native-check.py" "$out/editor.sh" "$project" "$out/run" --steps "$here/steps.py" --size 1366x768 | tail -2
    mv "$out/run" "$out/$1"
}
for side in before after; do
    editor=$(realpath "$1"); shift
    check "$side-unconfirmed" "$editor" "$out/failsync.so"
    check "$side-confirmed" "$editor" ""
done
