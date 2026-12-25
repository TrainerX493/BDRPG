#!/usr/bin/env bash
# List, and with --apply remove, BDRPG review and probe scratch. See docs/development/WORKFLOW.md#scratch-cleanup.
set -uo pipefail
shopt -s nullglob

usage() {
    cat <<'EOF'
usage: tools/clean-scratch.sh [--apply] [--age HOURS | --all] [--worktrees]

Lists BDRPG scratch with sizes. Nothing is removed without --apply.
  --apply       remove what is listed as "remove"
  --age HOURS   skip scratch modified in the last HOURS hours (default 24, at most 99999)
  --all         ignore the age rule, including for running sessions
  --worktrees   with --apply, also remove finished linked worktrees, each with the local branch it
                had checked out (never other branches, master, z-stack-evidence or tags)

A worktree is finished when its commits are all on master or in merged or closed pull requests. To
check those, a run may fetch pull request heads from GitHub, which needs a signed-in gh.
EOF
}

apply=0 age=24 all=0 worktrees=0
while (($#)); do
    case $1 in
        --apply) apply=1 ;;
        --age) [[ ${2-} =~ ^[0-9]{1,5}$ ]] || { usage >&2; exit 2; }; age=$((10#$2)); shift ;; # 010 is ten
        --all) all=1 ;;
        --worktrees) worktrees=1 ;;
        -h | --help) usage; exit 0 ;;
        *) usage >&2; exit 2 ;;
    esac
    shift
done

scratch_root=${CLAUDE_CODE_TMPDIR:-${TMPDIR:-/tmp}}/claude-$(id -u)
cache_root=$HOME/.cache/bdrpg
# Command substitution drops trailing newlines, which a directory name may end with.
resolve() { # VAR PATH
    local _resolved
    _resolved=$(realpath -m -- "$2"; printf x)
    printf -v "$1" '%s' "${_resolved%$'\n'x}"
}
toplevel() { # VAR DIR
    local _top
    _top=$(git -C "$2" rev-parse --show-toplevel && printf x) || return 1
    printf -v "$1" '%s' "${_top%$'\n'x}"
}

# Ask git about the script's own checkout. BASH_SOURCE names the script even when bash found it in
# the current directory or on PATH.
resolve here "${BASH_SOURCE[0]}"
here=${here%/*}
toplevel checkout "$here" || { echo "clean-scratch: not run from a git checkout; nothing removed" >&2; exit 1; }
worktree_paths=()
declare -A locked=() prunable=()
bare=0
while IFS= read -r -d '' field; do
    case $field in
        'worktree '*) wt=${field#worktree }; worktree_paths+=("$wt") ;;
        bare) bare=1 ;;
        locked | 'locked '*) locked[$wt]=1 ;;
        prunable | 'prunable '*) prunable[$wt]=1 ;;
    esac
done < <(git -C "$here" worktree list --porcelain -z)
# Without the list, the cache pass could not tell scratch from a worktree, so stop.
wait $! && ((${#worktree_paths[@]})) || { echo "clean-scratch: git worktree list failed; nothing removed" >&2; exit 1; }
repo=${worktree_paths[0]}
# With a separate git directory, as in a submodule, the main entry is that directory, not the checkout.
# The running checkout is protected below; from a linked worktree the main checkout is unknown.
git_dir=$(git -C "$here" rev-parse --path-format=absolute --git-dir)
common_dir=$(git -C "$here" rev-parse --path-format=absolute --git-common-dir)
if ((!bare)) && [[ ! -e $repo/.git && $git_dir != "$common_dir" ]]; then
    echo "clean-scratch: can't find the main checkout; run this from it; nothing removed" >&2
    exit 1
fi
t3_worktrees=$HOME/.t3/worktrees/${repo##*/}
# Resolved paths of every registered worktree and of the running checkout.
registered=()
for wt in "${worktree_paths[@]}" "$checkout"; do resolve wt "$wt"; registered+=("$wt"); done
holds_worktree() { # DIR
    local dir wt
    resolve dir "$1"
    for wt in "${registered[@]}"; do
        [[ $wt == "$dir" || $wt == "$dir"/* ]] && return 0
    done
    return 1
}

# Claude Code names a scratchpad's project directory after the session's start directory,
# with every character outside [A-Za-z0-9] replaced by '-'. The encoding is lossy: ~/Projects_BDRPG
# also matches the main repository. We accept that; exact names still exclude BDRPG-other or subdirectories.
encode() { printf '%s' "${1//[^A-Za-z0-9]/-}"; }

is_bdrpg_project() {
    local name=$1 wt
    [[ $name == "$(encode "$repo")" ]] && return 0
    [[ $name =~ ^$(encode "$t3_worktrees")-t3-[0-9a-f]{8}-[0-9a-f]{16}$ ]] && return 0
    for wt in "${worktree_paths[@]}"; do
        [[ $name == "$(encode "$wt")" ]] && return 0
    done
    return 1
}

newest() { find "$@" -printf '%T@\n' 2>/dev/null | sort -n | tail -1 | cut -d. -f1; }
# du writes SIZE, a tab, then the path, which may contain newlines. Keep only the first field
# and never let path text or a nonnumeric size reach Bash arithmetic.
kib() {
    local size
    size=$(du -sk -- "$1" 2>/dev/null)
    size=${size%%$'\t'*}
    [[ $size =~ ^(0|[1-9][0-9]*)$ ]] || size=0
    printf '%s\n' "$size"
}
human() { numfmt --to=iec --from-unit=1024 "${1:-0}"; }

total=0 freed=0
row() { # ACTION PATH NOTE
    local size
    size=$(kib "$2")
    printf '%-8s %6s  %s%s\n' "$1" "$(human "$size")" "$2" "${3:+  ($3)}"
    if [[ $1 == remove ]]; then
        total=$((total + size))
        if ((apply)); then rm -rf --one-file-system -- "$2" && freed=$((freed + size)); fi
    fi
}

recent() { # PATH...: modified within the age window
    ((all)) && return 1
    local t
    t=$(newest "$@")
    [[ -n $t ]] && (($(date +%s) - t < age * 3600))
}

# Scratch that is or holds a registered worktree, or a worktree moved in by hand, is left to the
# worktree pass and its checks.
scratch_row() { # DIR
    if holds_worktree "$1"; then row skip "$1" "a registered worktree is here; see linked worktrees"
    elif [[ -n $(find "$1" -maxdepth 3 -name .git -type f -print -quit 2>/dev/null) ]]; then
        row skip "$1" "has a .git file; may be a moved worktree"
    elif recent "$1"; then row skip "$1" "modified in the last ${age}h"; else row remove "$1"; fi
}

echo "== session scratchpads in $scratch_root"
for project in "$scratch_root"/*/; do
    project=${project%/}
    [[ -L $project ]] && continue
    is_bdrpg_project "${project##*/}" || continue
    for session in "$project"/*/; do
        session=${session%/}
        scratch_row "$session"
    done
    ((apply)) && rmdir -- "$project" 2>/dev/null
done

echo "== $cache_root"
for dir in "$cache_root"/*; do
    case $(basename "$dir") in
        review-* | probe-*) scratch_row "$dir" ;;
        *) row skip "$dir" "not review or probe scratch" ;;
    esac
done

keep() { printf 'keep     %6s  %s  (%s)\n' - "$1" "$2"; }

# Pull requests are squash-merged, so their commits never reach master, but GitHub keeps the head of
# every pull request. This fetches the heads and fills pr_heads with "^COMMIT" for each merged or closed
# one. Only GitHub knows which are closed, and a fetched head counts only if it is the head GitHub
# recorded, so a stale ref or another repository's numbers can't vouch for a commit. On any failure
# pr_heads stays empty and only master counts.
pr_heads=() pr_heads_loaded=0
load_pr_heads() {
    pr_heads_loaded=1
    local closed fetched
    if closed=$(cd -- "$repo" && GH_PROMPT_DISABLED=1 timeout --foreground 60 gh api --paginate \
        'repos/{owner}/{repo}/pulls?state=closed&per_page=100' --jq '.[] | "\(.number) \(.head.sha)"') &&
        GIT_TERMINAL_PROMPT=0 timeout --foreground 300 git -C "$repo" fetch -q --no-tags --no-write-fetch-head \
            --no-auto-maintenance origin '+refs/pull/*/head:refs/remotes/origin/pr/*' &&
        fetched=$(git -C "$repo" for-each-ref --format='%(refname:lstrip=4) %(objectname)' refs/remotes/origin/pr); then
        mapfile -t pr_heads < <(comm -12 <(sort <<<"$closed") <(sort <<<"$fetched") | sed -n 's/^[0-9]* /^/p')
    else
        echo "clean-scratch: can't read pull requests from GitHub; only commits on master count as merged" >&2
    fi
}

# Lists the commits that neither master nor pr_heads reaches, out of REF's commit and both sides of every
# entry in its reflog. git log -g shows only the new side, and gc can expire the entry that made a commit
# while a later one still names it. Fails on any git error or a missing reflog.
unpublished() { # DIR REF
    local log
    log=$(git -C "$1" rev-parse --path-format=absolute --git-path "logs/$2") || return 1
    { git -C "$1" rev-parse --verify "$2" && awk '{ for (i = 1; i < 3; i++) if ($i ~ /[^0]/) print $i }' "$log" 2>/dev/null &&
        printf '%s\n' "${pr_heads[@]}"; } | git -C "$1" rev-list --stdin --not refs/heads/master
}

# True when everything REF and its reflog name is on master or in a merged or closed pull request. The
# commits are read again after asking GitHub, which can take long enough for a new one to appear.
preserved() { # DIR REF
    local missing
    missing=$(unpublished "$1" "$2") || return 1
    if [[ -n $missing ]] && ((!pr_heads_loaded)); then
        load_pr_heads
        missing=$(unpublished "$1" "$2") || return 1
    fi
    [[ -z $missing ]]
}

# git worktree remove deletes ignored files, and with them any worktree or clone inside an ignored
# directory. The list also finds a worktree that has lost its .git file, and HEAD, objects and refs give
# away a bare clone.
holds_other_checkout() { # DIR
    local dir wt
    resolve dir "$1"
    for wt in "${registered[@]}"; do [[ $wt == "$dir"/* && -e $wt ]] && return 0; done
    [[ -n $(find "$1" -mindepth 2 \( -name .git -o -name HEAD -type f -execdir test -d objects -a -d refs \; \) \
        -print -quit 2>/dev/null) ]]
}

# A rebase, merge or bisect in progress, or a ref only this worktree has, can hold work that no branch
# or reflog names, such as a rebase's autostash.
unfinished() { # DIR
    local git_dir name refs
    git_dir=$(git -C "$1" rev-parse --absolute-git-dir) && refs=$(git -C "$1" for-each-ref refs/worktree) || return 0
    [[ -n $refs ]] && return 0
    for name in rebase-merge rebase-apply sequencer MERGE_HEAD MERGE_AUTOSTASH CHERRY_PICK_HEAD REVERT_HEAD BISECT_LOG; do
        [[ -e $git_dir/$name ]] && return 0
    done
    return 1
}

# The branch a finished worktree has checked out goes with it, unless it is long-lived or its own reflog
# names a commit that is not preserved.
spent_branch() { # REF
    [[ $1 == refs/heads/* && $1 != refs/heads/master && $1 != refs/heads/z-stack-evidence ]] && preserved "$repo" "$1"
}

# Sets verdict to why WT must stay, to "unused", or to nothing when it is finished: HEAD is preserved and
# no work in it would be lost.
judge() { # WT
    local changes flags evidence
    verdict=
    if [[ -n ${prunable[$1]-} || ! -d $1 || $(git -C "$1" rev-parse --show-toplevel 2>/dev/null) != "$1" ]]; then
        verdict="broken worktree"
    elif [[ -n ${locked[$1]-} ]]; then
        verdict=locked
    elif ! preserved "$1" HEAD; then
        verdict="commits not on master or in a merged or closed PR"
    elif ! grep -q '^commit' <<<"$(git -C "$1" reflog --format=%gs HEAD)"; then
        verdict=unused
    elif ! changes=$(GIT_OPTIONAL_LOCKS=0 git -C "$1" status --porcelain --untracked-files=normal) ||
        ! flags=$(git -C "$1" ls-files -v); then
        verdict="git status failed"
    elif [[ -n $changes ]]; then
        verdict="uncommitted changes"
    elif grep -q '^[[:lower:]S] ' <<<"$flags"; then
        # git status doesn't report edits to these files.
        verdict="files marked assume-unchanged or skip-worktree"
    elif [[ -e $1/.evidence || -L $1/.evidence ]] &&
        { ! evidence=$(find "$1/.evidence" -mindepth 1 -print -quit 2>/dev/null) || [[ -n $evidence ]]; }; then
        verdict=".evidence/ is not empty or unreadable"
    elif unfinished "$1"; then
        verdict="unfinished git operation or private refs"
    elif recent "$(git -C "$1" rev-parse --absolute-git-dir)" "$scratch_root/$(encode "$1")"; then
        verdict="used in the last ${age}h"
    fi
}

echo "== linked worktrees"
if ! git -C "$repo" rev-parse -q --verify refs/heads/master >/dev/null; then
    echo "no master branch; skipping worktrees"
    worktree_paths=("${worktree_paths[@]:0:1}")
fi
for wt in "${worktree_paths[@]:1}"; do
    judge "$wt"
    if [[ $verdict == unused ]]; then
        printf 'unused   %6s  %s\n' - "$wt"
        continue
    fi
    if [[ -z $verdict ]]; then
        size=$(kib "$wt")
        if holds_other_checkout "$wt"; then
            verdict="holds another worktree or repository"
        elif ((worktrees && apply)); then
            # Measuring and searching a large worktree takes a while, so look again right before removing it.
            judge "$wt"
        fi
    fi
    [[ -n $verdict ]] && { keep "$wt" "$verdict"; continue; }
    branch=$(git -C "$wt" symbolic-ref -q HEAD)
    if ! ((worktrees && apply)); then
        note=
        spent_branch "$branch" && note=", with branch ${branch#refs/heads/}"
        printf 'finished %6s  %s  (remove with --worktrees --apply%s)\n' "$(human "$size")" "$wt" "$note"
    elif git -C "$repo" worktree remove -- "$wt"; then
        printf 'removed  %6s  %s\n' "$(human "$size")" "$wt"
        freed=$((freed + size))
        # git refuses to delete a branch that another worktree has checked out.
        if spent_branch "$branch" && git -C "$repo" branch -q -D -- "${branch#refs/heads/}"; then
            printf 'deleted  %6s  branch %s\n' - "${branch#refs/heads/}"
        elif [[ -n $branch ]]; then
            keep "branch ${branch#refs/heads/}" "long-lived, in use or with commits not preserved elsewhere"
        fi
    fi
done

if ((apply)); then
    echo "removed $(human "$freed")"
else
    echo "would remove $(human "$total") of scratch; run with --apply to remove it"
fi
