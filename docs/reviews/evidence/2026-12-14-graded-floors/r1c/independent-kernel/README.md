# Independent R1c kernel replay

See [results and commands](results.txt). The probe used a copy of the original R1b source, including its final extra LF. Reconstruct those exact bytes in a fresh detached checkout of `5679293a65d02e9c6f0bb827dcc42a39bdfb783e`. Do not replay in this archive. Set `archive` to the absolute directory containing the [review archive](../../README.md) in a checkout that includes the review record.

```sh
test ! -e .evidence || exit 1
cp -R "$archive/r1c/independent-kernel" .evidence
{ cat "$archive/r1b/kernel/src/main.rs"; printf '\n'; } > .evidence/src/r1b.rs
(cd .evidence && sha256sum -c SHA256SUMS)
```

Run the two release commands from [the receipt](results.txt). The [original manifest](SHA256SUMS) must hash to `a2240baed3322ecd91663d3a7fd80591db133700568a733d131a2c5568b0c3cd`. Exactly one old tangent line labeled `MISMATCH` is expected when Smooth is disabled.

To check the pinned files without a network request, import the evidence history into the disposable clone and extract the two `pr-111` trees at `9cd3ec06b4815c4616c8fa468f91f7f4886279ab` and `7f0ab37d5ad5e443a1184f64739165073f565b09` into separate folders. Give their two `pr-111` directory paths, in that order, to `python3 -IB .evidence/pins.py` from the clone. The script checks every blob against the Git tree, each listed SHA-256 and the 55-sample support calculation.
