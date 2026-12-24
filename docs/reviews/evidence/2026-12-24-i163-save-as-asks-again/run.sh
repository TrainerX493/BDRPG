#!/usr/bin/env bash
# run.sh BEFORE_EDITOR AFTER_EDITOR OUT: every case on both builds at both display scales.
# Every run happens in OUT/run, so the paths in the pictures match, and is then renamed.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); root=$here/../../../..
before=$(realpath "$1"); after=$(realpath "$2"); mkdir -p "$3"; out=$(realpath "$3")
mkdir "$out/mine"
cp "$root/fixtures/project-v2.json" "$out/mine/project.json"
(cd "$root" && cargo run -q --locked --offline --example walk -- create "$out/theirs")
cp "$out/theirs/project.json" "$out/first.json"
sed 's/"name": "Cardinal"/"name": "Cardinal, one day later"/' "$out/first.json" > "$out/second.json"
for scale in 1 1.5; do
    for case in replaced repaired doubled; do
        for side in before after; do
            echo "$case $side" > "$out/case"
            python3 "$root/tools/native-check.py" "${!side}" "$out/mine" "$out/run" \
                --steps "$here/steps.py" --size 1366x768 --scale $scale | tail -2
            cat "$out/run/outcome.txt" >> "$out/outcomes.txt"
            mv "$out/run" "$out/$case-$side@$scale"
        done
    done
done
