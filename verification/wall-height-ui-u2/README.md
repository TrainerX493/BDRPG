# Wall Height Apply UI bridge model (#160 U2 v3)

This is a proof about one ordinary, stable Wall Height dialog decision in a pure
Bend model. It starts with a typed draft, an independently supplied permitted
set, one proposed binding and logical choice, and fixed authoritative pre-state.
An allowed equal-height draft leaves Apply disabled; no command is dispatched
unless a ready Apply is chosen. A chosen valid, different height produces one
handoff to the bound map, one authoritative publication and one Changed result,
in that order. The relation checks the whole observed frame and effect record,
including other maps, history, revision and allocation data. A Changed result
can leave the project Saved if the full dungeon returns to its saved baseline
and no other project dirtiness remains.

The proof also checks the handoff encoding round trip and seven independent input
witnesses: changed, equal, idle, uninterpreted, out-of-set, disallowed and a
change back to a clean baseline. B3's delivered equal-height command still
has its abstract NoChange result; the disabled U2 widget delivers no command.
The [signed B3 model](../wall-height-160/) is unchanged. Exact copies of the
B3 sources needed for this proof keep their original relative imports.

## Verify the source package or replay the mathematical proof

From the repository root, run the same offline source gate as Verify:

```sh
python3 -IB tools/check-wall-height-ui-u2-sources.py verification/wall-height-ui-u2
```

[PACKET.sha256](PACKET.sha256) freezes the 14 owner-packet members, including
[the literal declaration](wall_height_apply_ui_u2.bend),
[the dependency record](DEPENDENCIES.tsv) and
[the written scope](approved_u2/APPLY-BRIDGE-U2.md).
[PROOF-SOURCES.sha256](PROOF-SOURCES.sha256) separately freezes all 18 local
Bend sources, including the [proof entry](PROOF.bend). The gate compares both
roots, their overlapping source pins and the exact regular-file inventory.
It does not install tools, recheck a proof or run the application.

For an offline mathematical replay, use a scratch copy of this package. Match
the eight Base/verifier SHA-256 entries in the approved dependency record
before running: Bend 2.0.40 front end, Base and BendTT kernel source, and the
Lean 4.34.0 compiler and generated-kernel toolchain. The release provenance
is in [Formal verification](../../docs/FORMAL-VERIFICATION.md#checker-verdict).
With those matching installations, run `bend PROOF.bend --verdict` in the
scratch package. It must exit 0 with `ALL PROOFS CHECK`; the Bend front end
and the Lean-derived BendTT kernel both check the proof. A declaration-only
check or a passing source gate is not a proof verdict.

This proves no native input delivery, Rust correspondence, runtime behavior,
security property, history reachability, or saved-file behavior. The modeled
witnesses are not editor runs. Approval of the input declaration is separate
from signing the resulting proof.
