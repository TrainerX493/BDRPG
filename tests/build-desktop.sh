#!/usr/bin/env bash
# Exercise the build entry point with private tiny targets and no actual Cargo or systemd.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
repo="$tmp/work tree"
mkdir -p "$repo/tools" "$repo/desktop" "$tmp/bin"
cp tools/build-desktop.sh "$repo/tools/"
cp rust-toolchain.toml "$repo/"
export TRACE="$tmp/trace" TEST_PIN
TEST_PIN=$(sed -nE 's/^channel = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' rust-toolchain.toml)
cat >"$tmp/bin/rustup" <<'STUB'
#!/usr/bin/env bash
set -euo pipefail
[[ $1 == run && $2 == "$TEST_PIN" ]]
shift 2
if [[ $* == 'rustc --version' ]]; then
    printf 'pin\n' >>"$TRACE"
    echo "rustc ${WRONG_PIN:-$TEST_PIN} (test)"
    exit
fi
expected=(cargo build --manifest-path desktop/Cargo.toml --release --locked --offline --jobs 4)
if [[ $MODE == iteration ]]; then
    expected+=(--target-dir "$PWD/desktop/target-iteration" --config profile.release.incremental=true)
else
    expected+=(--target-dir "$PWD/desktop/target")
fi
[[ $# == "${#expected[@]}" ]]
for arg in "${expected[@]}"; do
    [[ $1 == "$arg" ]]
    shift
done
[[ $CARGO_BUILD_JOBS == 4 && $CARGO_NET_OFFLINE == true ]]
for name in CARGO_INCREMENTAL CARGO_BUILD_INCREMENTAL CARGO_PROFILE_RELEASE_INCREMENTAL \
    CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR CARGO_BUILD_BUILD_DIR CARGO_BUILD_TARGET; do
    [[ ! -v $name ]]
done
printf 'build:%s\n' "$MODE" >>"$TRACE"
STUB
cat >"$tmp/bin/systemd-run" <<'STUB'
#!/usr/bin/env bash
set -euo pipefail
[[ "$1 $2 $3 $4 $5 $6 $7" == '--user --scope -p MemoryMax=6G -p MemorySwapMax=0 --' ]]
printf 'guard\n' >>"$TRACE"
[[ -z ${FAIL_GUARD:-} ]] || exit 93
shift 7
exec "$@"
STUB
cat >"$tmp/bin/cp" <<'STUB'
#!/usr/bin/env bash
set -euo pipefail
[[ $# == 4 && $1 == -a && $2 == --reflink=always ]]
[[ $3 == "$PWD/desktop/target/"* && $4 == "$PWD/desktop/target-iteration.seed."* ]]
printf 'seed\n' >>"$TRACE"
case "${SEED_MODE:-forbidden}" in
    ok) exec /usr/bin/cp -a "$3" "$4" ;; # tiny fixture only
    fail) touch "$4/partial"; exit 1 ;;
    race)
        mkdir "$PWD/desktop/target-iteration"
        printf 'other build\n' >"$PWD/desktop/target-iteration/other"
        exec /usr/bin/cp -a "$3" "$4" ;;
    *) exit 2 ;;
esac
STUB
chmod +x "$tmp/bin/"*
export PATH="$tmp/bin:$PATH"
export CARGO_INCREMENTAL=0 CARGO_BUILD_INCREMENTAL=0 CARGO_PROFILE_RELEASE_INCREMENTAL=false
export CARGO_TARGET_DIR=other CARGO_BUILD_TARGET_DIR=other CARGO_BUILD_BUILD_DIR=other CARGO_BUILD_TARGET=other
export CARGO_BUILD_JOBS=99 CARGO_NET_OFFLINE=false

build="$repo/tools/build-desktop.sh"
check() {
    local expected=$1
    shift
    : >"$TRACE"
    "$@"
    [[ $(cat "$TRACE") == "$expected" ]]
    [[ $CARGO_TARGET_DIR == other && $CARGO_BUILD_JOBS == 99 && $CARGO_INCREMENTAL == 0 ]]
}
check $'pin\nguard\nbuild:normal' env MODE=normal "$build"
check $'pin\nguard\nbuild:iteration' env MODE=iteration "$build" --iteration

normal="$repo/desktop/target"
iteration="$repo/desktop/target-iteration"
mkdir -p "$normal/release" "$normal/debug"
printf 'warm\n' >"$normal/release/bdrpg-editor"
chmod +x "$normal/release/bdrpg-editor"
check $'pin\nseed\nguard\nbuild:iteration' env MODE=iteration SEED_MODE=ok "$build" --iteration
[[ $(cat "$iteration/release/bdrpg-editor") == warm && ! -e $iteration/debug ]]
printf 'changed\n' >"$iteration/release/bdrpg-editor"
[[ $(cat "$normal/release/bdrpg-editor") == warm ]]
check $'pin\nguard\nbuild:iteration' env MODE=iteration "$build" --iteration
check $'pin\nguard\nbuild:normal' env MODE=normal "$build"

rm -rf -- "$iteration"
check $'pin\nseed\nguard\nbuild:iteration' env MODE=iteration SEED_MODE=fail "$build" --iteration
[[ ! -e $iteration && $(cat "$normal/release/bdrpg-editor") == warm ]]
[[ -z $(find "$repo/desktop" -maxdepth 1 -name 'target-iteration.seed.*' -print -quit) ]]

# Never seed a source containing links, or overwrite a destination that appeared.
ln -s "$normal/release/bdrpg-editor" "$normal/release/linked"
check $'pin\nguard\nbuild:iteration' env MODE=iteration "$build" --iteration
[[ ! -e $iteration ]]
rm -- "$normal/release/linked"
: >"$TRACE"
if MODE=iteration SEED_MODE=race "$build" --iteration; then exit 1; fi
[[ $(cat "$TRACE") == $'pin\nseed' && $(cat "$iteration/other") == 'other build' ]]
[[ -z $(find "$repo/desktop" -maxdepth 1 -name 'target-iteration.seed.*' -print -quit) ]]
rm -rf -- "$iteration"

# An aliased target must never be built or seeded.
reject_link() {
    local link=$1 destination=$2
    shift 2
    ln -s "$destination" "$link"
    : >"$TRACE"
    if "$@"; then exit 1; fi
    [[ $(cat "$TRACE") == pin ]]
    rm -- "$link"
}
reject_link "$iteration" "$normal" env MODE=iteration "$build" --iteration
mkdir "$iteration"
reject_link "$iteration/release" "$normal/release" env MODE=iteration "$build" --iteration
mv "$normal/release" "$iteration/"
reject_link "$normal/release" "$iteration/release" env MODE=normal "$build"
reject_link "$normal/release" "$tmp/missing" env MODE=normal "$build"
reject_link "$iteration/release/deps" "$normal" env MODE=iteration "$build" --iteration

# No unguarded fallback and no builds with the wrong pin or invalid flags.
: >"$TRACE"
if MODE=normal FAIL_GUARD=1 "$build"; then exit 1; fi
[[ $(cat "$TRACE") == $'pin\nguard' ]]
: >"$TRACE"
if WRONG_PIN=0.0.0 MODE=normal "$build"; then exit 1; fi
[[ $(cat "$TRACE") == pin ]]
: >"$TRACE"
if MODE=normal "$build" --unknown; then exit 1; fi
[[ ! -s $TRACE ]]
echo "desktop build helper: all checks passed"
