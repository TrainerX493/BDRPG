# Ordinary default elevation neighbors (#162)

This unsigned, bounded regression fixes the current ordinary graph selection
at 70 exact saved elevation ticks (0.70 on the toolbar). It passes the
authored floor/face lists through the existing
[connection model](../connections.bend), including its validity check,
rather than supplying a preselected link. Inputs use saved ticks, not the
historical connection adapter's whole-level input.

The seven checked equalities are in [checks.bend](checks.bend).
The two three-floor chains are literal projections of maps 1 and 3 in
[#288's disposable fixture](../../docs/reviews/evidence/2026-12-22-i126-ordinary-elevation/fixture.json).
They produce exactly the two reciprocal adjacent pairs with their original
IDs and no shortcut. Map 5's direct 100-tick pair is a valid empty graph.
Additional fixed controls exclude a 71-tick pair, exclude an affected pair
when either facing level has a Wall while preserving the unrelated pair,
and preserve explicitly selected lower allowance (10 ticks). A valid
empty graph is not an invalid plan.

[#55's signed plan equivalence](../../docs/FORMAL-VERIFICATION.md#approved-connection-laws)
compares the plan models for arbitrary supplied reach; this package fixes
the current selection and independently lists exact expected results for
these inputs. [The signed ordinary four-way model](../ordinary-four-way-162/README.md)
concerns same-level cells without walls and assumes clear movement. Neither
existing law is amended. [#288's Rust and native evidence](../../docs/reviews/I126-ordinary-elevation-neighbors.md)
is separate empirical evidence for Steps and Ramps, not a correspondence
proof. These checks establish graph selection only, not physical support,
wall generation, clearance, permissions, legacy flights, arbitrary
dimensions, Rust refinement or desktop behavior. #162 stays open.

## Source identity and optional replay

From the repository root, verify the three exact imported project files:

```sh
sha256sum --strict --check verification/ordinary-default-162/PROOF-SOURCES.sha256
```

Use the official locked [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md)
with the archive, executable, adjacent Base, checker source and resulting
checker digests in [REPLAY-RECEIPTS.json](REPLAY-RECEIPTS.json). Stage only
the three listed files under their original relative paths in a disposable,
offline tree. Start fresh HOME/cache/library/temp/output, disable telemetry,
leave BENDTT unset and preserve the project serial 6 GiB/no-swap guard.
With the exact pinned executable and verified absolute output path:

```sh
cd verification/ordinary-default-162
"$BEND" checks.bend --check-only
"$BEND" checks.bend --verdict
"$BEND" checks.bend -o "$OUT/stock.bendtt"
sha256sum "$OUT/stock.bendtt"
LEAN_STACK_SIZE_KB=4194304 "$KERNEL" "$OUT/stock.bendtt"
```

Here KERNEL is the single newly built checker in the isolated HOME,
verified against its pin before direct checking. Require exit zero and
`ALL PROOFS CHECK` from both the verdict and separately emitted-book
checker; frontend success alone is not mathematical validity. The
separately emitted book is not identified with the CLI's internal book.
Check the positive book's definition count and every unique named root
using the recorded hashes (root = UTF-8 Type, LF, trimmed body, LF).

The [recorded author and independent fault controls](REPLAY-RECEIPTS.json) use two fresh,
separate source trees with only `ordinary_default_reach()` changed to
69n or 71n respectively. The unchanged equality expectations must reject
at the recorded roots, not at parsing or setup. Separate copies of the positive emitted book change only one body
(author: `ord__chain07`; independent: `ord__chain03`) to the
accepted-but-incompatible reference `ord__direct10__refused`; verify the
entire selected Type and every other definition remain unchanged before
checking each copy. Require the exact-root inequality rejection
and recorded digests. Never modify the positive book or signed archives.

The author and independent replay emitted identical stock bytes and
accepted all seven exact roots; the reviewer independently constructed
and compared every full root Type. Both policy faults and both distinct
proof-body controls were rejected at the intended roots.

No proof output files are shipped. The source manifest can be checked
locally; ordinary hosted Verify has not been extended to run this package
or replay its proofs.
