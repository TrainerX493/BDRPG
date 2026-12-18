#!/usr/bin/env bash
set -euo pipefail
source_dir=$(cd "$(dirname "$0")" && pwd)
repo=${1:?pass the path to a BDRPG checkout}
pin=3a925f2527f408109dc0ba0ebc6b187ae8c5e603
run=$(mktemp -d "$HOME/.cache/bdrpg/i160-publication-order.XXXXXXXX")
echo "$run"
cp "$source_dir"/{build.sh,rerun.sh,observed.patch,control.patch,deferred.patch,verify.py,drive.py,seat.py,seed.json,sway.conf,points.json,preflight.sha256,EXPECTED.md} "$run/"
repo=$(cd "$repo" && pwd)
git -C "$repo" worktree add --detach "$run/tree" "$pin"
cd "$run"
cleanup() {
    rm -rf "$run/target"
    git -C "$repo" worktree remove --force "$run/tree"
}
trap cleanup EXIT
sha256sum -c preflight.sha256
bash build.sh stock
git -C tree apply "$run/observed.patch"
bash build.sh observed
git -C tree apply "$run/control.patch"
bash build.sh deferred
sha256sum -c binaries.sha256
for side in stock observed deferred; do
    systemd-run --quiet --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- python3 -B drive.py "$side"
done
python3 -B verify.py | tee results.jsonl
