#!/usr/bin/env bash
# Capture a native app window's own pixels on Hyprland, for before/after evidence.
#
#   tools/capture-native.sh <out.png> <window-title> <wait-seconds> -- <command...>
#
# Pass the built binary, not `cargo run`: build first so the wait covers only startup.
# Wrappers still work, because the command runs in its own session and any process in that
# session may own the window. The command must stay in that session: a launcher that
# daemonizes (`setsid -f`, `nohup ... &` with a new session) or hands off to an already
# running instance can't be matched or cleaned up. When the capture fails for that reason,
# the script names any process outside the session that opened a window with the title
# within about 5 s of the failure; slower or windowless escaped processes are not detected.
#
# Launches <command>, waits for a window titled <window-title>, floats it so it takes the
# app's own default size (tiling would impose the layout's size), waits <wait-seconds> for it
# to settle, captures only that window's content with `grim -T` (no notifications or other
# windows on top), ends the whole session it started, and prints the capture conditions as
# JSON on stdout: the command as an argv array; the executable that owns the window (read
# from /proc while it runs, so a wrapper doesn't hide it) with its sha256 and whether the file
# was replaced since launch, and the commit and dirty flag of the git checkout that contains
# it (null when unknown, never the working directory's); window size; the window's own monitor
# scale; the Hyprland version; and the first Vulkan device and its driver (on a multi-GPU
# machine, check it is the one the app used).
#
# Set CAPTURE_SIZE=WIDTHxHEIGHT to resize the floating window to that size first, for apps
# that Hyprland floats at another size (the editor floats at the monitor's size).
#
# Needs Hyprland 0.57+ (Lua dispatch API), grim 1.5+ (`-T`) and Python 3.11+ (`hashlib.file_digest`). No control over fixtures,
# camera, seed or UI scale; the app must start in the state to capture. The in-app capture
# command is issue #21.
set -euo pipefail

usage() { sed -n '4p' "$0" >&2; exit 2; }
[ $# -ge 5 ] && [ "$4" = "--" ] || usage
out=$1 title=$2 wait=$3
shift 4

for tool in hyprctl grim python3 setsid; do
  command -v "$tool" >/dev/null || { echo "error: $tool not found" >&2; exit 1; }
done
[ -n "${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || { echo "error: not in a Hyprland session (HYPRLAND_INSTANCE_SIGNATURE is unset)" >&2; exit 1; }
hypr_version=$(hyprctl version -j | python3 -c '
import json, re, sys
try:
    data = json.load(sys.stdin)
except ValueError:
    sys.exit("error: hyprctl version -j did not return JSON")
v = str(data.get("version") or data.get("tag") or "").lstrip("v")
m = re.match(r"(\d+)\.(\d+)", v)
if not m:
    sys.exit("error: cannot read the Hyprland version from hyprctl version -j")
major, minor = int(m.group(1)), int(m.group(2))
if (major, minor) < (0, 57):
    sys.exit(f"error: Hyprland {v} is older than 0.57; this script uses the Lua dispatch API")
print(v)')
grim -h 2>&1 | grep -q -- '-T <' || { echo "error: grim lacks -T (needs grim 1.5+)" >&2; exit 1; }
command -v "$1" >/dev/null || { echo "error: command not found: $1" >&2; exit 1; }

# setsid makes the command a session leader (its pid is the session id), so the window may
# belong to any process it spawns and cleanup can end them all.
# Windows that already have the title, so a failure report names only new ones.
before=$(hyprctl clients -j | TITLE="$title" python3 -c '
import json, os, sys
print(" ".join(w["address"] for w in json.load(sys.stdin) if w["title"] == os.environ["TITLE"]))')

setsid "$@" >/dev/null 2>&1 </dev/null &
app=$!
cleanup() {
  pkill -TERM -s "$app" 2>/dev/null || true
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    pgrep -s "$app" >/dev/null || break
    sleep 0.2
  done
  pkill -KILL -s "$app" 2>/dev/null || true
  wait "$app" 2>/dev/null || true
}
trap cleanup EXIT
# setsid execs in place here (a background job isn't a process-group leader), so $app is the
# session id. Check it, because the window match and cleanup both rely on it.
for _ in $(seq 1 20); do  # the fork may not have reached setsid yet
  sid=$(ps -o sid= -p "$app" 2>/dev/null | tr -d ' ' || true)
  [ -z "$sid" ] || [ "$sid" = "$app" ] && break
  sleep 0.05
done
[ -z "$sid" ] || [ "$sid" = "$app" ] || { echo "error: the command did not start its own session (sid $sid, pid $app)" >&2; exit 1; }

window() {  # prints the app's window as JSON, or nothing when it isn't mapped
  hyprctl clients -j | TITLE="$title" SID="$app" python3 -c '
import json, os, sys
for w in json.load(sys.stdin):
    if w["title"] != os.environ["TITLE"]:
        continue
    try:
        if os.getsid(w["pid"]) != int(os.environ["SID"]):
            continue
    except OSError:
        continue
    print(json.dumps(w))
    break'
}

escaped() {  # after a failure: report new windows with the title outside the launched session
  # A launcher that leaves its session exits before its window maps, so poll for a few seconds.
  local found=""
  for _ in $(seq 1 10); do
    found=$(hyprctl clients -j | TITLE="$title" SID="$app" BEFORE="$before" python3 -c '
import json, os, sys
before = set(os.environ["BEFORE"].split())
for w in json.load(sys.stdin):
    if w["title"] != os.environ["TITLE"] or w["address"] in before:
        continue
    try:
        if os.getsid(w["pid"]) == int(os.environ["SID"]):
            continue
    except OSError:
        pass
    print(w["pid"])')
    [ -n "$found" ] && break
    sleep 0.5
  done
  for pid in $found; do
    echo "warning: pid $pid opened a window titled '$title' outside the launched session; it is still running (kill $pid)" >&2
  done
}

info=""
for _ in $(seq 1 60); do
  info=$(window)
  [ -n "$info" ] && break
  pgrep -s "$app" >/dev/null || { escaped; echo "error: the command exited, or left its session, before opening a window titled '$title'" >&2; exit 1; }
  sleep 0.5
done
[ -n "$info" ] || { escaped; echo "error: no window titled '$title' from the launched command within 30 s" >&2; exit 1; }
address=$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["address"])' "$info")

hyprctl dispatch "hl.dsp.window.float({ action = \"enable\", window = \"address:$address\" })" >/dev/null
if [ -n "${CAPTURE_SIZE:-}" ]; then
  [[ $CAPTURE_SIZE =~ ^([0-9]+)x([0-9]+)$ ]] || { echo "error: CAPTURE_SIZE must be WIDTHxHEIGHT" >&2; exit 2; }
  hyprctl dispatch "hl.dsp.window.resize({ x = ${BASH_REMATCH[1]}, y = ${BASH_REMATCH[2]}, window = \"address:$address\" })" >/dev/null
fi
sleep "$wait"
info=$(window)
[ -n "$info" ] || { echo "error: the window closed during the ${wait} s settle wait" >&2; exit 1; }
read -r stable floating <<<"$(python3 -c 'import json, sys; w = json.loads(sys.argv[1]); print(w["stableId"], w["floating"])' "$info")"
[ "$floating" = "True" ] || { echo "error: the window did not float, so its size is the layout's, not the app's" >&2; exit 1; }
grim -T "$stable" "$out"

python3 - "$out" "$info" "$hypr_version" "$@" <<'EOF'
import hashlib, json, os, subprocess, sys

out, info, hypr_version, *command = sys.argv[1:]
window = json.loads(info)

def run(*args):
    try:
        r = subprocess.run(args, capture_output=True, text=True)
    except FileNotFoundError:
        return None
    return r.stdout.strip() if r.returncode == 0 else None

# The window owner's executable, so a wrapper command doesn't hide the real binary. Hash it
# through /proc, which still reads the running image after the file is rebuilt or deleted.
exe = f"/proc/{window['pid']}/exe"
try:
    link = os.readlink(exe)
    replaced = link.endswith(" (deleted)")
    binary = link[: -len(" (deleted)")] if replaced else link
    with open(exe, "rb") as f:  # streamed: debug builds run to gigabytes
        digest = hashlib.file_digest(f, "sha256").hexdigest()
except OSError:
    binary = digest = replaced = None
# The checkout that holds the executable. Unknown (null) rather than guessed from the cwd.
checkout = os.path.dirname(binary) if binary and os.path.isdir(os.path.dirname(binary)) else None
monitors = json.loads(run("hyprctl", "monitors", "-j") or "[]")
scale = next((m["scale"] for m in monitors if m["id"] == window["monitor"]), None)
vulkan = {}
for line in (run("vulkaninfo", "--summary") or "").splitlines():
    key, _, value = line.strip().partition("=")
    if key.strip() in ("deviceName", "driverInfo") and key.strip() not in vulkan:
        vulkan[key.strip()] = value.strip()
status = run("git", "-C", checkout, "status", "--porcelain") if checkout else None

print(json.dumps({
    "file": out,
    "window": window["title"],
    "size": "%dx%d" % tuple(window["size"]),
    "monitorScale": scale,
    "command": command,
    "binary": binary,
    "binarySHA256": digest,
    "binaryReplacedSinceLaunch": replaced,
    "cwd": os.getcwd(),
    "commit": run("git", "-C", checkout, "rev-parse", "HEAD") if checkout else None,
    "commitOf": run("git", "-C", checkout, "rev-parse", "--show-toplevel") if checkout else None,
    "dirty": None if status is None else bool(status),
    "hyprland": hypr_version,
    "firstVulkanDevice": vulkan.get("deviceName"),
    "driver": vulkan.get("driverInfo"),
    "capture": "grim -T (window content only)",
}))
EOF
