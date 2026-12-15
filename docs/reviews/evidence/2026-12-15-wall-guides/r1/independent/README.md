# Wall guides R1: independent replay

Base 91d12a0217898f2710446dbd1b4d843e280fb570 (tree c9a87e0380bdc17ca0a7b3766581b9066b4ddcb4). Clean detached head d064a1825090c1b3eb5cd86c23d63fb81681e126 (tree 9cce3105e67e0cc5b9e71b9c8c76976f453b2980). Packet: 697f6ca4adaab75fa0d635219c848ed40f3136d4, subtree branch-p4-wall-elevation-guides. No network required with these objects, toolchains and locked dependencies present.

## Checks

The exact offline commands and exits are in steps.txt. Rust 1.100.1, Linux x86_64, Cargo jobs 2, incremental disabled, dev debug 0, isolated copies of compiled dependency caches, default features only. The release binary I built has SHA-256 0767aa25c351e566f87e9150859bb0513e08d4dd28b663e12de5976f365de8cd; it is not the submitted executable. Both profiles passed 240 workspace and 192 desktop tests each. All 24 Workshop and 15 UI tests, 12 batched input cases and isolated picker cases passed. Ordinary system temp for verify-desktop.sh reached the missing socket (No such file or directory, os error 2), unlike the long socket name in the submitted run. Both expected picker mutations exited 1 with AssertionError. The deliberately invalid fixture index in the scratch test did not fail that test. Source hashes, not proof checking.

Set R to this receipt directory, P to the pinned packet subtree, B to the submitted bench.rs and S to a fresh scratch directory. Resolve all four before changing directories. Use the repository's toolchain, Python 3 with Pillow and the following settings; run serially. From the clean candidate checkout:

```bash
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
cap python3 -IB "$R/check_packet.py" "$P"
cap cargo build --manifest-path desktop/Cargo.toml --release --locked --offline --message-format=json > "$S/artifacts.json"
cap python3 -IB "$R/build.py" "$S/artifacts.json" "$S/cpu"
cap python3 -IB "$R/time.py" "$S/artifacts.json" "$S/cpu" "$B"
```

packet.txt checks all published files, selected native differences and close contacts. It measures minima in a clear column and detects the first pixel different from that wall at each floor center. The four 2.525 m captures meet the intended 5+5. crosschecks.txt separately records checks against local original builds, source copies, traces, native files, smoke records and unscaled crops, not bundled here. cpu.txt compares untouched renderer sources from both git objects with the same dependencies. time.txt repeats the supplied 33-section protocol on those sources; final columns are count, minimum, median and maximum microseconds. This excludes window, upload, entire app latency and map compilation.

## Additional synthetic native cases

Run only on a disposable, private, input-free headless Wayland seat. I used isolated Sway, 1920×1080, Vulkan on Intel Xe, Mesa 26.3.1, no desktop input or optional features. Select the clean release executable in PATH. Each run uses a fresh directory, seed 750250, map 1, north-facing frame 0 then a right turn (9 samples), fixed visible settings as in the commands. Output directory names must be new. From S:

```bash
cd "$S"
python3 -IB "$R/mid.py" "$P"
pair() {
  cap bdrpg-editor mid --size 1280x720 --scale 1 --theme "$1" --map 1 --view 1.5,1.75,33 --elevation 0 --color-elevations on --tour tour.json normal
  cap bdrpg-editor mid --size 1760x1000 --scale 1.9541985 --theme "$2" --map 1 --view 1.5,1.75,33 --elevation 0 --color-elevations on --tour tour.json large
}
pair light dark
mkdir contrast
(cd contrast && python3 -IB "$R/mid.py" "$P" && pair dark light)
for v in whole whole-range flank; do
  mkdir "$v"
  (cd "$v" && python3 -IB "$R/extra.py" "$P" "$v" && pair light dark)
done
cap python3 -IB "$R/measure.py"
```

The input, run, sidecar and trace hashes identify this build and renderer; other machines need not match their bytes. native.txt gives measured red-channel minima, not synthetic pictures or drawn ticks. Pixel coordinates are zero-based.

- **mid:** Only change the supplied stepped-250 cell size to 1600 mm and set the observer (#21) z to 2. Eye (2.4, 0.75, 4.0) faces the wall at z=0.1. A 25 mm interval spans 2.934 texture pixels but only 1.501 output pixels at 1×. At x=900 the 0.25 m to 0 m span shows five intervals. During the first three turn samples it shows six, seven, then eight instead. At x=1000 in the large control the same height span always shows ten. Preview pixels are identical between themes in each of the ten frames per size.
- **whole:** Set 25 mm per level; #21 at −360 tenths keeps the same eye height. Loaded synthetic data only, outside the ±12-level painting range. Minors are gone; whole marks still alias to 3 px spacing instead of 1.50. **whole-range** reproduces this with the original −36 tenths (−3.6 levels) and 1.56 m eye. Both use a custom dimension, not a claim of a UI setting.
- **flank:** 750 mm cells, generated sides, an eleven-floor lane with a smooth equal-rise middle. At 768 px, curved bands appear even without downsampling. At row 526, offset (48.5,208.5) from the optical center, the right flank's 0.275 m separation gives 4.41 vertical px per tenth, but about one px perpendicular to the guides. A change of nearly one tick across a single column aliases into low-frequency arcs. The bands move with the camera.

For a fix, test the final native pixels: hide unresolved tiers independently without false intermediate pitches, including on grazing faces. Preserve countable clear contacts and re-evaluate when output scale changes even if the internal texture stays capped. No source or attached project was edited.
