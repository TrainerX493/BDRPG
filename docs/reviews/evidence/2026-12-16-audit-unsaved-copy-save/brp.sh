# Helper from docs/agents/remote-control.md, plus a few wrappers used for this capture.
brp() {
  local port=${BRP_EXTRAS_PORT:-15702}
  case $port in 0*|*[!0-9]*) port=bad;; esac
  if [ "$port" = bad ] || [ ${#port} -gt 5 ] || [ "$port" -gt 65535 ]; then
    echo "BRP_EXTRAS_PORT is not a port from 1 to 65535: '${BRP_EXTRAS_PORT}'" >&2; return 1
  fi
  [ -n "$BRP_LOG" ] && printf '%s port=%s %s %s\n' "$(date -u +%H:%M:%S.%N | cut -c1-12)" "$port" "$1" "$2" >> "$BRP_LOG"
  curl -s -X POST "http://127.0.0.1:$port" -H 'content-type: application/json' \
    -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"$1\",\"params\":$2}"
}
focus() {
  local e
  e=$(brp world.query '{"data":{"option":["bevy_window::window::Window"]},"filter":{"with":["bevy_window::window::PrimaryWindow"]}}' | jq '.result[0].entity')
  brp world.mutate_components "{\"entity\":$e,\"component\":\"bevy_window::window::Window\",\"path\":\".focused\",\"value\":true}"
}
shot() { brp brp_extras/screenshot "{\"path\":\"$1\"}"; }
click() { brp brp_extras/move_mouse "{\"position\":[$1,$2]}"; sleep 0.3; brp brp_extras/click_mouse '{"button":"Left"}'; }
keys() { brp brp_extras/send_keys "{\"keys\":$1}"; }
start_editor() { # start_editor NAME BINARY PROJECT_DIR (run from the work folder)
  BDRPG_REMOTE=1 setsid bash -c '
    xvfb-run -a -s "-screen 0 1366x768x24" "$2" "$3" --size 1366x768 --scale 1 > "$LOGDIR/$1.log" 2>&1
    rc=$?; echo "$(date -u +%H:%M:%S.%N | cut -c1-12) xvfb-run exited with status $rc" >> "$LOGDIR/$1.exit"' _ "$1" "$2" "$3" &
  echo $! > "$LOGDIR/$1.pid"
  until [ -n "$(BRP_LOG= brp rpc.discover '[]')" ]; do sleep 1; done
}
