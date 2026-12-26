#!/usr/bin/env bash
# Normal release, or an isolated incremental build for repeated local edits.
set -euo pipefail
cd "$(dirname "$0")/.."

normal="$PWD/desktop/target"
target=$normal
profile=()
case "$#:${1-}" in
    0:) ;;
    1:--iteration)
        target="$PWD/desktop/target-iteration"
        profile=(--config profile.release.incremental=true) ;;
    *) echo "usage: $0 [--iteration]" >&2; exit 2 ;;
esac

command -v rustup >/dev/null || PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
pin=$(sed -nE 's/^channel = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' rust-toolchain.toml)
[[ -n $pin ]] || { echo 'rust-toolchain.toml must pin an exact version' >&2; exit 1; }
version=$(rustup run "$pin" rustc --version)
echo "$version"
[[ $version == "rustc $pin "* ]] || { echo "expected rustc $pin" >&2; exit 1; }

private_target() {
    local links
    [[ ! -L $1 ]] || return 1
    [[ -e $1/release || -L $1/release ]] || return 0
    links=$(find "$1/release" -type l -print -quit) && [[ -z $links ]]
}

private_target "$target" || { echo "Refusing a linked or unreadable target: $target" >&2; exit 1; }

# Publish only a complete private clone. If reflinks fail, Cargo starts cold.
if [[ $target != "$normal" && ! -e $target && -x $normal/release/bdrpg-editor ]] && private_target "$normal"; then
    seed=$(mktemp -d "$PWD/desktop/target-iteration.seed.XXXXXX")
    trap 'rm -rf -- "$seed"' EXIT
    echo "Trying a private reflink seed from the warm release cache"
    if cp -a --reflink=always "$normal/release" "$seed" 2>/dev/null; then
        mv -T -n -- "$seed" "$target"
        [[ ! -e $seed ]] || { echo "Iteration target appeared during seeding" >&2; exit 1; }
        echo "Seeded iteration target from this worktree's release cache"
    else
        rm -rf -- "$seed"
        echo "Building from scratch because the cache could not be cloned"
    fi
    trap - EXIT
fi

exec systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
    env -u CARGO_INCREMENTAL -u CARGO_BUILD_INCREMENTAL -u CARGO_PROFILE_RELEASE_INCREMENTAL \
    -u CARGO_TARGET_DIR -u CARGO_BUILD_TARGET_DIR -u CARGO_BUILD_BUILD_DIR -u CARGO_BUILD_TARGET \
    CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true \
    rustup run "$pin" cargo build --manifest-path desktop/Cargo.toml \
    --release --locked --offline --jobs 4 --target-dir "$target" "${profile[@]}"
