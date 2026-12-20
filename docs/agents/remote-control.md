# Driving the running editor

Built with the `remote` feature and started with `BDRPG_REMOTE=1`, the desktop editor listens for the [Bevy Remote Protocol](https://docs.rs/bevy_remote) on `127.0.0.1:15702` (set `BRP_EXTRAS_PORT` to change the port). [bevy_brp_extras](https://crates.io/crates/bevy_brp_extras) adds methods to take screenshots and send keys, text and mouse input, so an agent can check a change in the real app instead of only in tests. Normal builds leave the feature off and open no port, and a `remote` build opens none unless the variable is set.

## What the port exposes

The port has no authentication. While it is open, any program on the machine can read and change the editor's world, send it input, write screenshots to any path the editor can write, and close it. That includes a web page open in a local browser: the protocol accepts a plain cross-origin POST and does not check the Host header, so a page can send requests, and a page that uses DNS rebinding may also read the answers. Turn remote control on only while an agent needs it, on a machine you trust, and close the editor afterwards.

This complements the evidence rules in [z-stack.md](z-stack.md): input sent this way goes through Bevy's input messages, not the operating system, so it does not replace the real-input checks in [WORKFLOW.md](../development/WORKFLOW.md#full-verification-suite).

## Start the editor

Start it on a [private headless Sway display](z-stack.md#choosing-a-native-editor-check), and on the owner's desktop only when the owner asks.

```sh
cd desktop
cargo build --locked --features remote
BDRPG_REMOTE=1 target/debug/bdrpg-editor PROJECT_DIR
```

Any value but empty or `0` turns it on. The log says "remote control will listen on localhost:PORT" when it is on, or how to turn it on when it is not. The port opens only once the editor has started, so wait until `brp rpc.discover '[]'` answers before sending other requests. If another program, such as a second editor, already holds the port, the log says so and remote control stays off, so requests would reach that other program instead: give each editor its own `BRP_EXTRAS_PORT`. An empty `BRP_EXTRAS_PORT` means 15702, and any other value that is not a port from 1 to 65535, in plain digits with no leading zero, leaves remote control off.

While remote control is on, the editor wakes at least every 50 ms, because it otherwise sleeps until a window event (up to a minute while unfocused) and remote requests are only answered between frames. That costs CPU even while idle: on a software-rendered virtual display it drew about 20 frames a second and used about two and a half cores.

## Send requests

Every request is a JSON-RPC 2.0 POST. The helper below uses `BRP_EXTRAS_PORT` when it is set, so export the same value in the shell that sends requests as in the one that started the editor; otherwise requests reach whichever editor holds port 15702.

```sh
brp() {
  local port=${BRP_EXTRAS_PORT:-15702}
  case $port in 0*|*[!0-9]*) port=bad;; esac
  if [ "$port" = bad ] || [ ${#port} -gt 5 ] || [ "$port" -gt 65535 ]; then
    echo "BRP_EXTRAS_PORT is not a port from 1 to 65535: '${BRP_EXTRAS_PORT}'" >&2; return 1
  fi
  curl -s -X POST "http://127.0.0.1:$port" -H 'content-type: application/json' \
    -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"$1\",\"params\":$2}"
}
brp rpc.discover '[]'                                     # list every method
brp brp_extras/screenshot '{"path":"/tmp/editor.png"}'    # PNG of the window
brp brp_extras/move_mouse '{"position":[40,303]}'         # logical pixels from the top left
brp brp_extras/click_mouse '{"button":"Left"}'
brp brp_extras/send_keys '{"keys":["KeyF"]}'              # KeyCode names
brp brp_extras/drag_mouse '{"button":"Left","start":[580,605],"end":[740,605],"frames":20}'
brp brp_extras/shutdown '{}'                              # closes at once: unsaved changes are lost
```

The first screenshot after start-up can be black; take another once the editor has drawn a frame.

Mouse positions are in logical pixels, but screenshots are in physical pixels. On a display scaled by 1.5, a point at (300, 150) in a screenshot is `[200,100]` to `move_mouse`: divide by the window's scale factor. `world.query` on the `Window` component reports it under `resolution`: use `scale_factor_override` when it is set, as it is when the editor runs with `--scale`, and `scale_factor` otherwise.

`brp_extras/shutdown` quits without the editor's unsaved-changes prompt. Save first with the editor's save shortcut (`send_keys` with `ControlLeft` and `KeyS`) if the work should be kept.

The editor ignores shortcuts and canvas strokes while its window is unfocused. On a desktop, click the window once. On a virtual display with no window manager, mark it focused over the protocol, using the entity that `world.query` returns:

```sh
brp world.query '{"data":{"option":["bevy_window::window::Window"]},"filter":{"with":["bevy_window::window::PrimaryWindow"]}}'
brp world.mutate_components '{"entity":ENTITY,"component":"bevy_window::window::Window","path":".focused","value":true}'
```

## From an agent harness

[bevy_brp_mcp](https://crates.io/crates/bevy_brp_mcp) is an MCP server that wraps these methods as tools, including launching the app and reading its logs. Its 0.24 release targets Bevy 0.20. Installing it and adding it to a harness is a choice for whoever runs the agent; nothing in this repository sets it up.
