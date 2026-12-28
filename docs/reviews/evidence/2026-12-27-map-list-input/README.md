# Map List input · #224

The independent reviewer built clean head `de5c86231fedb033251866e54d044e9cae31992b` on master `ac21817a9626af386c89b5689928490305d32ce3`. GitHub trial `64df2001088ff74c778c6bbceaa1db4ec583f64a` shared tree `00d9c7753be5e8e5c8ebc77b5e1342114fbf3cd9`. The editor embeds the author SHA.

## Reproduce

Use the reviewed checkout, pinned Rust 1.100.1 and the offline cache. Run each build or check separately under `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --` with `CARGO_BUILD_JOBS=4` and `CARGO_NET_OFFLINE=true`. Set `E` to this evidence directory and `R` to a new disposable directory outside the checkout. From the repository root, run these commands in order.

```sh
cargo run --locked --offline --example walk -- create "$R/fixture"
tools/build-desktop.sh
tools/verify-desktop.sh
for run in actions history batch; do
  tools/native-check.py desktop/target/release/bdrpg-editor "$R/fixture" "$R/$run" --steps "$E/$run.py" || break
done
tools/native-check.py desktop/target/release/bdrpg-editor "$R/fixture" "$R/standard"
```

The synthetic [fixture](fixture/project.json) uses Cardinal and Archive without a random seed. Each run starts with a fresh copy on private headless Sway at 1280×720, scale 1, dark theme. The traces record the input sequence, captures and saved map counts. The scripts assert project equality at the indicated saves. The rapid Compare trace establishes order only. The reviewer ran the default paint, pan and zoom check last. The exploratory layout run used `native.py`. The `cross` and `delete` scripts failed their final Undo checks before the reviewer accounted for the retained allocation in `history.py`.

For the controls, copy `prepare.py` and `probe.rs` into a separate empty scratch directory and run that copy of `prepare.py` from the repository root. It extracts five fresh copies and generates the four control diffs and initial probe. For the passing probe, append `probe3.rs` to a fresh copy of the original `desktop/src/workspace/tests/guards.rs` with a blank line between them. The two exploratory versions are `probe.rs` and `probe2.rs`.

From each copy's `desktop/`, set `case` to the directory name and `filter` to the failing test named in its log or `review_224_` for the probe. Use a fresh target per specimen.

```sh
cargo test --locked --offline --config profile.test.debug=0 --config profile.test.incremental=false \
  --target-dir "$R/$case/target" "workspace::tests::guards::$filter" -- --nocapture
```

The [desktop results](desktop.log) include all nine guard tests, the 543-test release total, 12 input cases and portal controls. The four deliberate failures appear in [cancel](cancel.log), [owner](owner.log), [availability](availability.log) and [widget](widget.log). The [final probe](probe.log) passed both tests.

## Publication

Run `sha256sum -c verification.sha256` here to check the published files. The integration lead checked all 65 original verification entries and all 106 original PNG hashes against their traces. The 44 published PNGs mask the status bar from pixel (335, 698) to the bottom right to hide save paths. Trace hashes identify the originals. The public manifest covers the masked copies. Original hashes remain local.

The log excerpts omit build chatter, unrelated test names, the exploratory UI tree, unit identifiers and process IDs. Paths use `$SRC`, `$R` and `[scratch]`. The reviewer recorded [binary hashes](binaries.sha256) before removing build outputs. Those paths are relative to the checkout or scratch directory. The native results agree on the editor hash. The binary bytes were unavailable for a second hash check.

The public copies remove trailing blank lines from two logs and the Delete and history scripts. The native results hold the original script hashes. The two control diffs for cancellation and ownership omit spaces on empty context lines. The ownership diff also drops the last empty context line.
