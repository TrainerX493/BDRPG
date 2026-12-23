#!/usr/bin/env bash
# tour.sh EDITOR PROJECT SCRIPT OUT THEME SCALE: record one scripted tour on private headless Sway.
# As tour.sh in the #314 evidence, with a theme and a scale.
set -euo pipefail
editor=$(realpath "$1") project=$(realpath "$2") script=$(realpath "$3") out=$(realpath -m "$4")
rt=$(mktemp -d /tmp/i292t.XXXXXX)
printf 'xwayland disable\noutput HEADLESS-1 mode 1366x768 scale 1\ndefault_border none\n' > "$rt/sway.conf"
export XDG_RUNTIME_DIR=$rt WLR_BACKENDS=headless WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman HOME=$rt \
    DBUS_SESSION_BUS_ADDRESS=unix:path=$rt/none RUST_LOG=error
unset DISPLAY WAYLAND_DISPLAY
sway -c "$rt/sway.conf" > "$rt/sway.log" 2>&1 &
sway=$!
trap 'kill $sway; wait $sway || true; rm -rf "$rt"' EXIT
for _ in $(seq 100); do sock=$(find "$rt" -maxdepth 1 -name 'wayland-*' -type s -printf '%f' -quit); [[ $sock ]] && break; sleep 0.1; done
WAYLAND_DISPLAY=$sock "$editor" "$project" --size 1366x768 --scale "$6" --theme "$5" --color-elevations on --tour "$script" "$out"
