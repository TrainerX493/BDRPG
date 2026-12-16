# R1 replay inputs

The independent reviewer used these two inputs on draft commit `555b4f08702daa04cc64f09493e2ca348c986448`. Keep the pinned Rust toolchain, cached dependencies, offline mode, two Cargo jobs and a separate Linux user scope with a 6 GiB memory limit and no swap. Run one command at a time on disposable synthetic data only.

The code blocks preserve the exact reviewed bytes, including the final blank lines. To extract them without changing the checkout, set `REPLAY` to a new, empty private working directory. From this evidence folder:

```sh
(
: "${REPLAY:?Set REPLAY to an empty private directory}"
test -d "$REPLAY" || exit 1
set -C
sed '1,/^```rust$/d; /^```$/,$d' reviewer117.rs.md > "$REPLAY/reviewer117.rs"
sed '1,/^```python$/d; /^```$/,$d' probes.py.md > "$REPLAY/probes.py"
sha256sum "$REPLAY/reviewer117.rs" "$REPLAY/probes.py"
)
```

Compare the printed hashes with the [diagnostic input](reviewer117.rs.md) and [extended probes](probes.py.md) before use. The first replay prints observations and does **not** assert that the behavior is correct. For the R1 code and the base `b80ad6d1`, append the extracted Rust input only to `desktop/src/workspace/tests/pending.rs` in a disposable source export. Follow the command in its header. Set `R117_RAW_BASE=1` only when compiling the original base. Check the sign of the first entry, invalid input, the first stroke after Tab and disabled adjustments at both UI scales. A clean test exit is not a verdict on those observations.

For the additional checks, run `python3 -IB "$REPLAY/probes.py" "$EMPTY"` from the clean R1 checkout, with `EMPTY` set to another empty private directory outside the checkout. This input is pinned to R1 and is not the test suite for the correction.
