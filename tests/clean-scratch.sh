#!/usr/bin/env bash
# Fixture test for tools/clean-scratch.sh. Everything it creates or removes is inside one temporary directory.
set -uo pipefail
cd "$(dirname "$0")/.."

tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
scratch=$tmp/claude cache=$tmp/cache
failures=0
fail() { echo "clean-scratch test: $*" >&2; failures=$((failures + 1)); }

encode() { printf '%s' "${1//[^A-Za-z0-9]/-}"; }
repo=$(dirname "$(git rev-parse --path-format=absolute --git-common-dir)")
main=$scratch/$(encode "$repo")
worktree=$scratch/$(encode "$HOME/.t3/worktrees/$(basename "$repo")/t3-0123abcd-0123456789abcdef")
other=$scratch/-home-someone-Projects-other
prefixed=$scratch/$(encode "$repo")-editor
old=11111111-1111-4111-8111-111111111111
recent=22222222-2222-4222-8222-222222222222
ending=33333333-3333-4333-8333-333333333333

fill() { mkdir -p "$1" && head -c 100000 /dev/zero >"$1/out.txt"; }
for dir in "$main/$old/scratchpad" "$worktree/$old/scratchpad/target" "$other/$old/scratchpad" \
    "$prefixed/$old/scratchpad" "$cache/review-old" "$cache/probe-old" \
    "$cache"/{cargo,rustup,elan,bend-home,dl,scripts,skills-backup-2026-12-06,scratch}; do
    fill "$dir"
done
find "$tmp" -exec touch -d '2 days ago' {} +
for dir in "$main/$recent/scratchpad" "$main/$ending/scratchpad" "$other/$ending/scratchpad" "$cache/review-recent"; do
    fill "$dir"
done

clean() { BDRPG_SCRATCH_ROOT=$scratch BDRPG_CACHE_DIR=$cache tools/clean-scratch.sh "$@"; }
tree() { find "$tmp" | sort; }
expect_kept() { for path; do [[ -e $path ]] || fail "removed $path"; done; }
expect_gone() { for path; do [[ ! -e $path ]] || fail "kept $path"; done; }

before=$(tree)
listing=$(clean)
[[ $(tree) == "$before" ]] || fail "dry run changed the fixture"
for path in "$main/$old" "$worktree/$old" "$cache/review-old" "$cache/probe-old"; do
    grep -Eq "^remove +[1-9][0-9.]*[KMG]  $path\$" <<<"$listing" || fail "dry run does not list $path with a size"
done
for path in "$main/$recent" "$cache/review-recent" "$cache/cargo" "$cache/scratch"; do
    grep -Eq "^skip +[0-9.]+[KMG]?  $path  \(" <<<"$listing" || fail "dry run does not list $path as skipped"
done
if grep -Eq "$other|$prefixed" <<<"$listing"; then fail "dry run lists another project's scratchpad"; fi

clean --apply >/dev/null
expect_gone "$main/$old" "$worktree" "$cache/review-old" "$cache/probe-old"
expect_kept "$main/$recent" "$main/$ending" "$other/$old" "$other/$ending" "$prefixed/$old" "$cache/review-recent" \
    "$cache"/{cargo,rustup,elan,bend-home,dl,scripts,skills-backup-2026-12-06,scratch}

hook_input=$(printf '{"session_id":"%s","hook_event_name":"SessionEnd","reason":"other"}' "$ending")
clean --hook <<<"$hook_input" >/dev/null
BDRPG_KEEP_SCRATCH=1 clean --apply --hook <<<"$hook_input"
expect_kept "$main/$ending"
clean --apply --hook <<<"$hook_input" >/dev/null
expect_gone "$main/$ending"
expect_kept "$main/$recent" "$other/$ending"

((failures == 0)) || exit 1
echo "clean-scratch: fixture test passed"
