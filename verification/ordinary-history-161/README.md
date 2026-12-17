# Wall Height and per-map history (#161)

For every independently admitted fresh finite map roster and finite sequence
of known Open and already-bound, current-active Wall Height, Undo and Redo
commands, the tape and two-list models produce the same complete ordered
episode. A missing episode cannot pass. Both observations include the initial
state, typed requests and results, and before/after readback of every map,
including all retained frames and both history flags. The 50-step budget trims
only the oldest past frame on a full branch; it does not independently trim
Redo. Invalid, valid unchanged and exhausted requests remain in the domain and
keep distinct results.

The [archived pre-proof approval inputs](approved/UNSIGNED.sha256) and all
relative imports are unchanged. The [26-file manifest](PROOF-SOURCES.sha256)
also pins the proof-only sources and the named [verdict entry](verdict_entry.bend).
The [review note](../../docs/reviews/I161-ordinary-history-proof.md) records the
independent normal and direct BendTT results and the invalid-proof control. The
original approval covered doing proof work on exact inputs, not signing this
proof or closing [#161](https://github.com/TrainerX493/BDRPG/issues/161).

IDs and displayed revisions are separate fields, but both use the same mint
ordinal in this model. The proof does not cover arbitrary relabeling or
distinguish swaps of numerically equal tokens. Inspect, real editor
authorization, persistence, unrelated authored project state and actual Rust
private-history correspondence are outside the statement. The mathematical
admission predicate for known Open and current-active bound edits is a premise. The real 19-row Rust R2 sample is separate evidence
about public readback, not an observation of this complete model state.

## Source-only check

The default verification suite checks exact inventory and bytes, without Bend
or Lean. Run this check on its own from the repository root:

```sh
python3 -IB tools/check-ordinary-history-161-sources.py verification/ordinary-history-161
```

## Optional kernel replay

Use already installed Bend 2.0.40 and Lean 4.34.0 on Linux. Set `BEND_DIR` and
`LEAN_HOME` to their absolute roots; use the actual Lean installation rather
than an elan shim. From the repository root, verify the
[five tool hashes](approved/TOOLCHAIN.sha256) and replay a disposable copy:

```sh
(
    set -euo pipefail
    package=verification/ordinary-history-161
    pins="$PWD/$package/approved/TOOLCHAIN.sha256"
    python3 -IB tools/check-ordinary-history-161-sources.py "$package"
    (cd "$BEND_DIR"; sed -n 's@  toolchain/bend/@  @p' "$pins" | sha256sum --strict --check -)
    (cd "$LEAN_HOME"; sed -n 's@  toolchain/lean/@  @p' "$pins" | sha256sum --strict --check -)
    scratch=$(mktemp -d)
    trap 'rm -rf -- "$scratch"' EXIT
    cp -R "$package/." "$scratch/"
    python3 -IB tools/check-ordinary-history-161-sources.py "$scratch"
    cd "$scratch"
    PATH="$LEAN_HOME/bin:$PATH" BEND_DIR="$BEND_DIR" BEND_NO_TELEMETRY=1 \
        timeout 150s "$BEND_DIR/bin/bend" verdict_entry.bend --verdict
)
```

A first verdict may compile the pinned BendTT source. Run it separately from
other heavy checks. Require exit 0 and `ALL PROOFS CHECK`; a timeout or
front-end-only check is not a verdict. The exact derivation was checked before
packaging; a replay from this repository layout is a separate check. See the
[checker trust limits](../../docs/FORMAL-VERIFICATION.md#trust).
