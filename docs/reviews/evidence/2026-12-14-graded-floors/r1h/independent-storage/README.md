# R1h · independent Save boundary

Head `93214a759533bf41c9a6a41634b189c5d354b4a8`, tree `94fadb1f4444e45d3e0fad0a976aa14d4ef9d8ac`, compared against `a553bb85db7043ac52cc24bfbee22d78d5fda7a0`. Use a clean disposable checkout of this exact head. Put this folder in `.evidence/storage`. Linux x86-64 as a non-root user on a trusted local filesystem with Unix permissions, hard links, directory locks and atomic no-replace directory moves. Use the pinned Rust toolchain and an offline populated Cargo cache. Run from the root, one job at a time:

```sh
set -euo pipefail
umask 077
(cd .evidence/storage && sha256sum -c SHA256SUMS)
export CARGO_BUILD_JOBS=2 CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0
cap() { systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- "$@"; }
cap bash .evidence/storage/run.sh api > .evidence/current-api.txt
diff -u .evidence/storage/api.txt .evidence/current-api.txt
cap bash .evidence/storage/run.sh stock
cap bash .evidence/storage/run.sh ui
```

- **api:** Standalone Rust caller linked to the local default library artifacts. Nine model instances and ten bindings cover 80 wrong combinations plus separate busy and stale cases. `pairs.txt` enumerates the asserted combinations and matched controls. Check every manifest, directory entries, identity, permissions, mtime and raw bytes, not just the error strings. The positive controls include moving models, deliberate reopen, and more than one destination created by one model. Synthetic v1/v2 inputs are made read-only. The v2 and v3 wire fixtures are written independently of the encoder, with raw opaque metadata and exact IDs. The public preview checks every editable tick and both immediately out-of-bounds ticks. The route check uses the 250 mm half-width of the body and 0.15 m rise per 2 m cell. At the end of the published plane support clips at 0.30 m.
- **Failure cases:** The test binary alone links wrappers for read and fsync. Five simulated EIOs distinguish failed creation, failed replacement and visible but unsynced publication. The late edit at staging sync and the substitution after reading the manifest are real writes to the test's own synthetic fixtures. Neither wrapper instruments an installed app or a stock binary. An actual two-thread race compares the successful writer with the on-disk result, without assuming who wins. Neither this test nor the advisory lock is a compare-and-swap against non-cooperating writers. No physical fault or power-loss claim.
- **stock:** Selected default-feature repository tests; not an independent full-suite or native app run. Timing, ordering, scratch paths and file identities can differ.
- **ui:** A uniquely named scratch package uses the unmodified editor sources with only the test module declaration added and local dependencies pointed at the reviewed checkout. The deterministic workspace, shortcut router and dialogs use synthetic input and temporary fixtures, not a native desktop. Both scales use a logical 1220 × 720 panel harness with a Manual center of (0.5, 0.5), zoom 40. The press is four points inside the target's north edge after a settled draft. The checks compare the clean pending state and the subsequent authored records, including raw saved floor rows and Smooth owners. Enter is not pressed. Split and grouped here refer to press/release, not an inference of native hardware order.

## Review controls and scope

The test-only API caller’s first assertion after Undo assumed the document would become clean. That assumption was false: allocating node 4 retains the high-water mark after Undo, so the prior one floor remains with next node 5 and the document stays dirty (see `docs/UI.md`, undo and ID rules). A first correction joined three statements with redundant semicolons, which the harness build rejected under `-Dwarnings`. Neither failure is a product defect. `earlier.txt` records these attempts with the original source hashes, exact replacement lines and the failed checks. The successful caller checks all three postconditions plus Redo. No reviewed code changed.

The 141 stock passes comprise 61 host tests, 7 editor-model and 73 desktop tests. The extra deterministic adapter test iterates 12 cases. The receipts omit wall times and trailing whitespace. For the adapter, real workspace controls are exercised via a deterministic harness; the fresh session is loaded explicitly from disk, not through a separate native application process. The direct Rust caller covers fresh destination success, whereas the adapter's Save As case verifies refusal at the already occupied copy path. Only normal Save on a marked copy, create-only Save As, and the scoped controls are assessed. No old confirmation flows, other held workflows, optional features, platform port, proof transfer or mutation experiment are included.
