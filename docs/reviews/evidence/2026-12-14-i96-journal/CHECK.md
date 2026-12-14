# What the proposed equality would protect

**Pass for an exact decision about the model. Not proved.** It is possible to inspect the right Tile Space and highlight the opposite direction. The proposed property compares the direction, not just the Tile Space. It says nothing about delivery of a desktop action to the correct row. Do not use it to certify a transaction, a build or all of Diagnostics.

## Read the type without its name

```text
for entries: List<&2, M.Entry>
{M.run(entries) == S.exact(entries) : List<&2, M.Observation>}
```

From no published page and no remembered choices, give both definitions **any** finite sequence of catalogues and visible row choices. Demand the same ordered list of statuses and displays, including the map, revision, Inspector target and diagnostic key when present. There is no success premise, length bound, uniqueness assumption, table of answers or supplied "correct" choice. A catalogue is supplied, **not** its filtered lookup, selected row, resolved related target or preferred key. Empty histories are included; so are histories with successful choices, invalid choices and revision changes later reversed.

- [The ledger](identity/identity.bend) filters before indexing, matches both directed endpoints, remembers one explicit choice per map and searches for the first exact, subject or related match, in that order. A map's changed revision or inspection invalidates the old preference. A refused choice preserves the display. Choosing a `Rejected` row is an accepted action but clears that map's preference.
- [The comparison](identity/identity_spec.bend) indexes by counting visible predecessors, drops a prefix for a related choice, and scans past facts rather than consulting the ledger. On a publication it scores visible keys, breaking ties in favour of the earliest. Its typed codes distinguish target namespaces, boundary edge and ID, and both endpoints. It shares the data vocabulary and Base, not the matching, memory or ranking algorithms. Both definitions could still encode the same bad policy.
- **Limits.** Identity is a key, not a duplicate's occurrence. An ordinal still resolves that occurrence's own related list. The outputs do not expose the entire hidden state. Any later observable effect of forgotten state is relevant because longer histories are included. No assumption says every synthetic catalogue occurs in the editor. [Exact interpretation and cost](identity/README.md).

## A difference that disappears before the end

In the [ten-entry control](identity_checks/integrity.py), a choice before publication fails. Publish map 4, revision 2, inspecting Tile 2. A filter hides the first row and leaves **2→3** and **2→4**. Visible choice 1 selects 2→4. An invalid related index must not clear it. Visit another map with the same IDs. On return hide both choices, refuse an unavailable row and restore the original filter. At entry **8**, it must still be **2→4**, not the first row 2→3. Change revision and then restore it: both remaining displays must fall back to 2→3. The final display alone misses the error.

Weaken just destination matching in a copy of the ledger. Entry 8 becomes 2→3 versus 2→4. Drop the destination from the comparison's code instead and the error is reversed. Weaken **both** and the two lists agree, but both give the wrong answer. Each modified input set fails the byte check even though the declaration is identical. The hand expectation disagrees with both wrong lists. Replacing the declaration by reflexivity also fails the byte check, even after regenerating the local hash list. [Recorded output](identity_checks/integrity.txt). These are **input-integrity and finite behavioral controls**, not failed proofs. Neither a syntax error nor an unfinished proof would falsify a proposition.

[Five other controls](identity_checks/variants.txt) include the historical direction pattern: choose 21→22 through a related Tile 22, visit a different map and return. Prioritizing the subject selects 22→21 even though the Inspector still says 22. The [retained #82 projections](history.md) compare the available labels at two scales and a terminal Inspector ID where recorded. They are not fresh native runs or proof of continuous inspection.

## Exact inputs and open boundaries

- [Declaration](identity/identity_law.bend) SHA-256 `c30acc5400327bd9aaa3c52118f519e5d29abe2e85c6665281061408cec9f5a8`. [Eight-entry unsigned manifest](identity/UNSIGNED.sha256) SHA-256 `d310f980e24142da2e935eec9b15026c2883a0c890784c7ea833e29ac59d37ee`. Check **both** against the reviewed decision, not a new manifest generated from files under test.
- The declaration imports the ledger, comparison and Base. The comparison imports the ledger's module and Base; the ledger imports Base. Base imports no further Bend modules. It declares foreign C and JavaScript effects, but neither side of the equality uses them. The separate observation printer uses `IO.write`; the [replay](REPLAY.md) checks `write.js` separately. Whole-file hashes include the constructors, equality, list, option, natural and branch helpers, including the source definitions shared by both sides. The manifest also pins the interpretation, smoke example, executable and BendTT source for identification. This does not establish checker soundness, termination or the executable's provenance. The declaration reports **one TODO**. No proof was attempted.
- No generated table enters the declaration. [Reproduce](REPLAY.md) the observations from typed examples and generated cases, not the transcript. The [Rust boundaries](history.md) identify the source trees, archived comparators and missing traces. Full recomputation can differ from the filter-only shortcut. Generating a correct catalogue, delivering the intended action, acquiring the right map and normalizing time and gestures remain separate obligations.
- [Additive editing](semantics/journal.md) is separate Python research. Matching command and history observations on those prefixes does not transfer to the Bend statement. No approval of an interaction policy, protected law change, runtime equivalence or proof work follows from accepting this report.
