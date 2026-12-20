# #161 · Wall Height and per-map Undo/Redo

**Unsigned pre-proof packet.** This is the proposed statement and
the exact inputs for later proof work. It is not an approval, a proof,
a signature, or a merged change. It does not alter any existing signed
law.

## What the statement says

Start with any finite roster of distinct maps, one known active map,
empty histories, and valid initial dimensions:
`0 < door height < initial wall height ≤ 100000 mm`.

For every finite sequence of known Open commands and typed Wall
Height, Undo, or Redo commands **already bound to the active map**,
the tape implementation and the two-list reference must both produce
complete, exactly equal traces. Two absent traces cannot pass. The
empty sequence still compares the initial state.

Every row compares the request, before state, actual target and
operation used, exact result, and after state. It includes every map,
even inactive ones, with full retained past/current/future frames and
both history flags. Frame ID and displayed revision are stored, read,
and compared separately. This fresh pure model mints them from the
same ordinal. The statement does not prove arbitrary injective
relabeling or distinguish exchanging numerically equal tokens.

- A new valid height keeps at most **50 Undo steps** and replaces only
  that map’s Redo future. The peer map stays intact.
- Undo and Redo restore the same retained frame and revision; they do
  not edit or revalidate it.
- A valid unchanged height, an invalid typed height, and an exhausted
  history all remain in scope. They do not change state and must report
  the right, distinct result. Stored Wall Height must be strictly above
  that map’s door height and at most 100000 mm.

The algorithms differ: one moves an index in a single oldest-first tape
per map; the other moves frames between two lists. Each produces its own
observation. Admission is independent of how either implementation replies.

## What is not being approved

No Inspect, remembered tab context, native ownership or authorization,
retained/delayed requests, persistence, full authored project equality,
machine-counter behavior, or correspondence to private Rust histories.
The richer original Type is unchanged and remains open. The intended
future approval would cover this exact already-bound, current-active
component and its pinned inputs as the basis for a later proof only.

## Exact identity

- Entry: `sources/component_type.bend`, Type
  `OrdinaryNoInspectComponent`.
- Type SHA-256:
  `e96e728e4e80b26936213f6795be184867f0a66b758ed8769e1883db4b9526ee`.
- Reviewed source-closure SHA-256:
  `09ee5a37b851d194fde8fa2ee814bbc307b8927a5d775fe5f2f9e6bc02cf69bc`.

`UNSIGNED.sha256` binds all eight exact source files, this statement,
the evidence note, and `TOOLCHAIN.sha256`. The eight files stay in one
directory so their relative imports work unchanged. `TOOLCHAIN.sha256`
records the release Bend 2.0.40 front end, Base, BendTT source, and Lean
4.34.0 `lean`/`leanc` as relative placement slots. Those installed tools
are pinned, not bundled. See `EVIDENCE.md` for what did and did not run.
