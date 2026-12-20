# Coplanar footprint and route proofs (#162)

The [proof evidence](../../docs/reviews/I162-coplanar-proof.md) records the exact roots independently checked in BendTT. The preserved [R7 review](REVIEW.md) approved their statements for proof work. A checker verdict is not a signature, a merge decision, or evidence about the editor. Any signature and integration decision are recorded separately.

| Exact proof root | What it proves in the model |
| --- | --- |
| [`exact_support162s()`](proof_support_exact_s.bend) | For the admitted pair of ordinary full coplanar tiles, the finite interval check agrees with the independent full-footprint condition at every rational point of every offered leg. |
| [`canonical_162c()`](proof_canonical_162c.bend) | The canonical check is equivalent to an ordered straight route between the authored tile centres, and acceptance implies finite interval support. A supported detour or backtrack does not count as canonical. |

The roots include administrative rejection, exact arithmetic, and named witness obligations as stated in the original [support](statements/coplanar_support_law.bend) and [canonical](statements/coplanar_canonical_law.bend) types. They do not prove Rust refinement, a real-number continuum bridge, wire/number encoding, arbitrary geometry or collision clearance, doors, movement permissions, or editor behavior. This is one piece of [#162](https://github.com/TrainerX493/BDRPG/issues/162), not closure of that issue.

## Frozen inputs and static check

[`APPROVAL-MANIFEST.sha256`](APPROVAL-MANIFEST.sha256) pins the 11 original Bend sources and the original review and toolchain lock. The two `canonical_*_proof.bend` files in `statements/` are proof-only additions, not part of the R7 approval. The [support closure](SUPPORT-162S-CANDIDATE.sha256) has 71 Bend sources and the [canonical closure](PROOF-CLOSURE.sha256) has 74; their [union](PROOF-UNION.sha256) contains 98 unique sources with 47 shared paths. Each root uses its original relative imports. Only [the package manifest](PACKAGE.sha256) is anchored by the source gate in `tools/verify.sh`; it in turn pins both closures, their union, the approved input manifest and the generator pins. That check reads bytes and verifies inventory; it does **not** run Bend or Lean, generate proof code, or verify a proposition.

To check the sources alone from the repository root (no Rust or Bend installation required):

```sh
python3 -IB tools/check-coplanar-162-sources.py verification/coplanar-162 \
    193022da9d2e81b94a885fc915f159bccffd32f24fc2a2540fb80e3a8fb82fdf
```

## Optional kernel replay

Use a disposable, byte-verified copy of this directory and the installed Linux toolchain pinned by [`TOOLCHAIN.sha256`](TOOLCHAIN.sha256): Bend 2.0.40 and Lean 4.34.0, including the pinned `Base` and BendTT sources. Check the tool file hashes from a directory with the `bend-2.0.40/` and `lean-4.34.0/` layouts recorded in that file. Use the actual pinned Lean `bin/` on `PATH`. From the disposable package root, with `BEND_DIR` pointing to the pinned Bend directory, run the roots serially:

```sh
export BEND_DIR BEND_NO_TELEMETRY=1
"$BEND_DIR/bin/bend" proof_support_exact_s.bend --verdict &&
    "$BEND_DIR/bin/bend" proof_canonical_162c.bend --verdict
```

Each must exit zero and print `ALL PROOFS CHECK`. The first run on a machine may compile the Lean kernel. The canonical check is the larger of the two; a timeout is not a verdict. Keep the toolchain/checker trust and execution settings ordinary as described in [Formal verification](../../docs/FORMAL-VERIFICATION.md#checker-verdict).

The [two generators and four outputs](GENERATORS.sha256) implement explicit natural-number arithmetic proof terms. The generators are not in the checker trust chain; the kernel checks their emitted proof sources. To check byte-for-byte repeatability, copy just `generate_affine_nat.py`, `generate_inverse_nat.py` and `GENERATORS.sha256` into a separate empty directory, run the [pinned Python](PYTHON-REGEN-PIN.txt) with `-B generate_inverse_nat.py` there (it also emits the affine pair), then run `sha256sum --strict --check GENERATORS.sha256`. Do not regenerate in the frozen or reviewed checkout.
