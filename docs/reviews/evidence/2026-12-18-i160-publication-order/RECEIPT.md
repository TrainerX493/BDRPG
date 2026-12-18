# Wall Height Apply on [3a925f2](https://github.com/TrainerX493/BDRPG/commit/3a925f2527f408109dc0ba0ebc6b187ae8c5e603) · 2026-12-18

**All five logged runs published the change before the first frame without the dialog.** A one-frame delay left the old labels in that frame in all five controls. The [earlier checks](AUDIT.md) did not measure this order.

| Release build | First output without the dialog after Apply | Saved project |
|---|---|---|
| Stock | No instrumentation | 5/5 correct |
| [Logging only](observed.patch) | 3.750 m, Revision 1, Unsaved in 5/5. All 17 closed frames between Apply and Save agreed. | 5/5 correct |
| [One frame late](control.patch) | 3.000 m, Revision 0, Saved in 5/5. Each recovered on the next frame. | 5/5 correct |

The [driver](drive.py) used a [virtual Wayland seat](seat.py) in a private headless Sway session. It opened the Inspector on map 7, typed 3.750 and clicked Apply. Immediately before Ctrl+S, `project.json` still matched the original bytes. After Save, the whole parsed project matched [the seed](seed.json) except for map 7's height. Map 16 stayed at 3000 mm.

In [observed run 1](runs/observed-1/editor-observed.log#L372-L381), frame 185 still drew the dialog. One call for (7, 3750) committed the change, refreshed Session and returned `Ok(true)`. Frame 186 first omitted the dialog and showed the new values without an error. In [control run 1](runs/deferred-1/editor-deferred.log#L372-L380), frame 184 cleared the pending dialog. Frame 185 laid out the old labels before calling the setter. By the end of that frame Session had changed. Frame 186 drew the new labels.

[The check](verify.py) compares [fixed expectations](EXPECTED.md) with the final egui draw list after any repeated layout passes and before Bevy tessellates the text. It counts the Session commit after refresh. Logging can affect timing. The check cannot see every private write or tell which frames the compositor presented. egui retains the full text even when it truncates a label on screen. The settled captures show the full labels at 1280×720. Stock supplies endpoints only.

The original `verify.py` (SHA-256 `3ca87fe077e381ab6e646d2546d8e620c4c224db6afd1c240842ef92626b6e23`) produced `results.jsonl`. After the runs, `verify.py` and `preflight.sha256` changed so the committed copy checks each capture's hash against `screenshots.sha256` and rereads the two kept screenshots. Both versions give identical output.

## Conditions and replay

[Host](host.txt) · Linux, Rust 1.100.1, locked default release, Intel Iris Xe, Vulkan, Mesa 26.3.1. The editor opened at elevation 0 in dark mode at 1280×720 and 1× scale with default overlays and no simulation. Sway logged EGL and DRM errors and a missing swaybg. All captures completed.

The original check built stock and ran it five times, then did the same for the logging build and finally the delayed control. The stock build took 11m46s with a warm cache. The two rebuilds took 23s and 20s ([stock](build-stock.log), [logging](build-observed.log), [control](build-deferred.log)). Each run took about 7s including setup and cleanup. These times do not measure UI latency.

Run `python3 -B verify.py` here to recheck the [results](results.jsonl) against the [logs and project files](runs/). The [hash list](screenshots.sha256) records all 60 original captures. All 15 [ready](runs/1-ready.png) captures matched byte for byte, as did all 15 [settled Apply](runs/2-applied.png) captures. The verifier checks each group against its shared image. For the before and saved captures it checks only the hashes in the action logs against the list.

For a fresh comparison, run `bash rerun.sh /path/to/BDRPG` here. [The script](rerun.sh) prints the new directory, checks the [inputs](preflight.sha256), builds all three editors, then runs each five times. It checks all 60 fresh image files and requires the delayed control to fail on exactly the first closed frame. Its binary hash check compares the new files with hashes recorded during that same build. It does not require rebuilds to match the [original binaries' hashes](binaries.sha256).

[Source checks](source-checks.txt) · [Cleanup](cleanup-check.txt)
