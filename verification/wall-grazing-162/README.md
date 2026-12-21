# Wall grazing (#162): unsigned candidate

Two closed model cases on a fixed pair of flat cardinal floors. See
[laws/SPEC.md](laws/SPEC.md) for the exact bounds. The candidate lock-input
objects record the reached project definitions and used imports; inventories
of proof sources and replay receipts are separate under [evidence](evidence/).

The entries in `model/` are `w500_actual_closed_trace.bend` and
`w600_actual_closed_halted_trace.bend`. Replay each entry in its own isolated run using the
pinned stock Bend 2.0.41 project toolchain. Use the per-entry source inventories
to build exact input trees without moving modules relative to each other.
From each tree's `model/`, request the normal Bend verdict and separately emit
a book with `bend ENTRY -o BOOK`. Hash and directly check that emitted file
with the matching Lean kernel. This does not identify the CLI's internal book.
The [receipt index](evidence/RECEIPTS.md) records what already ran and what
remains pending. The recorded Bend 2.0.41 controls change only a proof body in
an emitted book; they do not change either source declaration.

Private scoped Git placement passed for both cases. Full PR trial readback
and any law signing remain separate. Ordinary hosted Verify checks source
integrity only. This candidate is unsigned.
It is not a general collision law or a claim about the Rust editor.
