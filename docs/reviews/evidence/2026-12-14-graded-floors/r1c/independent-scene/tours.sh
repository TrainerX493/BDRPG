#!/usr/bin/env bash
set -euo pipefail
umask 077
test "$(git rev-parse HEAD)" = 5679293a65d02e9c6f0bb827dcc42a39bdfb783e
exe="$PWD/desktop/target/release/bdrpg-editor"
sha256sum desktop/target/release/bdrpg-editor
probe=$(realpath "$(dirname "$0")")
scratch=$(mktemp -d "$probe/../run/tour.XXXXXX")
scratch=$(realpath "$scratch")
echo "disposable: $scratch"
assets=$(realpath "$1")
cd "$scratch"
mkdir -m700 runtime home data config cache
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET SWAYSOCK I3SOCK HYPRLAND_INSTANCE_SIGNATURE DBUS_SESSION_BUS_ADDRESS BDRPG_REMOTE XAUTHORITY
export HOME="$PWD/home" XDG_RUNTIME_DIR="$PWD/runtime" XDG_CONFIG_HOME="$PWD/config" XDG_CACHE_HOME="$PWD/cache" XDG_DATA_HOME="$PWD/data"
export WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=gles2 WGPU_BACKEND=vulkan WINIT_UNIX_BACKEND=wayland
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/intel_icd.json
printf 'xwayland disable\noutput * mode 1366x768\noutput * scale 1\ndefault_border none\ndefault_floating_border none\n' > sway.conf
sway --unsupported-gpu -c "$PWD/sway.conf" >sway.log 2>&1 &
local_sway=$!
trap 'kill "$local_sway" 2>/dev/null || :; wait "$local_sway" || :' EXIT
for i in {1..80}; do
   for display in runtime/wayland-*; do
     if [ -S "$display" ]; then export WAYLAND_DISPLAY="${display##*/}"; break 2; fi
   done
   sleep .1
done
test -n "${WAYLAND_DISPLAY:-}" || { tail -n 10 sway.log; exit 1; }
sleep .3
for d in lane perch; do
   cp -r "$assets/diagnostic-$d" .
   cp "$assets/$d-tour.json" .
done
cp -r diagnostic-lane mirrored
python3 -B - <<'PY'
import pathlib, json
p=pathlib.Path('mirrored/project.json')
data=json.loads(p.read_text())
for _,c in data["maps"][0]["records"]["floors"]:
    c['x'],c['z']=-c['z']-1,0
p.write_text(json.dumps(data,indent=2)+'\n')
pathlib.Path('cross.json').write_text('{"seed": 734, "steps": ["right", 4, 1, 2, 3, "left", "left", 2, 1, 4, 5]}\n')
PY
sha256sum */project.json > before.sha256
for pair in diagnostic-lane:lane-tour diagnostic-perch:perch-tour mirrored:cross; do
   project=${pair%:*}
   script=${pair#*:}
   timeout 60 "$exe" "$project" --size 1366x768 --scale 1.5 --color-elevations on --tour "$script.json" "$script" >"$script.log" 2>&1 || { tail -n 8 "$script.log"; exit 1; }
   wc -l "$script/trace.jsonl"; sha256sum "$script/trace.jsonl"
done
sha256sum -c before.sha256
