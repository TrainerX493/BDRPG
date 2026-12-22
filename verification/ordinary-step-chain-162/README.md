# Unsigned ordinary graph step composition (#162)

These four fixed regression declarations and proof bodies fill the narrow gap
between the existing exact #297 graph equalities and the existing R3
typed step consumer. They cover only the two original three-floor
fixtures, 0→0.3→1.0 and 0→0.7→1.0, in both directions.

- Each positive trace requests one real neighboring edge, then one
  more, with the actual first committed intermediate TileId becoming
  the actual second starting state.
- Each refusal trace requests a nonexistent end-to-end edge on the same
  valid three-floor graph. The complete model refusal must preserve the
  requested key and original actor state (R3's entire actor state is
  the current TileId). A subsequent real neighbor request consumes that
  retained state and lands at the intermediate ID.

No successful selection is a premise. The subject receives the actual
`G.ordinary_default` result, which checks `C.valid` and computes
`C.connections` from the original authored lists in #297. It does not
supply a list from the expected outputs or compile a flattened R3 graph.
The adapter preserves order, multiplicity and both stored directional
IDs of every actual OnFoot row as a typed Walk row; any unsupported
travel kind or invalid graph fails as None (distinct from a valid
empty table, Some Nil). The small Nat IDs in these six literal floors
fit in the unchanged R3 exact 64-bit TileId encoding; no general
unbounded Nat-to-word conversion or Rust-ID correspondence is claimed.

The subject then uses unchanged R3 `W.twice`, which calls `S.follow` on
the actual table twice and passes `P.current_after(first)` as the actual
second current state. This uses the real existing logical step consumer;
it does not change or expand the signed same-level R3 theorem. The
expected ordered traces in `statements.bend` are independently listed
exact constructor/ID values, not observations copied from the subject.

Non-duplication: R3's signed one-step and elbow theorem concerns a
same-level/no-wall authored site projection and stipulated clear
movement, not these elevated compiler outputs. PW1's signed two-step
handoff consumes a Portal followed by a same-level R3 Walk under
stipulated physical facts, not the ordinary elevated graph. #297
already establishes both actual ordered graphs; its roots do not feed
these actual rows to the typed state consumer. The reciprocal
arbitrary-rise crossing classification is another input-shape property;
it has no state threading. Nothing here extends any locked statement,
or claims physical standing, continuous collision/clearance, ramps
versus steps, editor/Preview behavior, arbitrary paths, full geometry,
production correspondence, or retirement of legacy flights.

Proof implementation: the
byte-identical declarations now have bodies in `proof.bend`. The proof
transports the unchanged #297 `ord_chain03` and `ord_chain07` complete
graph equalities through `S.run_compiled`, using `Equal.cong` and
`Equal.trans`. The exact checked graph is the middle term, not an
assumption about the actual subject. Each literal readback is a separate
reflexivity obligation for the strict lift and unchanged typed consumer
on that middle graph. No regression assumes either a successful selection
or an already selected link.

## Exact fixed traces

The fixtures represent saved elevations 0, 30, 100 and 0, 70, 100
ticks (0.0, 0.3, 1.0 and 0.0, 0.7, 1.0 on the toolbar). Each row
below represents two requested movements and the complete ordered
pair of typed outcomes.

| Fixture | First type of request | Forward result | Reverse result |
| --- | --- | --- | --- |
| 0.3 | Two neighboring links | Landed 37, Landed 92 (start 11) | Landed 37, Landed 11 (start 92) |
| 0.7 | Two neighboring links | Landed 237, Landed 292 (start 211) | Landed 237, Landed 211 (start 292) |
| 0.3 | Missing end-to-end link, then neighbor | MissingLink 11→92, retained 11; Landed 37 | MissingLink 92→11, retained 92; Landed 37 |
| 0.7 | Missing end-to-end link, then neighbor | MissingLink 211→292, retained 211; Landed 237 | MissingLink 292→211, retained 292; Landed 237 |

The model actor is only its current typed TileId. The refusal includes
the complete requested Neighbor key and retained current, not merely a
failure Boolean. The second request consumes the actual first result
through `P.current_after`, not an assumed intermediate. The subjects
compare complete Maybe results, preserving failure of the graph or lift
as distinct from a valid empty graph.

## Author and independent replay evidence

The [replay receipts](REPLAY-RECEIPTS.json) identifies the exact
tested source tree, both source manifests, original #297 and R3 imported
files, the official Bend 2.0.41 archive and Base, Lean 4.34.0, the
resulting checker hash and all four exact emitted root Type/body hashes.
The separate frontend, verdict, stock emission, inventory and direct
BendTT checks exited zero with empty stderr. The stock book contained
254 unique definitions (four exact named roots), 569,285 bytes,
SHA-256 `67205aa9b9893f422e7af2e9d816f71fcf4de4680643f2625118169fc287ed8f`.
Both actual mathematical checks printed `ALL PROOFS CHECK` in
each replay. Independent stock bytes, all four emitted full Types and
bodies match the author stock byte-for-byte. The source tree pin
identifies the tested package before this documentation-only receipt
update. This validates the four fixed roots only.

All three intended failure controls were independently exercised in
disposable copies, leaving the stock inputs and book unchanged:

- **Stale origin:** using the original current instead of the first
  landed intermediate rejects the `chain03_progress` equality. The
  faulty result is Landed 37, WrongOrigin 11, rather than Landed 37,
  Landed 92.
- **Wrong retained current:** reusing original current after refusal
  would be observationally identical to the correct subject, so it is
  not a useful fault. Instead, the wrong-current control preserves the
  first MissingLink (Neighbor 11→92, current 11) but uses skipped end 92
  for the second lookup. The `chain03_skip_then_step` equality rejects
  the resulting WrongOrigin 92 instead of Landed 37.
- **Direct invalid proof:** a separately emitted-book copy replaces the
  .3 progress root body with the existing accepted but incompatible .7
  progress root body. Its complete Type and the other 253 definition
  blocks remain byte-identical. Pinned direct BendTT rejects the
  intended .3 root.

The two source controls rejected the intended trace equalities at
frontend type checking, not at parsing, setup or resource limits.
The third was a direct mathematical checker rejection. All three
actual checks exited 1; the outer guarded scripts verified the intended
rejections and exited zero, with no OOM. The receipt records exact
changed-subject, delta, book, diagnostic and unchanged-Type hashes.
No modified model, raw book or execution paths are shipped.

See the [independent review summary](../../docs/reviews/I162-ORDINARY-STEP-CHAIN.md).

## Source identity and optional replay

From the repository root:

```sh
sha256sum --strict --check verification/ordinary-step-chain-162/DECLARATION-SOURCES.sha256
sha256sum --strict --check verification/ordinary-step-chain-162/PROOF-SOURCES.sha256
```

Use only the pinned [Bend 2.0.41 / Lean 4.34.0 toolchain](../toolchains/bend-2.0.41/README.md).
Verify the archive, executable, adjacent Base and checker source against
the official manifest. Stage the nine exact listed project files under
their original relative paths in fresh disposable offline scratch. Use
fresh HOME, library, cache, temporary and output directories, disable
telemetry, leave BENDTT unset and preserve the exclusive guarded
6 GiB/no-swap scope. With the exact verified absolute executable and
an absolute disposable output directory, run each command separately
and stop at any failure:

```sh
cd verification/ordinary-step-chain-162
timeout 300s "$BEND" proof.bend --check-only
timeout 300s "$BEND" proof.bend --verdict
timeout 300s "$BEND" proof.bend -o "$OUT/stock.bendtt"
sha256sum "$OUT/stock.bendtt"
LEAN_STACK_SIZE_KB=4194304 timeout 300s "$KERNEL" "$OUT/stock.bendtt"
```

Select KERNEL as the single newly built checker in the isolated HOME,
verify its exact compiled hash before direct use, and compare the emitted
book size, digest, definition count and unique roots against the receipt
(the root digest is SHA-256 of UTF-8 Type, LF, trimmed body, LF).
Frontend syntax/type success alone is not mathematical validity; the
CLI verdict and the direct separately emitted book must each report
success. No raw proof book or private execution path is shipped.
No new CI config, automatic Bend replay or signing is proposed. This
package is fixed checked model evidence only; #162 remains open.
