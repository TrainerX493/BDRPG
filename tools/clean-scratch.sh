#!/usr/bin/env bash
# List, and with --apply remove, BDRPG review and probe scratch. See docs/development/WORKFLOW.md#scratch-cleanup.
set -uo pipefail
shopt -s nullglob

usage() {
    cat <<'EOF'
usage: tools/clean-scratch.sh [--apply] [--age HOURS | --all] [--worktrees]

Lists BDRPG scratch with sizes. Nothing is removed without --apply.
  --apply       remove what is listed as "remove"
  --age HOURS   skip scratch modified in the last HOURS hours (default 6, at most 99999)
  --all         ignore the age rule, including for running sessions
  --worktrees   with --apply, also remove finished linked worktrees (never branches or tags)
EOF
}

apply=0 age=6 all=0 worktrees=0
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
repo=$(git -C "$(dirname "$0")" rev-parse --path-format=absolute --git-common-dir) || exit 1
repo=$(dirname "$repo")
t3_worktrees=$HOME/.t3/worktrees/$(basename "$repo")
mapfile -t worktree_paths < <(git -C "$repo" worktree list --porcelain | sed -n 's/^worktree //p')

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

echo "== session scratchpads in $scratch_root"
for project in "$scratch_root"/*/; do
    [[ -L ${project%/} ]] && continue
    is_bdrpg_project "$(basename "$project")" || continue
    for session in "$project"*/; do
        session=${session%/}
        if recent "$session"; then row skip "$session" "modified in the last ${age}h"; else row remove "$session"; fi
    done
    ((apply)) && rmdir -- "$project" 2>/dev/null
done

echo "== $cache_root"
for dir in "$cache_root"/*; do
    case $(basename "$dir") in
        review-* | probe-*)
            if recent "$dir"; then row skip "$dir" "modified in the last ${age}h"; else row remove "$dir"; fi ;;
        *) row skip "$dir" "not review or probe scratch" ;;
    esac
done

# Finished means HEAD is reachable from master. git exits non-zero for "no" and for any error,
# so orphan, unmerged or unreadable worktrees are always kept. Squash-merged work is kept too.
echo "== linked worktrees"
master=$(git -C "$repo" rev-parse --verify -q master) || { echo "no local master; skipping worktrees"; master=; }
for wt in "${worktree_paths[@]:1}"; do
    [[ -n $master ]] || break
    [[ -d $wt ]] || continue
    if ! git -C "$wt" merge-base --is-ancestor HEAD "$master" 2>/dev/null; then
        printf 'keep     %6s  %s  (commits not on master)\n' - "$wt"
    elif ! git -C "$wt" reflog --format=%gs HEAD 2>/dev/null | grep -q '^commit'; then
        printf 'unused   %6s  %s\n' - "$wt"
    elif [[ -n $(GIT_OPTIONAL_LOCKS=0 git -C "$wt" status --porcelain) ]]; then
        printf 'keep     %6s  %s  (uncommitted changes)\n' - "$wt"
    elif recent "$(git -C "$wt" rev-parse --absolute-git-dir)" "$scratch_root/$(encode "$wt")"; then
        printf 'keep     %6s  %s  (used in the last %sh)\n' - "$wt" "$age"
    elif ((worktrees && apply)); then
        size=$(human "$(kib "$wt")")
        git -C "$repo" worktree remove -- "$wt" && printf 'removed  %6s  %s\n' "$size" "$wt"
    else
        printf 'finished %6s  %s  (remove with --worktrees --apply)\n' "$(human "$(kib "$wt")")" "$wt"
    fi
done

if ((apply)); then
    echo "removed $(human "$freed") of scratch"
else
    echo "would remove $(human "$total") of scratch; run with --apply to remove it"
fi
