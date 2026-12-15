# Ordinary graded floors: replay archive

Synthetic data only. Use isolated, disposable checkouts and the repository's pinned toolchain. Do not run these controls against an existing project or installed application data. The [review index](../../GradedFloors.md) links to the verdicts. [Failure history](History.md) distinguishes the original captures and the failed checks from the corrected evidence.

| Record | Purpose |
| --- | --- |
| [Initial editor](initial/Editor.md), [kernel](initial/kernel/README.md), [project](initial/project/README.md) and [first gate](initial/worker-gates.txt) | Earlier local work on the first profile. These include intentionally superseded behavior. |
| [First review](r1/README.md) | Exact reproduction inputs from independent R1. Preserve the failures as reported. |
| [Corrections](corrections/README.md) | Classifier, path, first click and the first exact-contact implementation. |
| [Continuous floor](corrections/plane/README.md), [camera](corrections/camera.md) and [both crests](corrections/scene.md) | Revised geometry, numerical oracles and supporting controls. |
| [Second review](r1b/README.md) | Local default checks, independent probes, the three new findings and the actual hosted failures. |
| [Reinspection](r1c/README.md) | Contact at flat stops and wall bases, two-color preview, editing typed heights and legacy-tape comparison. |
| [Fourth candidate](r1d/README.md) | Giving the shared wall edge to one material and applying arrow presses in the right order. |
| [Fifth candidate](r1e/README.md) | Keep the selection across sign and digit changes and keep pending edits when pressing Tab. |
| [Sixth candidate](r1f/README.md) | Keep keys with the intended field, group the view without rounding edits, set a shared default for new floors, save inside a known copy, and reject mismatched project bindings. |
| [Seventh candidate](r1g/README.md) | Preserve the first Floor and Fill target while the signed height and view label change. |
| [Eighth candidate](r1h/README.md) | Show the actual target height before the first Fill; check occupied and empty centers, repeated Save and legacy maps. |

## Checking the archive

The original validator records are pinned to the commits where they ran. Use the revision in each recipe, not a later checkout. The original UI screenshots are on the evidence branch. The [R1](r1/README.md), [R1b](r1b/README.md), [R1c](r1c/README.md), [R1d originals](r1e/README.md), [R1e and R1f originals](r1f/README.md) [R1g editor controls](r1g/README.md) and [R1h independent captures](r1h/README.md) replays explain how to reassemble and verify them.

The seven earlier folders below each contain `SHA256SUMS` for the files as committed and `ORIGINAL-SHA256SUMS` for the original run. Twelve whitespace differences keep the source archive clean: no logic, output rows or fixture bytes were rewritten. In a disposable copy only, the checksummed originals can be reconstructed as follows:

- `initial/kernel/mutations.py`: append one space before LF on line 37 (after the comma following `"navigation.rs"`).
- `initial/project/CHECKS.txt`: append one LF.
- `r1/storage/run.sh`: append one LF. The run script prints its own digest, so use this original form when comparing that line to the recorded output.
- `corrections/plane/extra-cases.txt`: append one LF.
- `r1b/kernel/src/main.rs`: append one LF.
- `r1b/storage/`: append one LF each to `README.md`, `run.sh`, `probe.rs` and `asset-check.py`. The original manifest’s SHA-256 is `f30e1de731c51efadb0bc1687bd41c8e6c011cbd6cc8695bc79a124d99341f22`.
- `r1d/independent-ui/`: append one LF each to `widget.rs` and `README.md`. Add one space before the LF on line 15 of `gates.sh`. The original manifest’s SHA-256 is `3cb731d6862eba183bc98c2d9d2fcf33b8295fe39a090a56a046bb5dd94b45f2`.

Run `sha256sum -c ORIGINAL-SHA256SUMS` inside each restored folder, or use `sha256sum -c SHA256SUMS` on the archived copies.

The separate [document-pairing controls](r1f/README.md) also record how to restore the trailing blank line in the original worker log and check its manifest.
