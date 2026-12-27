# Preflight commands

Read this for the precise commands applicable to changed Rust targets or Bend sources. [WORKFLOW § Local preflight](WORKFLOW.md#local-preflight-before-push-and-review) governs ownership, the guarded slot and reporting.

## Rust formatting and type checks

```sh
rust_pin=$(sed -nE 's/^channel = "([0-9]+\.[0-9]+\.[0-9]+)"$/\1/p' rust-toolchain.toml)
rustup run "$rust_pin" rustc --version
export CARGO_BUILD_JOBS=4 CARGO_NET_OFFLINE=true
```

| Check | Command from the worktree root |
|---|---|
| Root workspace format | `rustup run "$rust_pin" cargo fmt --all -- --check` |
| Desktop format | `(cd desktop && rustup run "$rust_pin" cargo fmt -- --check)` |
| Native kernel | `rustup run "$rust_pin" cargo check --locked --offline -p bdrpg --all-targets` |
| Native editor model | `rustup run "$rust_pin" cargo check --locked --offline -p editor-model --all-targets` |
| Desktop, default features | `(cd desktop && rustup run "$rust_pin" cargo check --locked --offline --all-targets)` |
| Desktop, when `remote` is affected | `(cd desktop && rustup run "$rust_pin" cargo check --locked --offline --all-targets --features remote)` in addition to the default check |
| Workshop's Rust/Wasm library | `rustup run "$rust_pin" cargo check --locked --offline -p bdrpg --lib --target wasm32-unknown-unknown` |

Use `--lib`, `--example NAME` or `--test NAME` instead of `--all-targets` if the change is confined to that target. Run the affected optional features explicitly with `--features NAME`; a default check does not cover an opt-in feature. A formatting failure reports a diff without rewriting the files. `cargo check` type-checks the selected configuration; it does not run tests or replace an actual build. A Desktop check need not start the editor.

## Bend frontend preflight

For changed Bend sources, check the exact entry and its import closure before review. Verify the package's source manifest or record and recheck the digests for a new candidate. Use the executable and adjacent Base identified by the [applicable tool lock](../FORMAL-VERIFICATION.md#toolchain-for-new-verification-work). Stage only those sources in disposable scratch, preserving package paths and using the isolated offline environment in the [current toolchain instructions](../../verification/toolchains/bend-2.0.41/README.md#replay-one-manifest-entry). From the staged entry's directory, invoke the verified absolute executable with telemetry disabled:

```sh
BEND_NO_TELEMETRY=1 "$BEND" "$ENTRY_BASENAME" --check-only
```

Record this as a frontend syntax/type result only. Do not start Lean or use `--verdict` for this step. The proof, intended-failure controls, independent review and exact-law signatures still follow the [formal verification rules](../FORMAL-VERIFICATION.md).
