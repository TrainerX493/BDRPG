# Ordinary four-way Preview proof (#162)

**Independent Max review: PASS for the exact, scoped pure-model proof.**
This is not review of the repository integration, signing approval or
issue closure.

## Exact statement and sources

The [statement](../../verification/ordinary-four-way-162/statements.bend)
separates independent authored side adjacency from the modeled indexed
compiler and the committed one-step Preview observation. Exact key
buckets rule out omitted, extra or duplicate `Walk` rows and reversed payload
IDs. A permitted step commits the stored destination; a refusal preserves the
occupied current cell. The law requires no error priority for simultaneous
missing-link and wrong-origin faults.

| Checked identity | SHA-256 |
| --- | --- |
| Approved Bend declaration | `1666ea4d8e28b0c8253341c8b23ea209e42c51433035f1f5bc5162ad24ff6eb7` |
| Full proof entry | `e9c913d2b112f67abde9a4e609e4e0fb49a7485f3e214ba908f061e0528feed4` |
| Repository source-only projection (16 unchanged Bend files) | `42c9ee6683bc8d5b7d8c9421d0a68ec144ed0c6e0fd353bfadd94f7cc989838c` |
| Repository package lock | `03203f928b180ca2a63bee8c48df4c054cf941f5a5d9791e335de6c3b1586036` |
| Canonical Bend 2.0.40 / Lean 4.34.0 tool lock | `aa034ccb2345c2827df76fdedddc8281f9aadd34f9635865b64055e37395e576` |
| Base, the only external Bend import | `ff90fb27ed19d5c7a6165170f28ad81562bf345b9a9e6134e5c2e326beff9de4` |

The public projection retains each checked Bend source byte and relative
import. The original review inventory pinned one additional archival note
that was not a source dependency. The tool lock matches the
[earlier coplanar proof lock](../../verification/coplanar-162/TOOLCHAIN.sha256).
It lists 68 pinned Bend distribution files and five pinned Lean binaries,
not the entire Lean installation. No coplanar proof is imported.

## Proof evidence

| Executed check | Result |
| --- | --- |
| Pinned author `full_proof.bend --verdict` | Exit 0, `ALL PROOFS CHECK` |
| Pinned independent `full_proof.bend --verdict` | Exit 0, `ALL PROOFS CHECK` |
| Independent direct BendTT on the untouched emitted proof | Exit 0, `ALL PROOFS CHECK` |
| Same kernel on a separate copy with an invalid `exact_walk_table` body | Exit 1 at that theorem: the replacement reflexivity required an equation, but the declared type is the universally quantified table duty |

The independent reviewer checked all nine exact root signatures. The
invalid proof control changed only one proof body, not the theorem, model
or dependencies. It verifies the checker's expected rejection; it did not
test a modified model or application. No emitted BendTT file or invalid control is
shipped. The source gate checks the exact path inventory and the pinned
source and lock bytes. It requires a regular `README.md` but does not hash
it or rerun these proof checks.

## Separate runtime evidence and limits

[#194](I162-FOUR-WAY-MOVE-COUNTS.md) observed compiled link buckets and
committed Preview steps across 511 nonempty masks and 2,304 starts of a
fixed 3×3 ordinary floor layout. That is bounded Rust evidence, not an
alignment proof between arbitrary Rust maps and the Bend model. It did
not exercise arbitrary full-width IDs, unknown requests or signed-axis
extrema. Signed #55's plan-to-connections law does not establish the
typed commit observation; its historical wire parity is not full-u64
evidence. The #182 pair footprint and straight-route obligations are
different.

The theorem applies only to the current ordinary four-way model. It
does not establish physical standing or clearance, continuous motion,
route search, runtime permissions, persistence or native editor
behavior. Future angled modes are not constrained by it.

### Sparse Rust correspondence at the signed cell limits

Unlike the fixed board, the sparse fixture places an elbow and three
disjoint pairs at both ends of the signed X and Z axes. All nine tile IDs
share their low 32 bits, including the elbow's two possible destinations.
Widened differences between the authored coordinates predict 10 directed
Walks across 81 occupied ordered pairs. The test compares the whole
compiled table (including absent wraparound keys) and then follows each
real link once from its actual origin, checking the exact committed ID.

This checks published Rust keys and payloads; a map lookup shows zero or
one stored row, not duplicate insertions overwritten during compilation.
The fixture executes successful steps only. It does not check Rust
refusals, physical geometry or general refinement of the pure model.

Run the focused test for the committed-step trace:

```sh
cargo test --locked --offline -p bdrpg --test flat_reachability ordinary_four_way_sparse_extrema_match_authored_links_and_preview_steps -- --exact --nocapture
```

## Source-only gate

On isolated copies, the added gate accepted the exact package path
inventory and pinned source and lock bytes. It refused changed
Bend bytes, missing and extra files, a source symlink, changed tool
and package locks, and an unexpected manifest path in a separately
re-anchored control. These are inventory and hash checks, not a proof
rerun or a Rust or editor test.
