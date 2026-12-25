#!/usr/bin/env bash
# Fixture test for tools/clean-scratch.sh. It runs a copy of the script in a throwaway repository,
# with HOME, git's global config and Claude Code's temp root inside one temporary directory.
set -uo pipefail
cd "$(dirname "$0")/.."

# shellcheck disable=SC2046
unset $(git rev-parse --local-env-vars)
real_git=$(command -v git) || exit 1
tmp=$(mktemp -d) || exit 1
trap 'chmod -R u+rwx "$tmp"; rm -rf "$tmp"' EXIT
unset XDG_CONFIG_HOME
export HOME=$tmp/home CLAUDE_CODE_TMPDIR=$tmp GIT_CONFIG_GLOBAL=$tmp/gitconfig GIT_CONFIG_NOSYSTEM=1 \
    GIT_AUTHOR_NAME=fixture GIT_AUTHOR_EMAIL=fixture@example.invalid \
    GIT_COMMITTER_NAME=fixture GIT_COMMITTER_EMAIL=fixture@example.invalid
[[ $HOME == "$tmp"/* && $GIT_CONFIG_GLOBAL == "$tmp"/* ]] ||
    { echo "clean-scratch test: HOME or GIT_CONFIG_GLOBAL is outside $tmp; stopping" >&2; exit 1; }
# A user setting that hides untracked files from git status, and from git worktree remove.
git config --global status.showUntrackedFiles no

# Log every git command the script runs, to check how it removes worktrees.
mkdir -p "$tmp/bin"
printf '#!/bin/sh\nprintf "%%s\\n" "$*" >>"%s"\nexec "%s" "$@"\n' "$tmp/git.log" "$real_git" >"$tmp/bin/git"
chmod +x "$tmp/bin/git"
# A git that fails to list worktrees, which the script must treat as fatal.
mkdir -p "$tmp/failbin"
printf '#!/bin/sh\ncase " $* " in *" worktree list "*) exit 128 ;; esac\nexec "%s" "$@"\n' "$tmp/bin/git" >"$tmp/failbin/git"
chmod +x "$tmp/failbin/git"
# GitHub's list of merged and closed pull requests, as "NUMBER HEAD" lines. Without the file, gh fails.
cat >"$tmp/bin/gh" <<EOF
#!/bin/sh
printf '%s\\n' "\$*" >>"$tmp/gh.log"
[ ! -x "$tmp/gh-hook" ] || "$tmp/gh-hook"
case "\$*" in *"pulls?state=closed"*) exec cat "$tmp/closed-prs" ;; esac
exit 2
EOF
chmod +x "$tmp/bin/gh"
export PATH=$tmp/bin:$PATH

scratch=$tmp/claude-$(id -u) cache=$tmp/home/.cache/bdrpg repo=$tmp/home/Projects/BDRPG t3=$tmp/home/.t3/worktrees/BDRPG
failures=0
fail() { echo "clean-scratch test: $*" >&2; failures=$((failures + 1)); }

mkdir -p "$repo/tools"
git init -q -b master "$repo"
cp tools/clean-scratch.sh "$repo/tools/"
printf '/.evidence/\n/.claude/worktrees/\n' >"$repo/.gitignore"
git -C "$repo" add -A && git -C "$repo" commit -qm init

encode() { printf '%s' "${1//[^A-Za-z0-9]/-}"; }
main=$scratch/$(encode "$repo")
worktree=$scratch/$(encode "$t3/t3-0123abcd-0123456789abcdef")
suffixed=$scratch/$(encode "$t3/t3-0123abcd-0123456789abcdef")-x
linked=$scratch/$(encode "$t3/t3-fedcba98-fedcba9876543210")
other=$scratch/-home-someone-Projects-other
prefixed=$scratch/$(encode "$repo")-editor
newlined=$scratch/$(encode "$repo")$'\n'
old=11111111-1111-4111-8111-111111111111
recent=22222222-2222-4222-8222-222222222222

wt() { printf '%s/t3-%08d-%016d' "$t3" "$1" "$1"; }
add_commit() { echo x >"$1/$2" && git -C "$1" add -A && git -C "$1" commit -qm "add $2"; }
merge() { git -C "$repo" merge -q --no-ff -m "merge $1" "$1"; }

# Finished once merged: plain, dirty, untracked, recently used, locked, holding .evidence/,
# with unreadable .evidence/, with a corrupt index, and with HEAD moved without a reflog entry.
for n in 1 7 8 9 10 11 14 16 17; do
    git -C "$repo" worktree add -q -b "merged-$n" "$(wt $n)" && add_commit "$(wt $n)" "report-$n.md" && merge "merged-$n"
done
echo changed >>"$(wt 7)/report-7.md"
echo notes >"$(wt 8)/notes.txt"
git -C "$repo" worktree lock "$(wt 10)"
mkdir -p "$(wt 11)/.evidence" && echo png >"$(wt 11)/.evidence/capture.png"
mkdir -p "$(wt 16)/.evidence" && echo png >"$(wt 16)/.evidence/capture.png" && chmod 000 "$(wt 16)/.evidence"
echo garbage >"$(git -C "$(wt 17)" rev-parse --absolute-git-dir)/index"
loose=$(git -C "$(wt 14)" commit-tree -m loose "$(git -C "$(wt 14)" rev-parse 'HEAD^{tree}')")
echo "$loose" >"$(git -C "$(wt 14)" rev-parse --absolute-git-dir)/HEAD"
# Unused: detached and on a branch, no commits of their own.
git -C "$repo" worktree add -q --detach "$(wt 2)"
git -C "$repo" worktree add -q -b unused-branch "$(wt 12)"
# Commits not on master.
git -C "$repo" worktree add -q --orphan -b orphan "$(wt 3)" && add_commit "$(wt 3)" evidence.png
git -C "$repo" worktree add -q -b non-ascii "$(wt 4)" && add_commit "$(wt 4)" réview.md
git -C "$repo" worktree add -q -b quoted "$(wt 5)" && add_commit "$(wt 5)" 'a"quote.md'
git -C "$repo" worktree add -q --detach "$(wt 6)" && add_commit "$(wt 6)" naïve-report.md
git -C "$repo" worktree add -q --detach "$(wt 13)" && add_commit "$(wt 13)" lost.md &&
    git -C "$(wt 13)" checkout -q --detach master
git -C "$repo" worktree add -q --detach "$(wt 15)" && add_commit "$(wt 15)" no-reflog.md &&
    rm "$(git -C "$(wt 15)" rev-parse --absolute-git-dir)/logs/HEAD"
# A nested worktree whose .git file is gone: git -C would otherwise judge the main repository.
nested=$repo/.claude/worktrees/S
git -C "$repo" worktree add -q -b nested "$nested" && add_commit "$nested" nested.md && rm "$nested/.git"
# A tag named master must not stand in for the branch.
git -C "$repo" tag master "$(git -C "$(wt 4)" rev-parse HEAD)"
# Registered worktrees with scratch names (#231): a locked, merged one holding .evidence/, and an unused
# one nested inside a probe directory. The cache pass must leave both to the worktree pass.
ticket=$cache/review-ticket holder=$cache/probe-holder
git -C "$repo" worktree add -q -b review-ticket "$ticket" && add_commit "$ticket" ticket.md && merge review-ticket
git -C "$repo" worktree lock "$ticket"
mkdir -p "$ticket/.evidence" && echo png >"$ticket/.evidence/capture.png"
git -C "$repo" worktree add -q --detach "$holder/src"
# A worktree moved by hand to a scratch name: git still lists its old path.
moved=$cache/review-moved
git -C "$repo" worktree add -q -b moved "$cache/worktrees/moved" && echo draft >"$cache/worktrees/moved/draft.md" &&
    mv "$cache/worktrees/moved" "$moved"
boxed=$cache/probe-box
git -C "$repo" worktree add -q -b boxed "$cache/worktrees/boxed" && echo draft >"$cache/worktrees/boxed/draft.md" &&
    mkdir -p "$boxed" && mv "$cache/worktrees/boxed" "$boxed/boxed"
# Worktrees inside aged session scratchpads (#236): a merged one with an uncommitted file, and one
# moved in by hand. The scratchpad pass must leave both alone.
held=33333333-3333-4333-8333-333333333333 carried=44444444-4444-4444-8444-444444444444
inpad=$main/$held/scratchpad/wt padmoved=$main/$carried/scratchpad/moved
git -C "$repo" worktree add -q -b inpad "$inpad" && add_commit "$inpad" inpad.md && merge inpad &&
    echo draft >"$inpad/draft.md"
git -C "$repo" worktree add -q -b padmoved "$cache/worktrees/padmoved" &&
    echo draft >"$cache/worktrees/padmoved/draft.md" && mkdir -p "${padmoved%/*}" &&
    mv "$cache/worktrees/padmoved" "$padmoved"
# A locked one deeper inside a session whose name ends in a newline, which command substitution drops.
odd=$main/$'odd\n'/scratchpad/sub/wt
git -C "$repo" worktree add -q -b odd "$odd" && echo draft >"$odd/draft.md" && git -C "$repo" worktree lock "$odd"
# Squash-merged pull requests (#233): their commits are on the pull request's head, not on master.
origin=$tmp/home/origin.git
git clone -q --bare "$repo" "$origin" && git -C "$repo" remote add origin "$origin"
pr() { # NUMBER WORKTREE [closed]: publish the worktree's HEAD as the pull request's head
    git -C "$2" push -q origin "HEAD:refs/pull/$1/head"
    if [[ ${3-} == closed ]]; then echo "$1 $(git -C "$2" rev-parse HEAD)" >>"$tmp/closed-prs"; fi
}
for n in {20..29} {31..39} 41 42; do
    git -C "$repo" worktree add -q -b "squashed-$n" "$(wt $n)" && add_commit "$(wt $n)" "squashed-$n.md"
done
# Finished: merged; closed after someone else pushed another commit to it; and detached at the head.
pr 20 "$(wt 20)" closed
git clone -q "$origin" "$tmp/home/other" && git -C "$(wt 21)" push -q origin HEAD:refs/heads/shared &&
    git -C "$tmp/home/other" fetch -q origin shared && git -C "$tmp/home/other" checkout -q FETCH_HEAD &&
    add_commit "$tmp/home/other" later.md && pr 21 "$tmp/home/other" closed && git -C "$origin" update-ref -d refs/heads/shared
pr 22 "$(wt 22)" closed && git -C "$(wt 22)" checkout -q --detach
# Finished, but the branch's own reflog names a commit made elsewhere that was never published.
git -C "$(wt 23)" update-ref -m "commit: lost" refs/heads/squashed-23 \
    "$(git -C "$(wt 23)" commit-tree -m lost -p HEAD 'HEAD^{tree}')"
git -C "$(wt 23)" update-ref -m "reset: back" refs/heads/squashed-23 'squashed-23@{1}'
sed -i '/lost$/d; /back$/d' "$(git -C "$(wt 23)" rev-parse --absolute-git-dir)/logs/HEAD"
pr 23 "$(wt 23)" closed
# Not finished: a commit after the head; ignored .evidence/; an amend and a reset that left unpublished
# commits in the reflog; an open pull request; and a recorded head that is not the one origin holds.
pr 24 "$(wt 24)" closed && add_commit "$(wt 24)" after.md
pr 25 "$(wt 25)" closed && mkdir -p "$(wt 25)/.evidence" && echo png >"$(wt 25)/.evidence/capture.png"
git -C "$(wt 26)" commit -q --amend -m amended && pr 26 "$(wt 26)" closed
pr 27 "$(wt 27)" closed && add_commit "$(wt 27)" dropped.md && git -C "$(wt 27)" reset -q --hard HEAD^
pr 28 "$(wt 28)"
git -C "$(wt 29)" push -q origin HEAD^:refs/pull/29/head && echo "29 $(git -C "$(wt 29)" rev-parse HEAD)" >>"$tmp/closed-prs"
# Not finished either: worktrees whose ignored directory holds a locked worktree that lost its .git file, a
# worktree moved in by hand, a clone or a bare clone; a merge stopped before its commit; edits git status was told to
# hide; a rebase stopped with the only copy of an edit in its autostash; a commit
# named only by a private ref; and a reflog whose first entry gc expired, so only the old side of the
# reset names the dropped commit.
for n in {31..39} 41 42; do pr "$n" "$(wt $n)" closed; done
inner_locked=$(wt 31)/.claude/worktrees/in inner_moved=$(wt 32)/.claude/worktrees/a/b/c/in inner_clone=$(wt 36)/.claude/worktrees/clone
git -C "$repo" worktree add -q -b in-locked "$inner_locked" && echo draft >"$inner_locked/draft.md" &&
    git -C "$repo" worktree lock "$inner_locked" && rm "$inner_locked/.git"
git -C "$repo" worktree add -q -b in-moved "$cache/worktrees/in-moved" && echo draft >"$cache/worktrees/in-moved/draft.md" &&
    mkdir -p "${inner_moved%/*}" && mv "$cache/worktrees/in-moved" "$inner_moved"
git clone -q "$repo" "$inner_clone" && add_commit "$inner_clone" only-here.md
inner_bare=$(wt 42)/.claude/worktrees/mirror.git
git clone -q --bare "$repo" "$inner_bare" &&
    git -C "$inner_bare" update-ref refs/heads/only-here "$(git -C "$inner_bare" commit-tree -m only-here 'HEAD^{tree}')"
git -C "$(wt 37)" merge -q --no-commit -s ours "$(git -C "$(wt 37)" commit-tree -m theirs -p HEAD^ 'HEAD^{tree}')" 2>/dev/null
[[ -e $(git -C "$(wt 37)" rev-parse --absolute-git-dir)/MERGE_HEAD ]] || fail "no stopped merge in the fixture"
git -C "$(wt 38)" update-index --assume-unchanged squashed-38.md && echo edit >>"$(wt 38)/squashed-38.md"
git -C "$(wt 39)" update-index --skip-worktree squashed-39.md && echo edit >>"$(wt 39)/squashed-39.md"
echo edit >>"$(wt 33)/squashed-33.md"
GIT_SEQUENCE_EDITOR='sed -i 1ibreak' git -C "$(wt 33)" rebase -q -i --autostash HEAD^ >/dev/null 2>&1
[[ -s $(git -C "$(wt 33)" rev-parse --absolute-git-dir)/rebase-merge/autostash ]] || fail "no autostash in the fixture"
git -C "$(wt 34)" update-ref refs/worktree/keep "$(git -C "$(wt 34)" commit-tree -m private 'HEAD^{tree}')"
add_commit "$(wt 35)" expired.md && git -C "$(wt 35)" reset -q --hard HEAD^
sed -i '/commit: add expired/d' "$repo/.git/logs/refs/heads/squashed-35" \
    "$(git -C "$(wt 35)" rev-parse --absolute-git-dir)/logs/HEAD"
# Finished, but the branch's reflog is missing, so its commits can't be judged.
rm "$repo/.git/logs/refs/heads/squashed-41"
# Finished, but on the evidence branch, which must stay.
git -C "$repo" worktree add -q -b z-stack-evidence "$(wt 30)" && add_commit "$(wt 30)" shot.md && pr 30 "$(wt 30)" closed
# HOME reached through a symlink, while git lists resolved paths.
ln -s home "$tmp/home-link"
merged=$(wt 1) unused=("$(wt 2)" "$(wt 12)" "$holder/src")
unmerged=("$(wt 3)" "$(wt 4)" "$(wt 5)" "$(wt 6)" "$(wt 13)" "$(wt 14)" "$(wt 15)"
    "$(wt 24)" "$(wt 26)" "$(wt 27)" "$(wt 28)" "$(wt 29)" "$(wt 35)")
squashed=("$(wt 20)" "$(wt 21)" "$(wt 22)" "$(wt 23)" "$(wt 30)" "$(wt 41)")

fill() { mkdir -p "$1" && head -c 100000 /dev/zero >"$1/out.txt"; }
protected=("$cache"/{cargo,rustup,elan,bend-home,dl,scripts,skills-backup-2026-12-06,scratch})
for dir in "$main/$old/scratchpad" "$worktree/$old/scratchpad/target" "$suffixed/$old/scratchpad" \
    "$other/$old/scratchpad" "$prefixed/$old/scratchpad" "$newlined/$old/scratchpad" "$tmp/outside/$old" \
    "$cache"/{review-old,probe-old,review,reviewx,review-future} "$cache/review-deep/a/b" "${protected[@]}"; do
    fill "$dir"
done
ln -s "$tmp/outside" "$linked"
find "$tmp" -exec touch -h -d '2 days ago' {} +
touch -d '2 days' "$cache/review-future" "$cache/review-future/out.txt"
fill "$cache/review-deep/a/b/new" # only a deep file is recent
fill "$main/$recent/scratchpad"
fill "$cache/review-recent"
touch "$(git -C "$(wt 9)" rev-parse --absolute-git-dir)/HEAD"

clean() { "$repo/tools/clean-scratch.sh" "$@"; }
tree() { find "$tmp" 2>/dev/null -path "$repo/.git" -prune -o -path "$tmp/git.log" -prune -o -path "$tmp/gh.log" -prune -o -print | sort; }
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
expect_row "^finished +[0-9.]+[KMG]  $merged  \(.*, with branch merged-1\)" "dry run does not list the merged worktree as finished"
for path in "${squashed[@]}"; do expect_row "^finished +[0-9.]+[KMG]  $path  \(" "dry run does not list $path as finished"; done
expect_row "^finished .*  $(wt 20)  \(.*, with branch squashed-20\)"
if grep -Eq "^finished .*(with branch (squashed-(23|41)|z-stack-evidence)|$(wt 22)  .*with branch)" <<<"$listing"; then
    fail "dry run offers to delete a branch that must stay"
fi
[[ $(wc -l <"$tmp/gh.log") == 1 ]] || fail "asked GitHub $(wc -l <"$tmp/gh.log") times in one run"
for path in "${unused[@]}"; do expect_row "^unused +-  $path\$" "dry run does not list $path as unused"; done
for path in "${unmerged[@]}"; do expect_row "^keep +-  $path  \(commits not on master or in a merged or closed PR\)" "dry run does not keep $path"; done
expect_row "^keep +-  $(wt 7)  \(uncommitted changes\)"
expect_row "^keep +-  $(wt 8)  \(uncommitted changes\)"
expect_row "^keep +-  $(wt 9)  \(used in the last 24h\)"
expect_row "^keep +-  $(wt 10)  \(locked\)"
expect_row "^keep +-  $(wt 11)  \(\.evidence/ is not empty or unreadable\)"
expect_row "^keep +-  $(wt 25)  \(\.evidence/ is not empty or unreadable\)"
for n in 31 32 36 42; do expect_row "^keep +-  $(wt $n)  \(holds another worktree or repository\)"; done
for n in 38 39; do expect_row "^keep +-  $(wt $n)  \(files marked assume-unchanged or skip-worktree\)"; done
for n in 33 34 37; do expect_row "^keep +-  $(wt $n)  \(unfinished git operation or private refs\)"; done
expect_row "^keep +-  $(wt 16)  \(\.evidence/ is not empty or unreadable\)"
expect_row "^keep +-  $(wt 17)  \(git status failed\)"
expect_row "^keep +-  $nested  \(broken worktree\)"
for path in "$ticket" "$holder"; do
    expect_row "^skip +[0-9.]+[KMG]?  $path  \(a registered worktree is here; see linked worktrees\)" \
        "dry run does not leave $path to the worktree pass"
done
expect_row "^keep +-  $ticket  \(locked\)"
expect_row "^skip +[0-9.]+[KMG]?  $main/$held  \(a registered worktree is here; see linked worktrees\)" \
    "dry run does not leave the scratchpad holding a worktree to the worktree pass"
expect_row "^skip +[0-9.]+[KMG]?  $main/$carried  \(has a \.git file; may be a moved worktree\)" \
    "dry run does not skip the scratchpad holding a moved worktree"
expect_row "^keep +-  $inpad  \(uncommitted changes\)"
for path in "$moved" "$boxed"; do
    expect_row "^skip +[0-9.]+[KMG]?  $path  \(has a \.git file; may be a moved worktree\)" "dry run does not skip $path"
done
if grep -Eq "  $repo(  |\$)" <<<"$listing"; then fail "dry run lists the main worktree"; fi
if grep -Eq "$other|$prefixed|$suffixed|$linked" <<<"$listing"; then fail "dry run lists another project's scratchpad"; fi

listing=$(HOME=$tmp/home-link clean)
for path in "$tmp/home-link/.cache/bdrpg"/{review-ticket,probe-holder}; do
    expect_row "^skip +[0-9.]+[KMG]?  $path  \(a registered worktree is here" "symlinked HOME: $path is not left to the worktree pass"
done
PATH=$tmp/failbin:$PATH clean --apply >/dev/null 2>&1 && fail "kept going when git worktree list failed"
# Without GitHub, or without its pull request heads, only commits on master count.
offline() { # CASE
    listing=$(clean 2>"$tmp/err")
    grep -q "can't read pull requests" "$tmp/err" || fail "$1: no warning"
    for path in "${squashed[@]}"; do expect_row "^keep +-  $path  \(commits not on master" "$1: does not keep $path"; done
    expect_row "^finished .*  $merged  \(" "$1: the merged worktree is not finished"
}
mv "$tmp/closed-prs" "$tmp/closed-prs.off" && offline "gh fails"
mv "$tmp/closed-prs.off" "$tmp/closed-prs"
mv "$origin" "$origin.off" && offline "fetch fails"
mv "$origin.off" "$origin" && rm "$tmp/err"
[[ $(tree) == "$before" ]] || fail "a run changed the fixture before --apply"

clean --apply >/dev/null
expect_gone "$main/$old" "$worktree" "$cache/review-old" "$cache/probe-old"
expect_kept "$main/$recent" "$suffixed/$old" "$other/$old" "$prefixed/$old" "$newlined/$old" "$tmp/outside/$old" \
    "$cache"/{review-recent,review-deep,review-future,review,reviewx} "${protected[@]}" "$merged" \
    "$ticket/.evidence/capture.png" "$holder/src/.git" "$moved/draft.md" "$boxed/boxed/draft.md" \
    "$inpad/draft.md" "$padmoved/draft.md" "$odd/draft.md"

listing=$(clean --worktrees --apply)
expect_row "^removed +[0-9.]+[KMG]?  $merged\$"
expect_row "^removed [1-9][0-9.]*[KMG]\$" "the total leaves out the removed worktree"
for n in 20 21 22 23 30 41; do expect_row "^removed +[0-9.]+[KMG]?  $(wt $n)\$"; done
for name in merged-1 squashed-20 squashed-21; do expect_row "^deleted +-  branch $name\$"; done
for name in squashed-23 squashed-41 z-stack-evidence; do expect_row "^keep +-  branch $name  \("; done
expect_gone "$merged" "${squashed[@]}"
expect_kept "${unused[@]}" "${unmerged[@]}" "$nested" "$(wt 7)" "$(wt 8)" "$(wt 9)" "$(wt 10)" \
    "$(wt 11)/.evidence/capture.png" "$(wt 25)/.evidence/capture.png" "$(wt 16)" "$(wt 17)" "$(wt 33)" "$(wt 34)" "$(wt 37)" "$(wt 38)" "$(wt 39)" \
    "$inner_clone/only-here.md" "$inner_bare/HEAD" \
    "$inner_locked/draft.md" "$inner_moved/draft.md" "$ticket/.evidence/capture.png" \
    "$moved/draft.md" "$boxed/boxed/draft.md" "$inpad/draft.md" "$padmoved/draft.md" "$odd/draft.md"
branches=$(git -C "$repo" for-each-ref --format='%(refname:lstrip=2)' refs/heads)
for name in merged-1 squashed-20 squashed-21; do grep -qx "$name" <<<"$branches" && fail "kept branch $name"; done
for name in master merged-{7,8,9,10,11,14,16,17} unused-branch non-ascii quoted squashed-{22..29} \
    squashed-{31..39} squashed-{41,42} z-stack-evidence; do
    grep -qx "$name" <<<"$branches" || fail "deleted branch $name"
done
grep -E '(^| )worktree remove' "$tmp/git.log" | grep -Eq -- ' (--force|-f)( |$)' && fail "removed a worktree with --force"

clean --age 100000 >/dev/null 2>&1 && fail "accepted --age 100000"
# A leading zero must not make the hours octal, which would shorten the window or switch it off.
fill "$cache/review-nine" && touch -d '9 hours ago' "$cache/review-nine" "$cache/review-nine/out.txt"
listing=$(clean --age 08 2>&1)
expect_row "^skip .*  $cache/review-recent  \(modified in the last 8h\)" "--age 08 does not skip recent scratch"
expect_row "^remove .*  $cache/review-nine\$" "--age 08 does not list nine-hour-old scratch"
listing=$(clean --age 010 2>&1)
expect_row "^skip .*  $cache/review-nine  \(modified in the last 10h\)" "--age 010 does not mean ten hours"

# The script must judge its own checkout's worktrees, whatever its path or how it is called. Each
# case runs a copy with --apply, so these come after every check on the main fixture. Every run must
# succeed and still remove ordinary aged scratch.
run() { # CASE COMMAND...
    fill "$cache/review-chaff" && touch -h -d '2 days ago' "$cache/review-chaff" "$cache/review-chaff/out.txt"
    "${@:2}" --apply >/dev/null 2>&1 || fail "$1: the run failed"
    expect_gone "$cache/review-chaff"
}
# A repository named like scratch whose path ends in a newline, next to a recent one without the
# newline; and the same repository reached through a directory alias ending in a newline.
self=$cache/review-root$'\n' neighbour=$cache/review-root
for r in "$neighbour" "$self"; do
    git init -q -b master "$r" && mkdir -p "$r/tools" && cp tools/clean-scratch.sh "$r/tools/" &&
        git -C "$r" add -A && git -C "$r" commit -qm init && echo draft >"$r/draft.md"
done
find "$self" -exec touch -h -d '2 days ago' {} +
ln -s "$neighbour/tools" "$tmp/tool" && ln -s "$self/tools" "$tmp/tool"$'\n'
run "directory alias" "$tmp/tool"$'\n'/clean-scratch.sh
expect_kept "$self/draft.md"
run "newline repository" "$self/tools/clean-scratch.sh"
expect_kept "$self/draft.md"
# A checkout whose git directory sits inside another repository's, as a submodule's does: a locked
# worktree too deep for the .git-file check must survive, also when the script is called through a
# symlink kept in a third repository.
outer=$tmp/home/Projects/outer inner=$tmp/home/Projects/inner deep=$cache/probe-deep/a/b/wt dotfiles=$tmp/home/dotfiles
git init -q -b master "$outer" && git -C "$outer" commit -q --allow-empty -m init
mkdir -p "$outer/.git/modules" &&
    git init -q -b master --separate-git-dir "$outer/.git/modules/inner" "$inner" && mkdir -p "$inner/tools" &&
    cp tools/clean-scratch.sh "$inner/tools/" && git -C "$inner" add -A && git -C "$inner" commit -qm init
git -C "$inner" worktree add -q --detach "$deep" && echo draft >"$deep/draft.md" &&
    git -C "$inner" worktree lock "$deep"
git init -q -b master "$dotfiles" && git -C "$dotfiles" commit -q --allow-empty -m init &&
    ln -s "$inner/tools/clean-scratch.sh" "$dotfiles/clean"
find "$cache/probe-deep" -exec touch -h -d '2 days ago' {} +
run "separate git directory" "$inner/tools/clean-scratch.sh"
expect_kept "$deep/draft.md"
run "script symlink" "$dotfiles/clean"
expect_kept "$deep/draft.md"
top=$PWD
cd "$dotfiles" || exit 1
run "bash and a bare script name" bash clean
PATH=$inner/tools:$PATH run "bash finding the script on PATH" bash clean-scratch.sh
cd "$top" || exit 1
expect_kept "$deep/draft.md"
# A checkout deep inside scratch whose git directory is elsewhere: git lists the git directory first.
sep=$cache/probe-main/a/b/sep
mkdir -p "$tmp/home/admin" && git init -q -b master --separate-git-dir "$tmp/home/admin/sep.git" "$sep" &&
    mkdir -p "$sep/tools" && cp tools/clean-scratch.sh "$sep/tools/" && git -C "$sep" add -A &&
    git -C "$sep" commit -qm init && echo draft >"$sep/draft.md"
find "$cache/probe-main" -exec touch -h -d '2 days ago' {} +
run "checkout with its git directory elsewhere" "$sep/tools/clean-scratch.sh"
expect_kept "$sep/draft.md"
# From a linked worktree of that checkout the main checkout can't be found, so nothing is removed.
git -C "$sep" worktree add -q --detach "$cache/worktrees/sep" || fail "could not add a linked worktree of sep"
fill "$cache/review-chaff" && touch -h -d '2 days ago' "$cache/review-chaff" "$cache/review-chaff/out.txt"
if err=$("$cache/worktrees/sep/tools/clean-scratch.sh" --apply 2>&1 >/dev/null); then
    fail "ran without the main checkout"
fi
grep -q "can't find the main checkout" <<<"$err" || fail "stopped for another reason: $err"
expect_kept "$sep/draft.md" "$cache/review-chaff"
# A finished worktree with master checked out goes, and master stays.
git -C "$dotfiles" checkout -q -b desk && mkdir "$dotfiles/tools" && cp tools/clean-scratch.sh "$dotfiles/tools/" &&
    git -C "$dotfiles" worktree add -q "$cache/worktrees/dot" master && add_commit "$cache/worktrees/dot" dot.md &&
    find "$dotfiles/.git/worktrees" -exec touch -h -d '2 days ago' {} +
listing=$("$dotfiles/tools/clean-scratch.sh" --worktrees --apply)
expect_row "^removed +[0-9.]+[KMG]?  $cache/worktrees/dot\$"
expect_row "^keep +-  branch master  \("
git -C "$dotfiles" rev-parse -q --verify refs/heads/master >/dev/null || fail "deleted master"
# A commit made in a finished worktree while the script waits for GitHub keeps it, even with --all.
late=$cache/worktrees/late
git clone -q --bare "$dotfiles" "$tmp/home/dotfiles.git" && git -C "$dotfiles" remote add origin "$tmp/home/dotfiles.git" &&
    git -C "$dotfiles" worktree add -q --detach "$late" && add_commit "$late" late.md && pr 40 "$late" closed
listing=$("$dotfiles/tools/clean-scratch.sh" --all)
expect_row "^finished +[0-9.]+[KMG]?  $late  \("
printf '#!/bin/sh\ngit -C "%s" commit -q --allow-empty -m late\n' "$late" >"$tmp/gh-hook" && chmod +x "$tmp/gh-hook"
listing=$("$dotfiles/tools/clean-scratch.sh" --all)
expect_row "^keep +-  $late  \(commits not on master" "missed a commit made while waiting for GitHub"
rm "$tmp/gh-hook"
# So does one made while the script measures it, or a worktree added inside it then.
busy=$cache/worktrees/busy host=$cache/worktrees/host
git -C "$dotfiles" worktree add -q --detach "$host" && printf '/inner/\n' >"$host/.gitignore" && add_commit "$host" host.md &&
    pr 51 "$host" closed
git -C "$dotfiles" worktree add -q --detach "$busy" && add_commit "$busy" busy.md && pr 50 "$busy" closed
mkdir "$tmp/dubin" && cat >"$tmp/dubin/du" <<EOF
#!/bin/sh
case "\$*" in *"$busy") git -C "$busy" commit -q --allow-empty -m late ;;
    *"$host") git -C "$dotfiles" worktree add -q --lock --detach "$host/inner" && echo draft >"$host/inner/draft.md" ;; esac
exec "$(command -v du)" "\$@"
EOF
chmod +x "$tmp/dubin/du"
listing=$(PATH=$tmp/dubin:$PATH "$dotfiles/tools/clean-scratch.sh" --all --worktrees --apply)
expect_row "^keep +-  $busy  \(commits not on master" "missed a commit made while measuring"
expect_row "^keep +-  $host  \(holds another" "missed a worktree added while measuring"
expect_kept "$busy" "$host/inner/draft.md"

# Aged scratch names may contain a newline (#235). The sizes and totals must remain numeric, nothing in a
# name may run as code, and a du that prints no number must not stop the run.
multiline=$cache/$'review-newline\nordinary suffix' coded=$cache/$'review-code\n+worktree_paths[$(touch ran-as-code)]\tend'
unsized=$cache/review-unsized
fill "$multiline" && fill "$coded" && fill "$unsized" &&
    find "$multiline" "$coded" "$unsized" -exec touch -d '2 days ago' {} + || fail "could not create aged scratch"
cat >"$tmp/dubin/du" <<EOF
#!/bin/sh
case "\$*" in *"$unsized") printf '1junk1\t%s\n' "$unsized"; exit 1 ;; esac
exec "$(command -v du)" "\$@"
EOF
# Measuring "." in that directory avoids passing the multiline path to du.
expected=$(cd "$multiline" && du -sk . | cut -f1 | numfmt --to=iec --from-unit=1024) ||
    fail "could not measure newline-name scratch"
measured() { (cd "$tmp" && PATH=$tmp/dubin:$PATH clean "$@"); }
listing=$(measured) || fail "newline-name dry run failed"
for name in review-newline review-code; do
    grep -Fxq "$(printf '%-8s %6s  %s' remove "$expected" "$cache/$name")" <<<"$listing" ||
        fail "$name scratch size does not match its usage"
done
expect_row "^remove +0  $unsized\$" "scratch without a numeric size is not listed with size 0"
expect_row "^ordinary suffix\$" "newline-name scratch path is not preserved"
expect_row "^would remove [1-9][0-9.]*[KMG] of scratch;" "newline-name dry run did not finish with a numeric total"
expect_kept "$multiline" "$coded" "$unsized"
listing=$(measured --apply) || fail "newline-name apply failed"
expect_row "^removed [1-9][0-9.]*[KMG]\$" "newline-name apply did not finish with a numeric total"
expect_gone "$multiline" "$coded" "$unsized" "$tmp/ran-as-code"

((failures == 0)) || exit 1
echo "clean-scratch: fixture test passed"
