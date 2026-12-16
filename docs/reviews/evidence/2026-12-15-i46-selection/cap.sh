#!/usr/bin/env bash
# Run on a private headless Sway display with absolute paths to BIN, FIXTURES and OUTPUT.
set -euo pipefail
bin=$1 fx=$2 out=$3 mode=$4
[[ -z ${DISPLAY:-} && -n ${WAYLAND_DISPLAY:-} && -n ${SWAYSOCK:-} ]]
swaymsg -t get_outputs | jq -e 'length > 0 and all(.[]; .name | startswith("HEADLESS-"))' >/dev/null
shot() {
    local folder=$1 name=$2 size=$3 scale=$4 zoom=$5 theme=$6
    shift 6
    mkdir -p "$out/$(dirname "$name")"
    (cd "$fx/$folder" && timeout 90 "$bin" lantern-abbey --capture "$out/$name.png" \
        --map 1 --elevation 0 --size "$size" --scale "$scale" --view "13,9,$zoom" --theme "$theme" "$@")
}
normal=(1366x768 1 24 dark)
large=(1366x768 1.5 16 dark)
light=(1366x768 1 24 light)
select=(--select 1,1,4,5)
case "$mode" in
    master)
        shot . before/selection "${normal[@]}"
        shot . before/turned-at-1-5x "${large[@]}"
        shot . before/mirrored-light-theme "${light[@]}"
        for name in paste-preview committed-and-reopened; do
            for ext in png json; do cp "$out/before/selection.$ext" "$out/before/$name.$ext"; done
        done
        for ext in png json; do cp "$out/before/turned-at-1-5x.$ext" "$out/before/refused-placement.$ext"; done
        ;;
    bottom|clash|after)
        side=before
        if [[ $mode == after ]]; then side=after; fi
        if [[ $mode != clash ]]; then
            shot . label-fix/$side-bottom "${normal[@]}" "${select[@]}" --paste 24,21,1,0
        fi
        if [[ $mode != bottom ]]; then
            shot . label-fix/$side-clash 1280x720 1.5 16 dark "${select[@]}" --paste 2.5,3,1,1
        fi
        ;;
    *) exit 2 ;;
esac
if [[ $mode == after ]]; then
    shot . after/selection "${normal[@]}" "${select[@]}"
    shot . after/paste-preview "${normal[@]}" "${select[@]}" --paste 24,15,0,0
    shot . after/turned-at-1-5x "${large[@]}" "${select[@]}" --paste 24,15,1,0
    shot . after/mirrored-light-theme "${light[@]}" "${select[@]}" --paste 24,15,0,1
    shot . after/refused-placement "${large[@]}" "${select[@]}" --paste 2.5,3,0,0
    shot saved after/committed-and-reopened "${normal[@]}"
    shot . interaction/01-start "${normal[@]}"
    shot . interaction/02-selected "${normal[@]}" "${select[@]}"
    shot . interaction/03-preview "${normal[@]}" "${select[@]}" --paste 24.5,15.25,0,0
    shot . interaction/04-turned "${normal[@]}" "${select[@]}" --paste 24.5,15.25,1,0
    shot . interaction/05-mirrored "${normal[@]}" "${select[@]}" --paste 24.5,15.25,1,1
    shot placed interaction/06-placed "${normal[@]}" "${select[@]}" --paste 24.5,15.25,1,1
    shot undone interaction/07-undone "${normal[@]}" "${select[@]}"
    shot redone interaction/08-redone "${normal[@]}" "${select[@]}"
    shot saved interaction/09-saved "${normal[@]}" "${select[@]}"
fi
