#!/usr/bin/env bash
# Capture a native app window's own pixels on Hyprland, for before/after evidence.
#
#   tools/capture-native.sh <out.png> <window-title> <wait-seconds> -- <command...>
#
# Launches <command>, waits for a window titled <window-title>, floats it so it takes the
# app's own default size (tiling would impose the layout's size), waits <wait-seconds> for it
# to settle, captures only that window's content with `grim -T` (no notifications or other
# windows on top), closes the app, and prints the capture conditions as JSON on stdout.
#
# Limits: Hyprland 0.57+ with grim 1.5+. No control over fixtures, camera, seed or UI scale;
# the app must start in the state to capture. A deterministic in-app capture command is
# tracked as a follow-up issue.
set -euo pipefail

if [ $# -lt 5 ] || [ "$4" != "--" ]; then
  sed -n '4,5p' "$0" >&2
  exit 2
fi
out=$1 title=$2 wait=$3
shift 4
for tool in hyprctl grim python3; do
  command -v "$tool" >/dev/null || { echo "error: $tool not found" >&2; exit 1; }
done

"$@" >/dev/null 2>&1 &
app=$!
cleanup() { kill "$app" 2>/dev/null || true; wait "$app" 2>/dev/null || true; }
trap cleanup EXIT

window() {  # prints "<address> <stableId> <x>x<y>" for the app's window, if mapped
  hyprctl clients -j | TITLE="$title" APP="$app" python3 -c '
import json, os, sys
for w in json.load(sys.stdin):
    if w["title"] == os.environ["TITLE"] and w["pid"] == int(os.environ["APP"]):
        print(w["address"], w["stableId"], "%dx%d" % tuple(w["size"]))
        break'
}

info=""
for _ in $(seq 1 60); do
  info=$(window)
  [ -n "$info" ] && break
  kill -0 "$app" 2>/dev/null || { echo "error: the app exited before opening a window" >&2; exit 1; }
  sleep 0.5
done
[ -n "$info" ] || { echo "error: no window titled '$title' within 30 s" >&2; exit 1; }
read -r address _ _ <<<"$info"

hyprctl dispatch "hl.dsp.window.float({ action = \"enable\", window = \"address:$address\" })" >/dev/null
sleep "$wait"
read -r address stable size <<<"$(window)"
grim -T "$stable" "$out"

python3 - "$out" "$title" "$size" "$*" <<'EOF'
import json, subprocess, sys
out, title, size, command = sys.argv[1:]
monitor = json.loads(subprocess.run(["hyprctl", "monitors", "-j"], capture_output=True, text=True).stdout)[0]
print(json.dumps({"file": out, "window": title, "size": size, "command": command,
                  "monitorScale": monitor["scale"], "capture": "grim -T (window content only)"}))
EOF
