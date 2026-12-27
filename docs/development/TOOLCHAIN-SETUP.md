# Provision the developer toolchain

Use the exports below for routine preflight; installation and fetching are only for provisioning, never preflight. Follow [the guarded build rules](WORKFLOW.md#developer-setup).

[rust-toolchain.toml](../../rust-toolchain.toml) pins Rust 1.100.1 with rustfmt, Clippy and the wasm32-unknown-unknown target, and rustup selects it inside the repository. You also need a C linker (`cc`), Python 3 and Node.js (verified with 3.14 and 26). The desktop editor also needs [Bevy's Linux system packages](https://github.com/bevyengine/bevy/blob/main/docs/linux_dependencies.md), which your distribution installs with root. Rust itself installs in your home directory without root:

```sh
export CARGO_HOME=$HOME/.cache/bdrpg/cargo RUSTUP_HOME=$HOME/.cache/bdrpg/rustup
export PATH="$CARGO_HOME/bin:$PATH"
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --no-modify-path --default-toolchain none
rustup toolchain install    # from the repository root: installs the pinned toolchain
cargo fetch --locked        # the suite runs offline
```

Any user-local `CARGO_HOME` and `RUSTUP_HOME` work; these are the ones the development host uses. If a shell reports `cargo: command not found`, `$CARGO_HOME/bin` isn't on its PATH: run the exports again or add them to your shell profile. `tools/verify.sh` finds Cargo through `CARGO_HOME`, or `~/.cargo` when it is unset.
