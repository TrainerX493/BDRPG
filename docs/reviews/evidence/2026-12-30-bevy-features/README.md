# The editor without the Bevy parts it doesn't run

Before is master at `45b98853`. After is `b7f7d12a`, which changes only `desktop/Cargo.toml` and `desktop/Cargo.lock`. Both were clean trees, built with Rust 1.100.1 on a 4-core Xeon at 2.3 GHz (Ubuntu 24.04, 15.7 GiB) and drawn by llvmpipe (Mesa 25.2.8).

## A first release build

`cargo build --manifest-path desktop/Cargo.toml --release --locked --offline --jobs 4` into an empty target directory, in the order before, after, after, before. The machine has no systemd session, so the memory guard in `tools/build-desktop.sh` was not used.

| | Before | After |
|---|---:|---:|
| Wall time | 440.0 s, 446.0 s | 268.7 s, 274.2 s |
| Crates compiled | 443 | 383 |
| Target directory | 2,366 MB | 1,784 MB |
| Editor binary | 202 MB | 102 MB |

The first After build was of the same manifest with Bevy's `png` feature still named. It changes nothing else: `image` enables PNG anyway, and both runs compiled 383 crates.

`before-crates.txt` and `after-crates.txt` list every crate with its features, from `cargo tree -e normal,build -f '{p} [{f}]'`. No crate or feature was added. `arboard`, `smithay-clipboard`, `egui`, `winit` and `ashpd` are the same on both sides. The `-remote` pair is with `--features remote`: `bevy_brp_extras` still brings in Bevy's own UI, sprites and materials there.

## Does it still draw and behave the same?

| Check | Result |
|---|---|
| `pictures.py`: 34 captures over 8 maps, and both tours | All 315 pictures and both traces are byte-identical. The 315 sidecars are equal in every field but the build's own `commit` and `dirty`. Repeated with master `2b1ebd3a` and its merge `c542427b` as Before and After: the same |
| `steps.py`, real pointer, keyboard and clipboard input through `tools/native-check.py` | 23 of 24 pictures byte-identical. `geometry-zoomed` differs, and differs between two runs of the Before build too: it depends on how the wheel events group into frames |
| `tools/native-check.py`, paint, save, pan and zoom | Passes on both. The pictures up to the pan are identical. After a drag, no two runs of either build match (four runs each) |
| `tools/verify-desktop.sh` on After | 662 tests pass, and all input and picker probes |
| X11 (Xvfb), dark and light captures | Byte-identical |
| `remote.sh`: a `remote` build driven over its port | Works. Its three pictures match the Before build's |

`pictures.py` fails if any run exits with an error or leaves out a picture, sidecar or trace, even when both builds do. It was tried with stand-in editors that fail one capture, leave out a picture and a sidecar, or stop a tour before its trace. It needs the example projects in one folder:

```sh
cargo build --locked --examples && E=target/debug/examples
$E/demo_project P/abbey; $E/bridge_project P/bridge; $E/walk create P/two; $E/strata_project P/strata; $E/dense_project P/dense 48
python3 pictures.py BEFORE_EDITOR AFTER_EDITOR P fixtures OUT
tools/native-check.py EDITOR P/abbey OUT --steps steps.py
bash remote.sh REMOTE_EDITOR P/abbey OUT
```

## What the log no longer says

The start-up log loses one line, `bevy_pbr::cluster: GPU clustering is supported on this device`.
