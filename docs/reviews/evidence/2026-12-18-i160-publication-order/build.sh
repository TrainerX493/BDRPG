#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")" && pwd)
export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup CARGO_BUILD_JOBS=2 CARGO_TARGET_DIR=$root/target
export PATH=$CARGO_HOME/bin:$PATH
cd "$root/tree/desktop"
side=${1:?stock/observed/deferred}
case "$side" in
  stock) test -z "$(git status --porcelain)" ;;
  observed|deferred) git diff --no-ext-diff --src-prefix=a/ --dst-prefix=b/ HEAD | cmp - "$root/$side.patch";;
  *) exit 2;;
esac
test "$(git rev-parse HEAD)" = 3a925f2527f408109dc0ba0ebc6b187ae8c5e603
if [[ ! -d $root/target ]]; then
  warm=$HOME/.cache/bdrpg/probe-i158-activation-runtime.4EIajSjT/target
  if [[ -d $warm ]]; then cp -a --reflink=auto "$warm" "$root/target"; fi
fi
{
  date -u
  git rev-parse HEAD
  git status --porcelain
  rustc --version
  systemd-run --quiet --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- cargo build --locked --release
  cd "$root"
  cp target/release/bdrpg-editor "editor-$side"
  sha256sum "editor-$side" | tee -a binaries.sha256
  date -u
} 2>&1 | tee "$root/build-$side.log"
