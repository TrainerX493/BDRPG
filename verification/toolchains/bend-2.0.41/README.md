# Bend 2.0.41 for new proof replay

Use the official Linux x64 archive from [Bend v2.0.41](https://github.com/bendlang/bend/releases/tag/v2.0.41) with direct Lean 4.34.0. Verify the archive SHA-256 against [evidence.json](evidence.json) before extracting into a new directory. Keep the adjacent executable, Base and BendTT source together and check their digests. Do not overwrite 2.0.40. Linux executable and compiled-kernel digests are platform-specific.

For offline proof replay, copy only the exact source closure from each existing package manifest to fresh scratch. Preserve the documented relative paths (legacy Diagnostic Identity and First Contact use flat copies). Use fresh HOME/cache/temp/output, disable networking and telemetry, leave BENDTT unset, and put pinned direct Lean binaries on PATH. Run one proof at a time with bounded command time, 6 GiB memory and no swap. Invoke the existing package entry using the absolute 2.0.41 executable and --verdict; emit a separate BendTT book with -o, verify the expected digest and check it directly with the newly built kernel. For an archived negative control, change only the reviewed proof body in a separate emitted copy, keep the theorem type and other definitions untouched, and match the intended rejection and recorded digests. Unexplained drift stops review. Leave the historical package-specific --kernel paths on their original tool locks.

Heading only: verify the existing Heading lock before copying, then replace only the scratch heading_turns.bend with [the 2.0.41 proof overlay](heading_turns.bend) and verify its versioned digest. The original proof fails in 2.0.41 at period because Base modulus uses Nat.mod.go rather than Pair.snd; the overlay ports proof steps, not the approved declaration, specification or model. The historical file stays in place for 2.0.40.

R2 and Plan did not pass their original archive byte gates. Their separately verified versioned books retain both exact R2 roots or the exact Plan root respectively. R2 coalesces one generated helper and shifts identifiers; Plan specializes the projection inside the official Base modulus. Both versioned positives and intended rejections were repeated independently. The other archive-equal entries matched their complete historical books. Deletion shares the pilot with B3's negative control; no separate deletion negative is claimed.

These are pure proof-tool replays, not Rust, editor, or OS-input results. Historical .40 manifests and evidence remain immutable. CI continues to check source pins only, without installing or running Bend.


## Replay one manifest entry

Choose a single entry in evidence.json. Verify the referenced immutable historical source manifests against the checkout at the manifest's base. Stage only the listed mounted_bend_files under those same repository-relative paths, or copy each source in flat_sources to its named basename in one scratch directory. Those flat packages invoke proof.bend from that directory. For the other entries, change to the staged entry's parent and invoke its basename. Heading additionally applies only the versioned scratch overlay described above. R2 must retain both sets of cross-package model sources in the listed repository-relative paths. PW1 starts within its staged model directory. Use the separate listed entries and closures for the R7 support and canonical runs.

Inside the offline scope, start with fresh, empty directories for HOME, BEND_LIB, XDG_CACHE_HOME, TMPDIR and output. For example, with absolute paths to the verified Bend executable and the direct Lean 4.34.0 bin directory, and SCRATCH already created for this one replay:

    mkdir "$SCRATCH/home" "$SCRATCH/bend-lib" "$SCRATCH/cache" "$SCRATCH/tmp" "$SCRATCH/out"
    export HOME="$SCRATCH/home" BEND_LIB="$SCRATCH/bend-lib"
    export XDG_CACHE_HOME="$SCRATCH/cache" TMPDIR="$SCRATCH/tmp"
    export BEND_NO_TELEMETRY=1
    export PATH="$LEAN_BIN:/usr/bin:/bin"
    unset BENDTT
    OUT="$SCRATCH/out"

Use a scope capped at 6 GiB of memory with no swap. From the entry directory, run the following separately, preserving each command's stdout, stderr and exit status. After the verdict, select KERNEL as described below before invoking the direct check:

    timeout 300s "$BEND" "$ENTRY_BASENAME" --verdict
    timeout 300s "$BEND" "$ENTRY_BASENAME" -o "$OUT/stock.bendtt"
    sha256sum "$OUT/stock.bendtt"
    LEAN_STACK_SIZE_KB=4194304 timeout 300s "$KERNEL" "$OUT/stock.bendtt"

KERNEL is the sole newly built BendTT file in scratch HOME/.bend/bendtt/*/bendtt. Before using it, verify its exact manifest digest; require exact success from both proof checks, expected definition count, the full emitted stock digest, and one occurrence of each named root with its digest. A root digest is SHA-256 of UTF-8 type, LF, trimmed body, LF. Definitions in these emitted books are separated by blank lines; each header is NAME, space-colon-space, TYPE, space-equals, LF.

For each asserted negative, select the named root's unique block; verify its original, untrimmed body digest (excluding the blank-line separator), and replace that body only with replacement_body from the manifest. Verify the resulting byte digest before invoking the same kernel directly on this separate book. Require the recorded exit status, empty stderr and exact raw stdout digest; preserve outputs on failure. No model edits or historical helper-corruption controls are part of this path.

For R2 and Plan, use their *versioned* stock digests for the emitted .41 book (and leave the prior exact-.40-byte non-passes in the record). Heading uses its overlay first, then its versioned stock digest. Do not call the .40-strict historical wrappers for any versioned entry. The receipt_input_seal_sha256 identifies the captured reviewed input inventory; it is not an additional checkout file or a claim that raw private receipts are published.
