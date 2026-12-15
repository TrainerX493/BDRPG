# R1f: independent graded Save checks

Base a553bb85db7043ac52cc24bfbee22d78d5fda7a0, head eaf915fa10726845b3618fd4fa2c44d41ef95265, tree 3ab067945d45f73870fbe3d44df8ae885071b6c2.

## Replay

In a clean, disposable checkout of that exact head, put this folder at `.evidence/guard`. Use the pinned toolchain, a warmed locked Cargo cache and the normal Linux desktop dependencies. Use a non-root user on a trusted local Linux filesystem supporting hard links, directory locking, POSIX permissions and atomic no-replace moves. The probes use only new synthetic folders and a read-only private copy of the existing v1 fixture. Run from the checkout root, one command at a time:

```sh
set -euo pipefail
umask 077
(cd .evidence/guard && sha256sum -c SHA256SUMS)
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
cap bash .evidence/guard/tests.sh
cap bash .evidence/guard/run.sh > .evidence/guard-actual.txt
diff -u .evidence/guard/results.txt .evidence/guard-actual.txt
```

`tests.sh` selects default-feature stock tests. `run.sh` builds a distinct standalone test binary against Cargo's exact local library artifacts. It uses the GNU linker fsync wrapper only inside this test executable. Synthetic directory names, machine paths, build times and test order can vary. Neither fixture creation nor Save uses the previously installed editor. The run creates a separate private output folder each time.

## What to check

- The prior cross-document issue was observable even without a race. A valid owner must save successfully. A different owner, including an independently opened or byte-identical model, must fail with InvalidInput before a lock or publication. Each mismatch compares both copies' bytes, identity, mode, mtime and entry count. A stale but correctly paired owner must instead see Changed. A model can be moved and can create multiple independent destinations.
- The wire controls provide hand-authored positional v2, named v3, mixed, malformed and future inputs. They check high-water marks above 2^53 and raw metadata that a numeric parser could normalize. Exact height matters even when two heights share a visual band. The lane oracle uses the upper edge of the 500 mm footprint on the 0.15 m rise across 2 m, clipped to the two flat ends.
- The fixture-only fsync wrapper injects EIO at each sync, or performs a real same-length external edit to the active test manifest during staging. Failure before publication must preserve both unsaved changes and the original bytes. After publication, a sync error must leave a visible, reopenable copy and an updated baseline. This does not emulate power loss or validate hostile filesystem changes.
- The concurrent control starts two cooperating saves from the same baseline on a barrier. A single winner is required; the losing writer can see either contention or a stale revision. The winner's identity is intentionally not part of the deterministic output. A separate held lock tests the busy result directly.

## Independent results

All 106 selected tests passed (57 core, 6 session, 43 desktop). The stock receipt is stdout with timing suffixes and trailing blank lines removed. The independent probe ran twice on separate fixtures with identical stdout including the selected manifest hashes. The v1 fixture check compares unchanged source bytes and metadata, the upper level, and the number of boundaries and links, not a rewrite of v1.

For a separate before/after comparison, replay the original independent identity probe unmodified at the same corrected head. Use its companion folder from this review evidence, not the worker's replay. Set `EARLY` to the path of `identity-early`. The earlier results file records the original contrary result; the corrected probe should match `early-replay.txt` here:

```sh
(cd "$EARLY" && sha256sum -c SHA256SUMS)
cap bash "$EARLY/run.sh" > .evidence/early-actual.txt
diff -u .evidence/guard/early-replay.txt .evidence/early-actual.txt
```

Scope is a trusted local directory and cooperating writers. The marker describes the format, not an authenticated origin. Tests do not imply atomic compare-and-swap against a writer ignoring the lock, any guarantee after a final comparison, a power-loss guarantee, or support for other platforms.

## Native receipt check, eaf915fa only

The separate two-report synthetic subset is identified by `proof-hashes.json` SHA-256 `84509057d4471a7d136002e748dcb11bff45b040d8151229da804aee97def38a`. Set `SUBSET` to the directory containing that exact manifest, `save-inside` and `side-profiles`. This check does not target any later full evidence bundle or run the editor.

```sh
python3 -I .evidence/guard/check-assets.py "$SUBSET" > .evidence/native-actual.txt
diff -u .evidence/guard/native-receipt.txt .evidence/native-actual.txt
```

I inspected the supplied screenshots, including the first-copy warning, reopened #2, File menu, Saved #6, dirty #7 before and after refusal, long/short profiles and travel. The menu Save and outside refusal are separate from the initial session, not a single uninterrupted interaction. Reconstructing the documented #6 edit and one additional LF in memory reproduces both reported hashes from the untouched copy. Those two final files are not included; this checks consistency, not direct observation of disk state during capture. The supplied capture build stamp agrees with the worker release receipt; I did not run the native app. The 55-sample copy trace and side-camera samples are distinct from the short live travel shots.

This subset does not verify two native successful Saves in the creating session, a successful native shortcut Save, continuous native history, or all viewport, brush and keyboard controls. Do not infer approval of a different candidate, the full native interaction or the release.
