# #96 · Which diagnostic stays selected?

**Unsigned, open declaration.** For every finite list of `Entry`, compare the complete ordered lists of `Observation` returned by `M.run` and `S.exact`. Both start without a display or remembered choices. An empty list produces no observations. There is no premise about length, unique keys, valid selections, increasing revisions or reachable catalogues. This compares two proposed read-only Bend definitions, not the editor and not any signed root.

## Reading the declaration

- `Publish{Page{owner,revision,inspected,rows,filter}}` supplies a complete ordered catalogue for one open map. The inspector is present. An absent inspected target means the map itself, not an absent display. A missing filter means all rows; otherwise keep exactly the specified kind, retaining order and every occurrence.
- `Choose{row,related}` supplies a zero-based **visible** ordinal, not a link or catalogue index. No related ordinal means inspect the subject, including the map when the subject is absent. Otherwise inspect the zero-based element of that row's related list. No previous publication, a missing visible row or a missing related element yields `NoPage`, `NoRow` or `NoRelated`, in that order. A refusal changes nothing. An accepted choice displays that row and replaces that map's preference. An accepted `Rejected` diagnostic clears the preference: its immediate selection is real but not durable.
- On a publication invalidate that map's preference if its revision or inspected target differs, even if the old value returns later. Other maps do not invalidate it. Select the first visible exact preference. If unavailable, try the first visible row with the inspected object as subject, then the first mentioning it as related. Neither fallback applies to map inspection. Otherwise select nothing. A fallback or temporarily absent key does not replace the preference.
- Emit one status (`Published`, `Accepted` or a refusal) and the resulting display per entry. A present display records map, revision, inspected object or map, and optional selected identity. Identity comprises kind, optional subject and link. Neighbours retain both endpoints in order; a transition retains its ID, not inferred endpoints. A boundary target includes both an opaque edge code and an ID. Equal keys are indistinguishable in this output; the ordinal still selects a specific occurrence's related list.

`identity.bend` keeps a forward ledger with at most one explicit choice per map. It filters the catalogue, indexes the resulting list and searches in priority order. `identity_spec.bend` counts visible predecessors in the original list and indexes related targets by dropping a prefix. It searches a newest-first history of publications, successful choices and refusals, not a cache of displayed answers. Each publication scores rows (exact 3, subject 2, related 1, ineligible 0), taking the earliest positive maximum. It compares typed, self-delimiting natural sequences, not the ledger's predicates. Only data definitions and Base primitives are shared. The smoke example is outside the declaration's imports.

## Boundary and cost

Static context: BDRPG `400dd14aefc26abdc707f44778e20cb4c9bc05b9`, `desktop/src/workspace/diagnostics.rs:18–25,64–153`, `workspace/tabs.rs:25–90`, `diagnoses.rs:12–54,185–203` and `inspect.rs:5–11` under `desktop/src/`. Publication means full follow-inspector recomputation, not every refresh. In particular, Rust's filter-only path can retain a still-visible selection when there is no explicit preference. The model does not cover that shortcut, an absent inspector, closing or deleting tabs, the origin or correctness of a publication, ordinal acquisition, or labels and layout. Refusal statuses totalize the abstract operations; they are not Rust return values. A correspondence would need faithful map, revision, edge and target encodings and the correct ordered catalogues. No such correspondence was tested.

With N entries, D maps and at most C records per catalogue counting related targets, the ledger takes O(N(1+D+C)) structural work. Prefix search can take O(N(1+N+C)) and retains historical catalogues. These bounds exclude natural arithmetic and evaluator overhead. Natural numbers in the declaration do not imply an unbounded runtime: compiled literals, JavaScript immediates, stack and memory are limited. No timeout or evaluator error counts as agreement.

## Reproduce the small check

Bend 2.0.40 on Omarchy, 2026-12-14 UTC. From this folder, one command at a time:

```sh
home="$HOME/.cache/bdrpg/bend-home"
(sha256sum identity_law.bend identity_spec.bend identity.bend README.md smoke.bend
 cd "$home" && sha256sum bend2/base.bend bend2/bendtt.lean bin/bend) | cmp - UNSIGNED.sha256
run() {
  systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
    env BEND_HOME="$home" BEND_NO_TELEMETRY=1 timeout -k 1s 12s "$home/bin/bend" "$1"
}
run identity_law.bend
run smoke.bend
```

The ordinary front end exited 1 with `Error: 1 TODO found.` on the deliberately open declaration. That diagnostic does not establish the equality. The independent smoke entry point exited 0. Both printed observation lists matched this hand-read sequence. F means blocked 21→22 with subject Tile 21, B blocked 22→21 with subject Tile 22. Both leave Tile 22 inspected. S means Start with no subject or link.

| Step | Status | Map:revision | Inspection | Selected |
|---|---|---|---|---|
| 1 | Published | 1:0 | Tile 22 | B |
| 2 | Accepted | 1:0 | Tile 22 | F |
| 3 | Published | 2:4 | map | none |
| 4 | Accepted | 2:4 | map | S |
| 5 | Published | 1:0 | Tile 22 | none |
| 6 | NoRow | 1:0 | Tile 22 | none |
| 7 | Published | 1:0 | Tile 22 | F |
| 8 | Published | 1:1 | Tile 22 | B |
| 9 | Published | 1:0 | Tile 22 | B |

This is one bounded example, not exhaustive checking or proof. It trusts the source interpretation, pinned front end, Base, evaluator and printed output. The BendTT source is pinned only for identification and was not run.
