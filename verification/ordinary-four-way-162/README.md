# Ordinary four-way links and Preview steps (#162)

This is a pure Bend proof about a nonempty finite layout of ordinary
same-level floor cells with distinct IDs and coordinates. IDs are exact
unsigned 64-bit words; each coordinate represents a signed 32-bit cell
axis. The model assumes standing, clear movement and unconditional
permission in this setting; it does not establish those assumptions.

The reference uses exact authored coordinate differences. For every typed
`Neighbor(from, to)` key, the modeled coordinate-index compiler produces
exactly one `Walk` row with the ordered IDs when the pair shares a side, and
no row otherwise. The comparison includes the whole bucket and its
multiplicity. In modeled Preview, with an occupied current cell, success
commits the stored destination and refusal leaves current unchanged. A
missing link and a wrong origin have distinct single-fault results; if
both apply, either refusal is allowed.

The [nine declarations](statements.bend) include exact identity, a
successful elbow and return, a refused corner shortcut, a real
wrong-origin refusal, large-ID controls and signed-axis bounds. Agreement
on finite logical walks follows from one-step agreement, not from a
separately proved search algorithm. Neither continuous motion nor
other modes, including angled modes, are in scope.

## Source identity and evidence

The [public source-only projection](BEND-SOURCES.sha256) lists all 16
unchanged reachable Bend modules: five approved statement and model
files and eleven proof files. [The proof entry](full_proof.bend) keeps
its exact relative imports. The original frozen review inventory also
pinned an archival note that no proof imports. That note is not part of
this package, and this projection is not a new statement approval.

The [proof evidence](../../docs/reviews/I162-ordinary-four-way-proof.md)
records the exact author and independent verdicts, the direct checked
emission and the intended rejection of an invalid theorem body.
[#194's fixed-board Rust evidence](../../docs/reviews/I162-FOUR-WAY-MOVE-COUNTS.md)
is separate. It does not prove Rust refinement, full-width ID or wire
correspondence, signed-extreme movement, physical support or clearance,
walls, graded surfaces, permissions, persistence or real editor behavior.
This package does not close #162.

## Source gate and optional replay

For this package, normal Verify checks the exact package path inventory
and the pinned source and lock bytes, without Bend or Lean. It requires a
regular `README.md` but does not hash it. From the repository root:

```sh
python3 -IB tools/check-ordinary-four-way-162-sources.py \
    verification/ordinary-four-way-162 03203f928b180ca2a63bee8c48df4c054cf941f5a5d9791e335de6c3b1586036
```

An optional proof replay uses an unchanged disposable package copy and
pinned Linux Bend 2.0.40 / Lean 4.34.0. Verify the files listed in the [tool lock](TOOLCHAIN.sha256)
in the installed `bend-2.0.40/` and `lean-4.34.0/` trees. Put the actual
pinned Lean `bin/` on `PATH`, set `BEND_DIR` to the pinned Bend root and
set `BEND_NO_TELEMETRY=1`. From the disposable package root, run the proof
separately from other heavy checks with a resource and time bound:

```sh
"$BEND_DIR/bin/bend" full_proof.bend --verdict
```

Require exit zero and `ALL PROOFS CHECK`; a timeout or a declaration-only
check is not a verdict. There is no application execution in this replay.
See the [checker trust limits](../../docs/FORMAL-VERIFICATION.md#trust).
