# A recorded walk through Lantern Abbey

[Ticket #22](https://github.com/TrainerX493/BDRPG/issues/22). Clean release `4e6a5d105f97c89209c2528822ce11503fcb352b` compared with clean detached `183b8a052ed45702c867da7bdb1413f3dee923d5`, from the repository root on Linux, headless Sway, Intel Iris Xe, Vulkan, Mesa 26.3.1. The [script](../../../../fixtures/abbey-tour.json) fixes a route and seed (493), not random input. This is a recording of the native dock, not interactive Play. Master did not have a recorder, so there is no pre-feature video.

## Replay

On a working display, use Python 3.9+ and FFmpeg with libx264. Start with fresh output paths and a new, synthetic demo, never an existing project. From the root:

```sh
set -eu
mkdir -p .evidence
cargo run --release --locked --example demo_project -- .evidence/abbey
cargo build --release --locked --manifest-path desktop/Cargo.toml
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-a
python3 tools/record-tour.py .evidence/abbey fixtures/abbey-tour.json .evidence/take-b --compare .evidence/take-a
for file in trace.jsonl tour.mp4; do
  cmp ".evidence/take-a/$file" ".evidence/take-b/$file"
done
cmp .evidence/take-a/trace.jsonl docs/reviews/evidence/2026-12-14-i22-motion/trace.jsonl
```

Open `.evidence/take-a/tour.mp4`. The same directory holds the [command](command.txt), [JSON Lines trace](trace.jsonl), numbered PNGs and per-frame JSON. The pinned PR animation is a 1024×576 GIF of all frames. Large native captures stay in the generated folder. See [the capture policy](../../../agents/z-stack.md#scripted-motion) to chart [metrics.json](metrics.json) with Z-Stack. Both takes had the same peak eye movement per sample (0.4732510288065832 m). This is a repeatability check, not a speed claim.

| Frame | What to verify |
|---:|---|
| 0 | [Start](start.json) on Tile Space 288, looking north. |
| 27 | The actor stays on 242. The edge through Door 1 is physically clear but permission is false. |
| 36 | Same edge, permission granted. The actor reaches 219. |
| 54 | The stairs reach 173. The eye has risen 1 m along the flight. |
| 81 | No link to 104. The actor stays on 127, without inventing a collision. |

The actor ID is the committed endpoint. The eye eases over nine samples per input. Each of the 82 [frame pairs](paired-artifacts.json) matched byte-for-byte on this host, including the PNG and metadata. Each sidecar sample matched the trace at that index. The MP4 has one video stream, 1366×768, 12 fps, 6.833 s. Driver and encoder differences may change image or video bytes on another host.

| SHA-256 | Artifact |
|---|---|
| `1720e9b1fe651dfe57760d2f1028feafe577c212d2b3046a799430cc77ad3c99` | Before editor |
| `feaafc9df9d4e372121c9f6d0f266b72113bd68cb68731fce32c2aceb7aea95d` | Recording editor |
| `16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe` | Generated project.json before and after |
| `12664fcd7860a6f62f4e830864f1b787c0abfc03337cabcd53ee8f7ac274e94c` | Both traces |
| `9cfef58a7241bd91a3125b6c0e27665e156204c42441493eca2d5fc256f3b156` | Both MP4s |

## Controls

To separate permission from geometry, copy the fresh `.evidence/abbey/project.json` to a **new** `.evidence/low-door/project.json` and change only `"door_height_mm": 2200` to `"door_height_mm": 1799`. The body is 1800 mm. Run:

```sh
desktop/target/release/bdrpg-editor .evidence/low-door --size 1366x768 --scale 1 --color-elevations on --tour fixtures/abbey-tour.json .evidence/door-below-body
cmp .evidence/door-below-body/trace.jsonl docs/reviews/evidence/2026-12-14-i22-motion/low-door.jsonl
```

The [low-door trace](low-door.jsonl) and 82 sidecars agree. Both attempts (frames 27 and 36) stop at 242 with Door 1 as the obstruction and permission not queried. Both input projects remained unchanged.

For [ordinary stills](ordinary.json) use each clean release with `.evidence/abbey --size SIZE --scale SCALE --theme THEME --color-elevations on --capture NEW.png` in the same environment. For both 1366×768 and 1280×720, dark 1× and light 1.5× matched across versions, including metadata except for the commit. The tour itself reserves a wider right dock than an ordinary launch, so the opening Map View fits the same map in less space.

The workspace and desktop verification scripts passed (158 Rust tests per workspace profile, 39 Workshop tests and 81 editor tests in both debug and release), as did editor formatting and warning-denying Clippy in both profiles. In a disposable checkout of the recording revision, apply one group from [mutation-controls.json](mutation-controls.json) at a time to unmodified sources. Each row is file, unique original text, replacement and test filter. Run `cargo test --release --locked --manifest-path desktop/Cargo.toml -- FILTERS --test-threads=1` with those names. Both groups failed their [expected tests](checks.json): 9 and 3 respectively. These are grouped controls, not a repository-wide mutation score. The comparison helper also rejected changes to image size, step, sample, viewport, seed, overlay, input fingerprint and a bad PNG header in a two-frame copy.

## Independent review corrections

[First review and original evidence](https://github.com/TrainerX493/BDRPG/pull/85#issuecomment-7688383606). The first revision passed the release suite but failed two desktop tests in CI: both dropped pending texture updates in a headless egui frame. The tests now explicitly discard the output. The debug suite passes with assertions on (`cd desktop && CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test --locked --offline`).

To replay the [comparison controls](comparison.py), start with the clean sample above and new paths:

```sh
set -eu
e=docs/reviews/evidence/2026-12-14-i22-motion
bin=desktop/target/release/bdrpg-editor
printf '%s' '{"seed":493,"steps":[265]}' > .evidence/one.json
for level in 0 4; do
  "$bin" .evidence/abbey --size 1366x768 --scale 1 --color-elevations on --elevation "$level" --tour .evidence/one.json .evidence/level-"$level"
done
python3 "$e/comparison.py" .evidence/level-0 .evidence/level-4
```

The [original reader accepted all five mismatches](comparison-results.txt). The correction checks CRC-32 over each PNG against its own sidecar, including bytes after the header. It can use Python's standard library. It does not recompute BLAKE3, authenticate a recording or require equal pixels across builds. Recapture older tours without CRCs. A direct `--compare .evidence/level-4` with that script and the helper's default elevation 0 exited 1 after recording the new video and wrote no metrics. Both takes had identical route traces, opening center and zoom.

[First and final samples](endpoints.jsonl) include PNG hashes and capture metadata. For the dock check, use the same one-step route at 1280×720 and 1366×768, dark theme, 1× and 1.5×. Check both frames 0 and 9. At 1280×720 / 1.5× Diagnostics clipped the Inspector in `5afadab`. The regression failed there before the correction. The new recording reserves space for the four rows. All eight frames show Tile Spaces and Boundaries. The standard 82-frame walk is pixel-identical to the first review, with the same trace and video. Only the sidecar commit and new CRC differ.

The independent [mixed fixture](mixed/project.json) exercises the maximum seed, quarter turns, Automatic Steps, an exact-fit door, ambiguous links, abstract stairs and portals. Pad [the script](mixed/steps.json) to exactly 4,096 bytes with spaces. From the same root and with the variables above:

```sh
mkdir .evidence/angles
cp "$e/mixed/project.json" .evidence/angles/
python3 -c 'from pathlib import Path; import sys; Path(".evidence/commands.json").open("xb").write(Path(sys.argv[1]).read_bytes().strip().ljust(4096))' "$e/mixed/steps.json"
"$bin" .evidence/angles --size 1366x768 --scale 1 --color-elevations on --tour .evidence/commands.json .evidence/angles-take
cmp .evidence/angles-take/trace.jsonl "$e/mixed/trace.jsonl"
```

The [109-sample trace](mixed/trace.jsonl) matched the first reviewer’s SHA-256 `d3f3b57df9942b15666d9143d0289e95c5a04a724d5fdb23d7904011f9fcd814`. Frame 63 has no unique route, 72 is an abstract stair, 81 blocks before permission, 90 denies a portal, and 99 cuts to the allowed destination.
