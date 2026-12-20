# PW1: Ordinary Portal-to-Walk and absent Portal (#162)

This package is a pure Bend model for one directed Portal, followed by one
ordinary cardinal Walk on the **same** authored snapshot. The Walk consumes
the state the Portal actually returned. A separate request for an absent
full-width Transition ID returns MissingLink and retains the starting tile.
See the exact [readable specification](laws/SPEC.md) for admission,
six physical/play givens, outcomes and exclusions.

## The two prospective locks

| Stable ID | Declaration in [fast_statements.bend](model/fast_statements.bend) | Project definitions reached, excluding the law declaration |
| --- | --- | ---: |
| [PW1-H](laws/PW1-H.lock.tsv) | ordinary_portal_walk_handoff | 74 |
| [PW1-M](laws/PW1-M.lock.tsv) | absent_full_width_portal | 69 |

Their union is 78 project definitions across eight source modules (including
the module with both law declarations). The identically named roots in
[statements.bend](model/statements.bend) are original D3 symbolic proof
supports, not the prospective locks. Proof bodies, literal witnesses,
toolchain, proof-result files, replay and the complete syntactic import
graph are independently reviewed evidence, not additional owner-locked
objects. No previously signed R3 source is changed.

Each ASCII/LF v2 lock starts with its format and ID and pins the readable
spec and literal statement. Its ordered tab-separated rows are:

- `root` and `def`: repository-relative module, source declaration name,
  SHA-256 of its exact UTF-8/LF block. The block starts at the top-level
  declaration and ends at its last nonblank line, with one original terminal
  LF. Interior annotations and comments are included; trailing top-level
  comments are not. Source-line numbers and unrelated declarations are not
  members of the lock.
- `import`: importing repository-relative module, actual local alias,
  canonical repository-relative target module. Only aliases used by a
  reached declaration are listed. Relative import resolution starts at the
  importing file's directory.
- `use`: importing module, reached source declaration, exact qualified
  spelling, canonical target module, target symbol, and owning target source
  declaration. For a constructor, its containing type declaration is the
  owner. Uses are unique per importing declaration and qualified symbol.
  Every owning target is itself pinned in that law's `def` rows.

Review these edges against the actual source directives, member uses and
target definitions, not just the aliases printed in the manifest. A used
alias retargeting is a law-lock change even if the source definition
excerpts have not changed. `Base` and the old independent Nat reference
remain pinned by the separate proof evidence; the latter's `A` alias in
`model/reference.bend` is **not** used by a project definition reached by
either fast root. Its real import and all proof sources are kept unchanged.
[Lock hashes](laws/LOCKS.sha256) identify the two objects, not an owner
signature or an approval to change their meanings.

## Proof source and replay boundary

[PROOF-SOURCES.sha256](PROOF-SOURCES.sha256) binds the 39 unchanged
Bend files; [IMPORT-GRAPH.tsv](IMPORT-GRAPH.tsv) binds their physical
imports including `Base`. [ROOTS.tsv](ROOTS.tsv) separates the five
focus and six support roots; [EMITTED-ROOTS.tsv](EMITTED-ROOTS.tsv) records
their checked lowered definitions. Each per-root SHA-256 hashes the exact
emitted type, one LF, the emitted body with surrounding whitespace
removed, and one LF, encoded as UTF-8. This is distinct from the SHA-256
of the whole raw emitted book. See the
[proof and control evidence](../../docs/reviews/I162-PW1-PROOF.md)
and the repository's [checker trust limits](../../docs/FORMAL-VERIFICATION.md#trust).

Normal [Verify](../../tools/verify.sh) runs the
[source-only gate](../../tools/check-portal-walk-162-sources.py) with its
exact `PACKAGE.sha256` pin. To check just this package, use that same
Python invocation and pin. It checks the complete regular-file inventory
and exact packaged bytes, not the installed toolchain or proof verdict.
It does not run Bend, Rust or the editor.

A future exact replay uses the existing pinned Bend 2.0.40 / Lean 4.34.0
[toolchain inventory](TOOLCHAIN.sha256) and the unchanged entry
[model/fast_positive_proof.bend](model/fast_positive_proof.bend).
Preserve the `model/` entry directory, relative imports and namespace
layout. Only a new exact emitted-book readback and pinned BendTT verdict
can qualify a replay from this repository placement; if emission differs,
review the actual name/type/body change rather than assuming it transfers.
No verifier binary, emitted book or mutant is shipped here. The new
source-only Verify step changes no hosted workflow or editor dependency.
