# Whole-ticket reinspection at 92b0098

Verify the files with `sha256sum -c SHA256SUMS`. Use the disposable copy and `kit` from [the parent replay](../). After the three previous additions, append `whole49-r1c.rs` to the workspace module and rerun the combined suite:

```sh
cat "$kit/r1c/whole49-r1c.rs" >> desktop/src/workspace.rs
cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- whole49 --test-threads=1 --nocapture
```

To compare the extra click after naming, use **fresh** disposable copies of `730abe1`, `6555baa` and `92b0098`, one at a time, without the previous additions:

```sh
cat "$kit/r1c/whole49-naming.rs" >> desktop/src/workspace.rs
cargo test --manifest-path desktop/Cargo.toml --release --locked --offline -- whole49_naming --test-threads=1 --nocapture
```

Read [the observations](whole49-r1c-results.txt). The comparison asserts the Enter path. Without Enter the change is visible in the printed active and inspected IDs, not as a failed assertion. With a name field still active on `92b0098`, the first click commits the name. The second inspects the row and the third opens it. Finishing with Enter before double-clicking keeps the two-click path.
