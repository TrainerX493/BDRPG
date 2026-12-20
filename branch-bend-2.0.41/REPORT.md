# Bend 2.0.41 archived-proof replays

Source base: `703f9ad1a0def732b84843cff9a9a4143260372c`. The reviewed toolchain documentation candidate is `8ed9da7f08015596f261560d618c0262618cbf64` (tree `d614d9a8eff7889f540472659437019e65434bf7`).

The official Bend 2.0.41 release with Lean 4.34.0 independently accepted all 14 exact archived proof-package replay entries. For 13 entries, a separate direct checker run rejected the documented invalid proof for the intended reason; deletion has no separate negative in this trial. [Replay evidence](replay-evidence.json) records source closures, named roots, the accepted emitted books and the available deliberately invalid books and diagnostic digests.

R2 and Plan use individually checked versioned emitted outputs, not replacements for the original 2.0.40 archival byte checks. Heading uses a separate proof-helper overlay for the equivalent Base projection. The original non-passes and archive data are kept; no locked statement, specification or model changed.

Scope: pure proof toolchain compatibility, not a new law, a new Rust correspondence result, or an editor check. GitHub Verify checks Bend source pins, not these offline checker runs.
