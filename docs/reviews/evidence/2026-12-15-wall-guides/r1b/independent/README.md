# PR 112, R1b independent replay

Base 91d12a0217898f2710446dbd1b4d843e280fb570. Prior rejected build d064a1825090c1b3eb5cd86c23d63fb81681e126. Clean detached candidate e012ab0703530190d90fae89764b317cae8a0956, tree 8834f944eb74616defc281602ee62c6ab0668ace. Packet: 5372b9afedc7f11c190abb1acf8d904ebbd4c36f:pr-112. See SHA256SUMS for this receipt.

## Commands

Use the repository toolchain/environment (Rust 1.100.1, Linux x86_64), default features, offline locked dependencies, a fresh detached checkout of the candidate and the pinned local git objects. Set R to this receipt, P to the pinned packet directory, S to a fresh short private scratch directory, U to the submitted R1b worker evidence containing bench.rs (SHA-256 053590aa4a94b568e26aef244c4788e43497d446a07998b2f482c513892169ef). Resolve variables before changing directory. Run serially from the candidate root:

```bash
set -eu
umask 077
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
git diff --check 91d12a0217898f2710446dbd1b4d843e280fb570 HEAD
cap tools/verify.sh
d=desktop/Cargo.toml
cap cargo fmt --manifest-path "$d" -- --check
cap cargo build --manifest-path "$d" --release --locked --offline --message-format=json > "$S/build.json"
cap cargo clippy --manifest-path "$d" --all-targets --locked --offline -- -D warnings
cap cargo test --manifest-path "$d" --locked --offline
(unset TMPDIR; cap tools/verify-desktop.sh)
test -z "$(git status --porcelain)"
cap python3 -IB "$R/packet.py" "$P"
cap python3 -IB "$R/probe.py" "$S/build.json" "$S/probe" "$U/bench.rs"
exe="$PWD/desktop/target/release/bdrpg-editor"
mkdir "$S/n"
(cd "$S/n"; cap python3 -IB "$R/native.py" "$P" "$exe"; cap python3 -IB "$R/readout.py" "$P")
```

The build reused private reflink copies of third-party desktop dependency caches only, excluding bdrpg, editor-model and bdrpg-editor. Independent executable SHA-256 6200161b9f467121797c37d9fc13dd648f05ca67027dd907145178a46c1a4eb3. Stock commands exited 0. Both profiles: 240 workspace and 197 desktop tests including 69 Preview passes each. Strict host/Wasm and desktop Clippy, format, Workshop 24 + 15, walk and reachability, scratch fixture (intentional bad-index diagnostics), 12 input batches and isolated picker probes passed. The missing-bus fixture used the short system temp directory: No such file or directory (os error 2). Both picker mutations returned expected assertion failures. Source checks are not a proof run.

## Independent observations

- native.py uses a private no-input Sway compositor with a fresh synthetic home and the Intel Vulkan driver (Mesa 26.3.1). It requires Sway, kernel support and the Intel ICD used here. Do not substitute a live display. See native.txt for commands and hashes. readout.py uses Pillow. It compares the actual PNG and sidecar against the packet for 12 matching runs. Other drivers need not reproduce those exact bytes.
- readout.txt: projected 2.525 m wall contacts, not the near lip. Red minima in a clear column give ten intervals. First floor pixels at the center of each Tile Space hit the corresponding 0, 5 and 10 marks within one pixel for both finishes. At the separate 3.9 m camera, only the level endpoints remain at 393 px; 768 px resolves all ten. Light and dark Preview pixels matched across all 20 paired frames. Both 25 mm whole-unit controls suppress unresolved marks too. At the reflected flank anchors the apparent vertical pitch is 4.41 px but normal pitch is only 1 px. The remaining dark line corresponds to the whole level near tick 20, not a beat pattern.
- Additional left turns use 253 and 26 mm levels, observer at -3.7 levels. At 1.25x the initial 1.898 px minor and 1.951 px major pitches vanish; at 768 px they resolve. Raw minima during the fade are not equivalent to countable lines. For example, x=1329 at frame 2 of odd-m-light, rows 201..218, has red values only 167..168 between the whole marks. I saw no false intermediate scale. The fade intentionally gives up fine detail, not a guarantee of counting at every angle.
- cpu.txt: unmodified renderer sources with the same release dependencies, including the unmodified View block from the candidate for egui cache probes. Negative heights, 27.1 mm guides, 13 phases, both sides of a graded contact and an authored/generated corner. A first harness iteration addressed an offscreen row; the retained sweep uses only in-frame ticks. Independent suppressed-pitch cases include a tall 127 by 609 texture and enlarged output. Full-pixel controls exercised the older vertical material. All assertions passed. The standalone snippets leave unused entry points; strict application Clippy passed. The paired CPU measurements repeat the submitted 33-section or generated corridor protocol, alternating the middle pass, six warmups and 21 samples per pass, three passes. This excludes whole-app frame time, GPU and input.
- packet.txt verifies the pinned report images, hashes, commands, witness frames and traces from the packet. The packet supplies full images at selected steps rather than every raw frame.
- Additional local checks only (not prerequisites for the above replay): all 263 paired raw frames and original traces; byte identity of my 120 corresponding captures, sidecars and traces with the complete submitted runs; the original eight historical frames and their sidecars; ten exact phone crops; the original capture plan, release hashes and timing medians. These require the full working records, not distributed here. No live input, optional features, proof replay or cross-platform testing.
