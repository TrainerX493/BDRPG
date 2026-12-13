# Driving the running editor

Built with the `remote` feature, the desktop editor listens for the [Bevy Remote Protocol](https://docs.rs/bevy_remote) on `127.0.0.1:15702` (set `BRP_EXTRAS_PORT` to change the port). [bevy_brp_extras](https://crates.io/crates/bevy_brp_extras) adds methods to take screenshots and send keys, text and mouse input, so an agent can check a change in the real app instead of only in tests. Normal builds leave the feature off and open no port.

This complements the evidence rules in [z-stack.md](z-stack.md): input sent this way goes through Bevy's input messages, not the operating system, so it does not replace the real-input checks in [WORKFLOW.md](../development/WORKFLOW.md#full-verification-suite).

## Start the editor

```sh
cd desktop
cargo build --locked --features remote
target/debug/bdrpg-editor PROJECT_DIR
```

While the feature is on, the editor wakes at least every 50 ms, because it otherwise sleeps until a window event (up to a minute while unfocused) and remote requests are only answered between frames.

## Send requests

Every request is a JSON-RPC 2.0 POST:

```sh
brp() {
  curl -s -X POST http://127.0.0.1:15702 -H 'content-type: application/json' \
    -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"$1\",\"params\":$2}"
}
brp rpc.discover '[]'                                     # list every method
brp brp_extras/screenshot '{"path":"/tmp/editor.png"}'    # PNG of the window
brp brp_extras/move_mouse '{"position":[40,303]}'         # window pixels from the top left
brp brp_extras/click_mouse '{"button":"Left"}'
brp brp_extras/send_keys '{"keys":["KeyF"]}'              # KeyCode names
brp brp_extras/drag_mouse '{"button":"Left","start":[580,605],"end":[740,605],"frames":20}'
brp brp_extras/shutdown '{}'
```

The first screenshot after start-up can be black; take another once the editor has drawn a frame.

The editor ignores shortcuts and canvas strokes while its window is unfocused. On a desktop, click the window once. On a virtual display with no window manager, mark it focused over the protocol, using the entity that `world.query` returns:

```sh
brp world.query '{"data":{"option":["bevy_window::window::Window"]},"filter":{"with":["bevy_window::window::PrimaryWindow"]}}'
brp world.mutate_components '{"entity":ENTITY,"component":"bevy_window::window::Window","path":".focused","value":true}'
```

## From an agent harness

[bevy_brp_mcp](https://crates.io/crates/bevy_brp_mcp) is an MCP server that wraps these methods as tools, including launching the app and reading its logs. Its 0.24 release targets Bevy 0.20. Installing it and adding it to a harness is a choice for whoever runs the agent; nothing in this repository sets it up.
