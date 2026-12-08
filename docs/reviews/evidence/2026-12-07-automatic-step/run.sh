#!/usr/bin/env bash
# Usage: run.sh OLD_REV NEW_REV [WORK_DIR]
# Builds OLD_REV as `bdrpg_old` and NEW_REV as `bdrpg`, replays each AR1 probe's maps
# through both compilers and prints one classification line per probe.
set -euo pipefail
old=${1:?old revision}
new=${2:?new revision}
here=$(cd "$(dirname "$0")" && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)
work=${3:-$(mktemp -d)}
probes=$repo/docs/reviews/evidence/2026-12-06-AR1-probes
mkdir -p "$work/old" "$work/new" "$work/diff/src"
git -C "$repo" archive "$old" | tar -x -C "$work/old"
git -C "$repo" archive "$new" | tar -x -C "$work/new"
sed -i 's/^name = "bdrpg"$/name = "bdrpg_old"/' "$work/old/Cargo.toml"
# Both builds export the workshop ABI unmangled; one copy of those symbols may link.
sed -i '/^#\[no_mangle\]$/d' "$work/old/src/workshop_abi.rs"
cat > "$work/diff/Cargo.toml" <<TOML
[package]
name = "diff"
version = "0.1.0"
edition = "2021"

[dependencies]
bdrpg = { path = "../new" }
bdrpg_old = { path = "../old" }
serde_json = "1"
TOML
cp "$repo/Cargo.lock" "$work/diff/"
cp "$here/diff.rs" "$work/diff/src/main.rs"
# The probe name takes argv[1]; each map is checked just before the probe compiles it.
for probe in lead ar1 budget tie; do
    sed -e 's/^fn main() {/pub fn main() {/' -e 's/args().nth(1)/args().nth(2)/' \
        -e "s/^\( *\)let \(compiled\|c\) = map.compile();/\1crate::check(\"$probe\", seed, \&map);\n&/" \
        "$probes/$probe.rs" > "$work/diff/src/$probe.rs"
done
(cd "$work/diff" && cargo build --release --offline -q)
status=0
for run in "lead 3000" "ar1 4000" "budget 300" "tie 2000"; do
    # shellcheck disable=SC2086
    "$work/diff/target/release/diff" $run 2>&1 >/dev/null | grep -A20 '^diff ' || status=1
done
exit $status
