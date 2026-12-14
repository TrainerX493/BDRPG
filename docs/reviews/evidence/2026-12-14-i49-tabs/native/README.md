# Synthetic native RSS comparison

`measurement-only.patch` is **not a product change**. It applies to the desktop entry point on both `730abe1a1a8ff09b553595e3ad5c47d4a5a4f5c8` and `df75ba7b7536b907322d1594bed17b97801ca966`. Use the normal release binary for clean runs. Apply the patch only in a disposable second checkout at the same revision for edited runs. Build serially with the same toolchain, options and memory cap: `CARGO_BUILD_JOBS=2 cargo build --manifest-path desktop/Cargo.toml --release --locked --offline`. Keep the binaries separate.

## Generate fresh fixtures

From a clean repository root on Linux, set `H` to the absolute directory of the headless history probe and `E` to this evidence directory (also absolute). The scratch copy below keeps the generator but replaces the two measurements with a copy of each fresh manifest. No editor or existing project is needed.

```bash
export F="$(mktemp -d)"
cp "$H/probe.rs" "$F/"
sed -e 's|^    \./probe ordinary .*|    install -Dm600 project.json "$F/native-$n/project.json"|' \
    -e '/\.\/probe bands /d' "$H/run.sh" > "$F/run.sh"
CARGO_TARGET_DIR="$F/target" systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- bash "$F/run.sh"
(cd "$F" && sha256sum -c "$E/native.sha256")
```

## Run one case at a time

Use a private display, an empty disposable config and home, and the same memory cap. Set `clean` and `edited` to absolute binary paths. Run from the folder containing the verified fixtures, replacing `8` with `1` and `4` for the other cases.

```bash
cd "$F"
n=8
"$clean" "native-$n" --map 1 --elevation 0 --size 1366x768 --scale 1 --color-elevations on
BDRPG_TABS49_PRIME="$n" "$edited" "native-$n" --map 1 --elevation 0 --size 1366x768 --scale 1 --color-elevations on
sha256sum -c "$E/native.sha256"
```

The patch requires the literal relative name `native-N`, rejects symlinked folders and manifests, and streams the exact BLAKE3 digest before opening. It checks every map before editing. Require `TABS49_CHECKED` then `TABS49_PRIMED`. Before Bevy starts, each map gets 50 size 1 Opening lines, 64 north sides each (x 32…95, z starting at 8 × map ID). Map 1 returns at revision 50; Floor and Freehand are restored. No tab is pre-opened beyond the initial map.

Visit all maps in order using the Map List, wait for each to settle, then return to map 1. Record the active map and the child’s Linux VmRSS and VmHWM in KiB at each stop (middle of three consecutive samples). Keep the same fixtures. Repeat the eight-map tour twice in each master process and in fresh clean and edited candidate processes for the three-return measurements. Discard changes, never save, and recheck all hashes. A process delta includes renderer, changed geometry, allocator retention and startup work. Use the separate headless probe for retained history, not an RSS subtraction.


## Repeated clean visits

Use two other fresh clean worktrees: apply `base.patch` to the master revision and `tabs.patch` to the candidate, **not** on top of the edited fixture patch. Build cleanly with the same flags. The patches only print the map ID, link count and the existing Rust counting allocator's live byte count following workspace layout. Run the command above for `native-8` with the corresponding binary. Do not set the prime variable.

Expand the Project panel to show all eight rows. Starting on map 1, make eight tours of maps 2–8 then map 1 using Map List. Let the editor settle on each map. Check the latest `TABS49_REVISIT` line for the correct ID and zero links. Sample the editor's own Linux `VmRSS`, `VmHWM` and `RssAnon` three times about 130 ms apart, recording the latest Rust count alongside each. Use the median at each stop. Check the status and image on return to map 1. Do not count the first layout as a return.

`live_B` covers requested Rust allocations, not allocator headers, fragmentation or native driver allocation. Return RSS may vary widely across process launches. The traces are measurements rather than byte-for-byte expectations.
