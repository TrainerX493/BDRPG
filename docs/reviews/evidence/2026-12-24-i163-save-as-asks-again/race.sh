#!/usr/bin/env bash
# race.sh CLONE [before]: build race.rs in a disposable clone and run it under strace, which holds renames back.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
cd "$1"
cp "$here/race.rs" crates/editor-model/tests/
[ "${2:-}" != before ] || export RUSTFLAGS="--cfg before"
binary=$(cargo test --locked --offline -p editor-model --test race --no-run --message-format=json 2>/dev/null |
    python3 -Ic 'import json, sys
print(*(m["executable"] for m in map(json.loads, sys.stdin) if m.get("executable") and m["target"]["name"] == "race"))')
race() {
    echo "== $1 held back"
    strace -f -qq -o /dev/null -e "trace=$1" -e "inject=$1:delay_enter=2000000" "$binary" saves_that_meet --ignored --nocapture |
        grep -v '^$\|^running\|^test '
}
# Save renames with renameat. On master, Save As uses rename, so it isn't held back here.
FIRST_ONLY=1 race renameat,renameat2
race rename,renameat,renameat2
echo "== nothing held back, 20,000 tries"
"$binary" a_file_that_appears --ignored --nocapture | grep -v '^$\|^running\|^test '
rm crates/editor-model/tests/race.rs
