# Wall Height Apply confirmation model (#160)

The B3 Bend proof covers every episode of one ordinary Wall Height confirmation in the pure model. At the supplied logical settlement, a live, permitted confirmation changes a different height exactly once on its bound map and then reports the change. At an equal height it reports a distinct no-change result without editing. A genuine refusal reports not applied without editing. A non-current or unconfirmed request has no edit, destination use or success. The comparison covers ordered effects, not just final heights. Two independently eligible examples establish the unequal and equal input cases.

The [B3 approval manifest](approved/dependency-manifest.txt) and its relative imports are unchanged. [PROOF-SOURCES.sha256](PROOF-SOURCES.sha256) pins all eight local Bend sources, including the [proof entry](PROOF.bend). The [review record](../../docs/reviews/I160-wall-height-apply-proof.md) records the pinned Bend and direct BendTT verdicts and the invalid-proof control. Statement approval permitted proof work; it was not a proof signature.

## Verification

The ordinary verification suite checks inventory and bytes, without Bend or Lean. From the repository root:

```sh
python3 -IB tools/check-wall-height-160-sources.py verification/wall-height-160
```

An optional mathematical replay is separate: verify the eight toolchain and Base digests in the approved manifest, copy the exact package to isolated scratch, and use the pinned Bend 2.0.40 and Lean 4.34.0 installations to run `bend PROOF.bend --verdict`. Require exit 0 and `ALL PROOFS CHECK`; the declaration-only receipt is not a theorem verdict.

The model assumes a supplied authoritative snapshot, complete issued ledger and fair logical settlement. It does not prove actual history reachability, native input delivery, Rust correspondence, or persistence. Alternate runtime behavior has not been established. #160 remains open.
