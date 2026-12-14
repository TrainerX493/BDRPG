# A recorded walk through Lantern Abbey

[Ticket #22](https://github.com/TrainerX493/BDRPG/issues/22). Clean release `5afadabcf5a8bf8d915d2cd3a3c263512da6c6ad` compared with clean detached `183b8a052ed45702c867da7bdb1413f3dee923d5`, from the repository root on Linux, headless Sway, Intel Iris Xe, Vulkan, Mesa 26.3.1. The [script](../../../../fixtures/abbey-tour.json) fixes a route and seed (493), not random input. This is a recording of the native dock, not interactive Play. Master did not have a recorder, so there is no pre-feature video.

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
| `195e307b6ded615380c4b1f3be7db73650e7359f86e0cfd109343cd116451948` | Recording editor |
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

The workspace and desktop verification scripts passed (158 Rust tests per workspace profile, 39 Workshop tests and 81 editor tests), as did editor formatting and warning-denying Clippy in both profiles. In a disposable checkout of the recording revision, apply one group from [mutation-controls.json](mutation-controls.json) at a time to unmodified sources. Each row is file, unique original text, replacement and test filter. Run `cargo test --release --locked --manifest-path desktop/Cargo.toml -- FILTERS --test-threads=1` with those names. Both groups failed their [expected tests](checks.json): 9 and 3 respectively. These are grouped controls, not a repository-wide mutation score. The comparison helper also rejected changes to image size, step, sample, viewport, seed, overlay, input fingerprint and a bad PNG header in a two-frame copy.
