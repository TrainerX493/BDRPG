# Test plan

The first playable slice has Rust tests for passage joins and forward/backward travel. The table describes the full prototype targets. Use original fixtures and record the revision, environment, command or manual steps, and observed result.

| Case | Check | Expected |
|---|---|---|
| T1 | Apply successive default rotations and wrap | G alternates two four-direction sets offset by 45°. Two presses restore the original set. Any denser heading option remains undecided. |
| T2 | Compile open neighbors then insert a wall or door | Open neighbors connect. A wall blocks. A door follows its gate rule. |
| T3 | Meet two open ends at a 45° change in direction. Try equal heights, the chosen step limit, and one elevation increment above it. | Equal heights auto-join level. At the limit, steps appear and allow travel both ways. Above the limit, the ends stay separate unless explicitly connected. |
| T4 | Walk underneath an upper surface and take the stair | Stacked surfaces stay distinct. Stair leads to the authored upper anchor. |
| T5 | Draw then erase an element | Map overlay, geometry and graph reflect the same revision. |
| T6 | Save, reload and compile fixture | IDs, heading and elevation survive. Derived behavior matches. Invalid references produce diagnostics. |
| T7 | Press forward through the angled join, attempt a blocked route, then inspect the sign | Forward follows the passage without a turn input. With a wall ahead and a side exit open, position and facing stay fixed. No turn prompt appears. Text displays on interaction. Camera smoothing does not change the committed anchor. |
| T8 | Swap Map List and Outliner | Map switching stays separate from inspecting contents and behaves predictably on selection changes. |
| T9 | Exercise obstruction modes when implemented | Eligible objects fade, sphere cast adjusts camera position, and visual behavior preserves collision. |
| T10 | Run shared valid and invalid fixtures through Rust and Bend during the spike | Record parity, divergences and tool failures with scope. Treat this as empirical evidence. |

Prototype exit target is T1–T7 on the original fixture. T8–T9 follow applicable UI slices. Record T10 independently as a feasibility outcome.

## 2026-12-02 session evidence

The workspace provided no usable Git revision. Git 2.56.0 found no repository metadata in the read-only .git directory. The host was Omarchy Linux x86_64. Rust 1.100.1 and Cargo 1.100.1 were installed in a temporary rustup toolchain with native and wasm32-unknown-unknown targets. Node 26.14.0 and Python 3 were available. pkg-config found X11, Wayland client, Vulkan, ALSA, libudev and XCB render/shape/xfixes. These package checks do not establish renderer operation.

On this host the following environment selected the existing toolchain. Other installations can use their normal Cargo PATH.

```sh
export CARGO_HOME=/tmp/bdrpg-cargo
export RUSTUP_HOME=/tmp/bdrpg-rustup
export PATH="$CARGO_HOME/bin:$PATH"
```

| Execution | Observed result and scope |
|---|---|
| Original package, `cargo test --workspace --locked --offline` | Both original passage tests passed before changes. |
| `RUSTFLAGS="-D warnings" cargo test --workspace --locked --offline` | 12 Rust tests passed, including the two passage regressions. No Rust doc tests are defined. |
| Cardinal graph property test | Enumerated 16 occupancy masks × 81 edge assignments on a 2 × 2 grid, checked expected directed links, valid endpoints and independence of floor insertion order. Assignments on absent cells can describe equivalent maps. |
| Heading and elevation tests | All 256 byte values for strict heading parsing, both brush sets, workshop vectors, signed normalization including i32 extrema, canonical edges near coordinate limits and every i16 elevation round-trip through meters. |
| Same revision, T2/T5 | Changed the archive's door from its opposite face to a wall, then opened it. Checked the plan edge, solid blocks, both graph directions, permitted/blocked playtest, prior preview isolation and undo/redo. Measured geometry was tested in memory. |
| T4, T6 subsets | Stacked cells stayed separate. An explicit directed stair granted access. Canonical authored records rebuilt the same maps and links. Invalid references and duplicate IDs were rejected. Disk persistence and a rendered bridge remain pending. |
| Rust deletion and transactions | Compared 54 choices of removed/source/destination IDs and link presence with the membership rule. Tested preservation of unrelated data, cleanup of incident links, rejected batch rollback and redo branching. |
| `cargo run --example walk -- archive 2 4 5 1` | Crossed door 1→2, walked through 4 and 5 and returned by portal 5→1. Requesting `archive 5` from the start returned exit 1 with a missing-connection diagnostic. The cardinal fixture walked 10→20→30→40. |
| `cargo build --workspace --locked --offline --release`, `python3 editor/build.py`, `node tests/workshop.mjs` | Native release build and Wasm packaging succeeded. All six JSON cases exercised the payload in the rebuilt HTML. Browser UI inspection was blocked by the local-file URL policy. |
| `cargo check --manifest-path spikes/desktop/Cargo.toml` | Registry DNS failed before fetching Bevy. No native window run or pointer test. Repeat with `cargo run --manifest-path spikes/desktop/Cargo.toml` and click the probe button on a host with dependencies. |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Components absent. The user-local rustup component download also failed at DNS. Formatting and Clippy remain unchecked. |
| `bend verification/PROOF.bend --verdict` | Exit 127, executable missing. No checked proof, backend, differential result or Rust/Bend integration. |

Use the locked root workspace for compilation and regression checks. Run the desktop probe independently until its dependencies resolve and the window is verified. Run the checker separately and inspect its verdict before recording any formal guarantee.

The final all-target Cargo check passed with compiler warnings denied. The same 12 Rust tests also passed under the release profile. Node syntax checks passed for the three existing editor scripts. Local file links in the top-level project documentation resolved.

### Session file inventory

| Area | Files |
|---|---|
| Rust kernel | src/lib.rs, src/spatial.rs, src/dungeon.rs, src/navigation.rs, src/records.rs |
| Runnable examples and fixtures | examples/walk.rs, fixtures/cardinal.rs, fixtures/door_and_shortcut.rs |
| Tests and formal experiment | tests/kernel.rs, tests/workshop.mjs, verification/passage-cases.json, verification/PROOF.bend |
| Desktop feasibility | spikes/desktop/Cargo.toml, spikes/desktop/src/main.rs, .gitignore |
| Documentation | README.md, CHANGELOG.md, docs/ROADMAP.md, docs/DATA-MODEL.md, docs/ARCHITECTURE.md, docs/DESIGN-DECISIONS.md, docs/FORMAL-VERIFICATION.md, docs/TEST-PLAN.md |
| Rebuilt output | target/Passage Workshop.html and native/Wasm Cargo build artifacts |
