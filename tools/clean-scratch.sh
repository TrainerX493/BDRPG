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
  --worktrees   with --apply, also remove finished linked worktrees (never branches or tags)
EOF
}

apply=0 age=24 all=0 worktrees=0
while (($#)); do
    case $1 in
        --apply) apply=1 ;;
        --age) [[ ${2-} =~ ^[0-9]{1,5}$ ]] || { usage >&2; exit 2; }; age=$2; shift ;;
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

# Ask git for this checkout's worktrees from the script's own resolved directory, never from the
# parent of --git-common-dir, which for a submodule or a separate git directory is another
# repository. With a separate git directory the list's first entry is the git directory, so the
# running checkout is protected separately.
# BASH_SOURCE names the script even when it was found in the current directory or on PATH.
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
# With a separate git directory the main entry is that directory, and its checkout could be anywhere.
# The running checkout is protected below, but from a linked worktree the main checkout is unknown.
if ((!bare)) && [[ ! -e $repo/.git ]] &&
    [[ $(git -C "$here" rev-parse --path-format=absolute --git-dir) != "$(git -C "$here" rev-parse --path-format=absolute --git-common-dir)" ]]; then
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
kib() { du -sk "$1" 2>/dev/null | cut -f1; }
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

# A worktree is finished only when HEAD and every commit its reflog names are on master, so a commit
# left behind by a later checkout keeps it. Any git error also keeps it.
echo "== linked worktrees"
if ! git -C "$repo" rev-parse -q --verify refs/heads/master >/dev/null; then
    echo "no master branch; skipping worktrees"
    worktree_paths=("${worktree_paths[@]:0:1}")
fi
for wt in "${worktree_paths[@]:1}"; do
    if [[ -n ${prunable[$wt]-} || ! -d $wt || $(git -C "$wt" rev-parse --show-toplevel 2>/dev/null) != "$wt" ]]; then
        keep "$wt" "broken worktree"
        continue
    fi
    [[ -n ${locked[$wt]-} ]] && { keep "$wt" locked; continue; }
    if ! unmerged=$({ git -C "$wt" rev-parse HEAD && git -C "$wt" log -g --format=%H HEAD; } |
        git -C "$wt" rev-list --stdin --not refs/heads/master) ||
        [[ -n $unmerged ]]; then
        keep "$wt" "commits not on master"
        continue
    fi
    subjects=$(git -C "$wt" reflog --format=%gs HEAD)
    if ! grep -q '^commit' <<<"$subjects"; then
        printf 'unused   %6s  %s\n' - "$wt"
        continue
    fi
    if ! changes=$(GIT_OPTIONAL_LOCKS=0 git -C "$wt" status --porcelain); then
        keep "$wt" "git status failed"
    elif [[ -n $changes ]]; then
        keep "$wt" "uncommitted changes"
    elif [[ -e $wt/.evidence || -L $wt/.evidence ]] &&
        { ! evidence=$(find "$wt/.evidence" -mindepth 1 -print -quit 2>/dev/null) || [[ -n $evidence ]]; }; then
        keep "$wt" ".evidence/ is not empty or unreadable"
    elif recent "$(git -C "$wt" rev-parse --absolute-git-dir)" "$scratch_root/$(encode "$wt")"; then
        keep "$wt" "used in the last ${age}h"
    elif ((worktrees && apply)); then
        size=$(kib "$wt")
        git -C "$repo" worktree remove -- "$wt" && printf 'removed  %6s  %s\n' "$(human "$size")" "$wt" &&
            freed=$((freed + size))
    else
        printf 'finished %6s  %s  (remove with --worktrees --apply)\n' "$(human "$(kib "$wt")")" "$wt"
    fi
done

if ((apply)); then
    echo "removed $(human "$freed")"
else
    echo "would remove $(human "$total") of scratch; run with --apply to remove it"
fi
