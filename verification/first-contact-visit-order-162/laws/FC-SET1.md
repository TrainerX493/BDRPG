# FC-SET1: exact abstract selection under equal admitted hit sets

**Unsigned proposed component.** Exact declaration:

    law same_hits_same_selection:
      for a: List<&2, S.Observation>
      for b: List<&2, S.Observation>
      for same: SameHits(a, b)
      {S.select(a) == S.select(b) : S.Observation}

For every pair of finite modeled visit lists, the premise supplies
an actual membership implication for each complete Hit(entry, slot)
key from the first list to the second and from the second to the first.
Miss records are not part of the admitted hit set. The premise is not
equal visit counts, order, length, or a known winning key.

Under mutual membership, actual selectors return the same full
observation: either Miss or exact entry distance and original stable slot.
Arbitrary ordering, duplicate visits and inserted/removed Miss records
preserve the result when admitted hit sets agree. The separate omission
literal has different admitted sets and illustrates why the premise
matters; it is not a counterexample. Minimum and ordering lemmas are
proof evidence rather than definitions of this proposition.

The [statement and definitions](../statements.bend), [subject](../subject.bend),
[lock](FC-SET1.lock.tsv), and [verbatim Type](FC-SET1.root-type.bendtt.txt)
identify this component only. Equal admitted sets are assumed, not proved
for an actual index; this does not establish per-slot coherence, actual
geometric hits, floating-point equality, Rust/editor correspondence,
stable source mapping, or multiple-leg order. FC-MIN1 is not included
in this lock. Four literal obligations are supporting evidence only.
