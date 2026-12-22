# OR-RC1: ordinary reciprocal crossing, fixed cardinal two-floor shape

**Unsigned candidate.** For every natural number `extra` and authored
boundary choice `choice`, the following exact declaration is proposed as
a bounded Law 2 graph component, not a spatial or production theorem:

```bend
law reciprocal_classification:
  for extra: Nat
  for choice: MarkCase
  CrossingDuty(extra, choice, expected(extra, choice))
```

The declaration and its exact meaning-bearing definitions are in the
unchanged [statements](../statements.bend), [connection model](../../connections.bend)
and [default-policy wrapper](../../ordinary-default-162/policy.bend). The
[lock](OR-RC1.lock.tsv) pins the exact source declaration, each reached
project definition/type block and its resolved project reference edges,
plus the Base file and its upstream commit. The exact checked emitted
Type is preserved in [OR-RC1.root-type.bendtt.txt](OR-RC1.root-type.bendtt.txt).
These are literal source bytes, not a natural-language replacement for
the proposition. The proof and replay receipts are separately pinned
evidence, not additional meaning-bearing definitions.

- The two authored floors are IDs 1 and 2, at columns (x=0,z=1)
  and (x=0,z=0), respectively; floor 1 has level zero,
  floor 2 has level `1+extra` exact saved elevation ticks.
  One tick is 0.01 toolbar Elevation in this projection.
  The rise is positive and unbounded in the mathematical Nat domain,
  not restricted to a fixed finite enumeration of rises. There are no
  other floors, jumps, Doors or Opening records.
- `MarkCase` has exactly five alternatives: no authored wall, a single
  wall on floor 1's North or floor 2's South facing side, or a single
  wall on floor 1's South or floor 2's North far side. The actual model
  constructs that Plan with the current default reach. The independent
  expected result uses the literal 70, not the current policy function.
- `CrossingDuty` is a conjunction, not an implication that assumes
  admission: for every one of these constructed Plans, actual
  `C.valid` is True, and the actual backward and forward
  `C.crossing` results equal exactly the independently expected
  constructor. The common result is Some OnFoot iff the positive rise
  is at most 70 ticks (0.70 Elevation inclusive) and neither facing
  side has an authored Wall. Otherwise it is None, never a door or
  portal result. A wall on the far side does not create a facing blocker.
  A 70-tick pair with clear faces is a positive reachable case;
  71 ticks or either facing wall is a refusal; the unrelated wall
  cases must still admit at 70.
- This is admission of the two queried directed ordinary links in the
  graph model. It does not assert complete graph enumeration, standing,
  support, swept body clearance, slope contact, real actor moves,
  stored history, arbitrary IDs/coordinates/other input shapes,
  Rust or editor correspondence, or legacy flight retirement.

Lock only `reciprocal_classification`. The exact
`facing_marks` and `boundary_witnesses` roots in the same checked
package are supporting evidence, not separately proposed locks.
The claim is useful beyond the prior compiler equivalence, the R3
same-level/no-wall movement component and #297's seven fixed examples:
it fixes the actual inclusive default bound and reciprocal result over
every positive Nat rise in its explicitly restricted authored shape.

## Lock encoding

This proposed lock uses repository-root-relative paths, tab-separated
LF lines, SHA-256 over UTF-8 declaration/definition blocks including
their final LF but excluding trailing blank lines and following
top-level comments, as in prior project semantic inventories. The
`root` row pins the complete law declaration (there is no proof body
in the declaration file), `def` rows are the transitively reached
definitions and datatype blocks in its meaning (no proof helpers),
`import` rows are the referenced project alias resolutions, and
`use` rows resolve each distinct reached project inter-definition
reference to its declaration owner; self-recursion is covered by the
owning block hash. Constructors identify their datatype owner;
datatype field labels are not references to same-named functions.
Base is pinned whole-file as external semantic dependency. Reached
branches of definition blocks remain pinned even when this restricted
input never selects them. The emitted Type file is a verbatim copy of
the Type bytes followed by a single LF: the raw Type digest excludes
that LF. This inventory is a proposal requiring independent closure
readback, not a new checker or an already established lock.
