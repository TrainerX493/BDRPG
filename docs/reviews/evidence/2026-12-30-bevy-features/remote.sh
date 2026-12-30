#!/bin/bash
# remote.sh EDITOR(remote build) PROJECT OUT: drive one remote-control session on a private Sway.
set -eu
editor=$(realpath "$1") project=$(realpath "$2"); mkdir "$3"; out=$(realpath "$3")
export XDG_RUNTIME_DIR=$(mktemp -d /tmp/cap.XXXXXX) WLR_BACKENDS=headless WLR_HEADLESS_OUTPUTS=1 WLR_LIBINPUT_NO_DEVICES=1 WLR_RENDERER=pixman
export HOME=$XDG_RUNTIME_DIR BRP_EXTRAS_PORT=15777 BDRPG_REMOTE=1; unset DISPLAY
trap 'kill $(jobs -p) 2>/dev/null || true; wait; rm -rf "$XDG_RUNTIME_DIR"' EXIT
printf 'xwayland disable\noutput HEADLESS-1 mode 1280x720 scale 1\ndefault_border none\n' >"$out/sway.conf"
sway -c "$out/sway.conf" >"$out/sway.log" 2>&1 &
until WAYLAND_DISPLAY=$(cd "$XDG_RUNTIME_DIR" && ls wayland-? 2>/dev/null); do sleep 0.1; done; export WAYLAND_DISPLAY
cp -r "$project" "$out/project"; "$editor" "$out/project" >"$out/editor.log" 2>&1 &
brp() { curl -s --noproxy 127.0.0.1 -X POST http://127.0.0.1:15777 -H 'content-type: application/json' -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"$1\",\"params\":$2}"; echo; }
until brp rpc.discover '[]' | grep -q brp_extras/screenshot; do sleep 0.3; done
brp world.query '{"data":{"option":["bevy_window::window::Window"]},"filter":{"with":["bevy_window::window::PrimaryWindow"]}}' | tee "$out/window.json" | cut -c1-300
entity=$(grep -o '"entity":[0-9]*' "$out/window.json" | head -1 | cut -d: -f2)
brp world.mutate_components "{\"entity\":$entity,\"component\":\"bevy_window::window::Window\",\"path\":\".focused\",\"value\":true}"
shot() { brp brp_extras/screenshot "{\"path\":\"$out/$1.png\"}" >/dev/null; for _ in $(seq 50); do [ -s "$out/$1.png" ] && break; sleep 0.2; done; sleep 0.5; }
shot 0-warm; shot 1-start
brp brp_extras/send_keys '{"keys":["ControlLeft","KeyM"]}'; sleep 1
brp brp_extras/drag_mouse '{"button":"Left","start":[400,300],"end":[520,390],"frames":20}'; sleep 2; shot 2-selected
brp brp_extras/click_mouse '{"button":"Left"}'; brp brp_extras/move_mouse '{"position":[101,61]}'; brp brp_extras/click_mouse '{"button":"Left"}'; sleep 1; shot 3-outliner
brp brp_extras/shutdown '{}'
