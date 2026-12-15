#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
root=$(git rev-parse --show-toplevel)
out=${1:?pass a new scratch directory}
mkdir -m 700 "$out"
out=$(cd "$out" && pwd)
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 TMPDIR=/tmp
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$out/target}
unset RUSTFLAGS
cd "$root"
for ref in 73e5bbe0662d4e1e230820d14bc85f2b4829ea5b f3e7440704633457519941d8b7ed120580c52d90 04afbf5800e8213d22d9a7275468501c2b81dc61; do
  dir="$out/$ref"
  mkdir "$dir"
  git archive "$ref" desktop src crates Cargo.toml Cargo.lock rust-toolchain.toml fixtures | tar -xf - -C "$dir"
  cp "$here/replay.rs" "$dir/desktop/src/workspace/"
  sed -i '/^    fn panel(session: Session)/i\    include!("replay.rs");' "$dir/desktop/src/workspace/inventory.rs"
  echo "$ref"
  FIND_REF="$ref" cargo test --quiet --offline --locked --manifest-path "$dir/desktop/Cargo.toml" -- workspace::inventory::tests::audit:: --nocapture --test-threads=1
done
