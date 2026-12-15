#!/usr/bin/env bash
# From the repository root with the pinned Rust toolchain and offline dependencies:
# bash PATH/replay.sh NEW_SCRATCH_DIRECTORY
# The prior pin must reproduce the old wrong-ID case; the candidate must not.
set -euo pipefail
script_dir=$(cd "$(dirname "$0")" && pwd)
dest=$1
root=$(git rev-parse --show-toplevel)
mkdir -m700 "$dest"
dest=$(cd "$dest" && pwd)
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true TMPDIR=/tmp
export CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-"$dest/target"}
for pin in 04afbf5800e8213d22d9a7275468501c2b81dc61 63e97078aa9e416ff2c55d67b838dc15b0f68547; do
  echo "$pin"
  export FIND_REF="$pin"
  dir="$dest/$pin"
  mkdir "$dir"
  git -C "$root" archive "$pin" Cargo.toml Cargo.lock rust-toolchain.toml src desktop crates fixtures | tar -xf - -C "$dir"
  cp "$script_dir/replay.rs" "$dir/desktop/src/workspace/"
  sed -i '/^    fn panel(session: Session)/i\    include!("replay.rs");' "$dir/desktop/src/workspace/inventory.rs"
  cargo test --quiet --locked --offline --manifest-path "$dir/desktop/Cargo.toml" -- \
    --test-threads=1 --nocapture --exact workspace::inventory::tests::replacement_r2e::check_replacement |
    grep '^result '
done
