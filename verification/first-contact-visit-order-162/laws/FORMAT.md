# Proposed meaning lock encoding

These separate unsigned locks follow OR-RC1 (#301): repository-root-relative
LF/TSV rows with SHA-256 over exact UTF-8 declaration/definition blocks
including final LF, excluding trailing blank lines and following comments.
Each theorem separately inventories its root, reached project definitions,
datatype owners, resolved alias import and distinct project reference edges.
Self-recursion is covered by its owning block hash; constructor references
resolve to their datatype, while field labels are not references.
Base alone is external, pinned by upstream commit and exact file SHA.
No unrelated project or framework module is included. The verbatim
raw emitted Type digest excludes the single final LF; file digest includes
it. Proof source, toolchain and replay receipts are distinct evidence pins.
Unsigned proposal, not a signature or already established lock.
