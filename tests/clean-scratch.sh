#!/usr/bin/env bash
# Fixture test for tools/clean-scratch.sh. It runs a copy of the script in a throwaway repository,
# with HOME and Claude Code's temp root inside one temporary directory.
set -uo pipefail
cd "$(dirname "$0")/.."

tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT
export HOME=$tmp/home CLAUDE_CODE_TMPDIR=$tmp GIT_CONFIG_NOSYSTEM=1
scratch=$tmp/claude-$(id -u) cache=$HOME/.cache/bdrpg repo=$HOME/Projects/BDRPG
failures=0
fail() { echo "clean-scratch test: $*" >&2; failures=$((failures + 1)); }

mkdir -p "$HOME" "$repo/tools"
git config --global user.name fixture
git config --global user.email fixture@example.invalid
git init -q -b master "$repo"
cp tools/clean-scratch.sh "$repo/tools/"
git -C "$repo" add -A && git -C "$repo" commit -qm init

encode() { printf '%s' "${1//[^A-Za-z0-9]/-}"; }
t3=$HOME/.t3/worktrees/BDRPG
main=$scratch/$(encode "$repo")
worktree=$scratch/$(encode "$t3/t3-0123abcd-0123456789abcdef")
suffixed=$scratch/$(encode "$t3/t3-0123abcd-0123456789abcdef")-x
linked=$scratch/$(encode "$t3/t3-fedcba98-fedcba9876543210")
other=$scratch/-home-someone-Projects-other
prefixed=$scratch/$(encode "$repo")-editor
old=11111111-1111-4111-8111-111111111111
recent=22222222-2222-4222-8222-222222222222

# Worktrees: one merged, one without commits, and four whose commits are not on master.
worktree_with_commit() { # PATH FILE ADD-ARGS...
    local path=$1 file=$2
    shift 2
    git -C "$repo" worktree add -q "$@" "$path" && echo x >"$path/$file" &&
        git -C "$path" add -A && git -C "$path" commit -qm "add $file"
}
worktree_with_commit "$t3/t3-00000001-0000000000000001" report.md -b merged
git -C "$repo" merge -q --no-ff -m "merge report" merged
git -C "$repo" worktree add -q --detach "$t3/t3-00000002-0000000000000002"
worktree_with_commit "$t3/t3-00000003-0000000000000003" evidence.png --orphan -b orphan
worktree_with_commit "$t3/t3-00000004-0000000000000004" réview.md -b non-ascii
worktree_with_commit "$t3/t3-00000005-0000000000000005" 'a"quote.md' -b quoted
worktree_with_commit "$t3/t3-00000006-0000000000000006" naïve-report.md --detach
merged=$t3/t3-00000001-0000000000000001 unused=$t3/t3-00000002-0000000000000002
unmerged=("$t3"/t3-0000000{3,4,5,6}-*)

fill() { mkdir -p "$1" && head -c 100000 /dev/zero >"$1/out.txt"; }
protected=("$cache"/{cargo,rustup,elan,bend-home,dl,scripts,skills-backup-2026-12-06,scratch})
for dir in "$main/$old/scratchpad" "$worktree/$old/scratchpad/target" "$suffixed/$old/scratchpad" \
    "$other/$old/scratchpad" "$prefixed/$old/scratchpad" "$tmp/outside/$old" \
    "$cache"/{review-old,probe-old,review,reviewx,review-future} "$cache/review-deep/a/b" "${protected[@]}"; do
    fill "$dir"
done
ln -s "$tmp/outside" "$linked"
find "$tmp" -exec touch -h -d '2 days ago' {} +
touch -d '2 days' "$cache/review-future" "$cache/review-future/out.txt"
fill "$cache/review-deep/a/b/new" # only a deep file is recent
fill "$main/$recent/scratchpad"
fill "$cache/review-recent"

clean() { "$repo/tools/clean-scratch.sh" "$@"; }
tree() { find "$tmp" -path "$repo/.git" -prune -o -print | sort; }
expect_kept() { for path; do [[ -e $path ]] || fail "removed $path"; done; }
expect_gone() { for path; do [[ ! -e $path ]] || fail "kept $path"; done; }
expect_row() { grep -Eq "$1" <<<"$listing" || fail "${2:-listing has no row matching $1}"; }

before=$(tree)
listing=$(clean)
[[ $(tree) == "$before" ]] || fail "dry run changed the fixture"
for path in "$main/$old" "$worktree/$old" "$cache/review-old" "$cache/probe-old"; do
    expect_row "^remove +[1-9][0-9.]*[KMG]  $path\$" "dry run does not list $path with a size"
done
for path in "$main/$recent" "$cache"/{review-recent,review-deep,review-future,review,reviewx,cargo,scratch}; do
    expect_row "^skip +[0-9.]+[KMG]?  $path  \(" "dry run does not list $path as skipped"
done
expect_row "^finished +[0-9.]+[KMG]  $merged  \(" "dry run does not list the merged worktree as finished"
expect_row "^unused +-  $unused\$" "dry run does not list the worktree without commits as unused"
for path in "${unmerged[@]}"; do
    expect_row "^keep +-  $path  \(commits not on master\)" "dry run does not keep $path"
done
if grep -Eq "$other|$prefixed|$suffixed|$linked" <<<"$listing"; then fail "dry run lists another project's scratchpad"; fi

clean --apply >/dev/null
expect_gone "$main/$old" "$worktree" "$cache/review-old" "$cache/probe-old"
expect_kept "$main/$recent" "$suffixed/$old" "$other/$old" "$prefixed/$old" "$tmp/outside/$old" \
    "$cache"/{review-recent,review-deep,review-future,review,reviewx} "${protected[@]}" "$merged"

listing=$(clean --worktrees --apply)
expect_row "^removed +[0-9.]+[KMG]?  $merged\$"
expect_gone "$merged"
expect_kept "$unused" "${unmerged[@]}"
git -C "$repo" rev-parse -q --verify refs/heads/merged >/dev/null || fail "deleted the merged branch"

clean --age 100000 >/dev/null 2>&1 && fail "accepted --age 100000"

((failures == 0)) || exit 1
echo "clean-scratch: fixture test passed"
