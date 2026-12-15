# R1f initial inspection: pairing a marked copy with its document

Base `a553bb85db7043ac52cc24bfbee22d78d5fda7a0`. Preliminary commit `868401fe66aa1dd36eb02c039448ac53f95ab6cd`, tree `1f07cedb8bb23f3eafed0b5c8b5f247806b251e1`. Linux, default features, locked offline library and synthetic fixtures only. Not a full candidate or a desktop test.

Place this receipt at `.evidence/identity-early` in a disposable checkout. From its repository root, use the pinned Rust toolchain on PATH, a prepared Cargo cache, Python 3 and GNU coreutils:

```sh
set -euo pipefail
D=.evidence/identity-early
(cd "$D" && sha256sum -c SHA256SUMS)
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- bash "$D/run.sh" | tee .evidence/actual-pairing.txt
diff -u "$D/results.txt" .evidence/actual-pairing.txt
```

Every run creates a fresh scratch directory. The runner prints its path only on stderr. Compare stdout to the receipt only at the original pin. This is an observation harness: exit zero means the API result, actual byte change and reopened name agreed, not that all pairings were valid.

A and B start with the same map ID and node ID, but distinct names and coordinates. A saves with its own binding without changing B. The first foreign save then makes B byte-identical to A. A second foreign save uses B's reopened binding. A stale binding correctly fails after A advances. Supplying an independently reopened binding to that same stale model replaces A's newer revision. All three mismatches print `accepted=true changed=true`. After correction, require false for both fields on all three, with B still Beta, A still Alpha-2, and the two ordinary controls unchanged.

The raw completed failure observation is `results.txt`, SHA-256 `04df20505b83c61720aed11443538156761195e0356c56395bada56d0ca6c66d`. An earlier harness setup stopped before fixture creation: rustc E0463, could not find the crate for bdrpg. The first script considered only rlib directories. The runner now also considers shared libraries for dependency lookup and still selects only the bdrpg rlib. The probe source did not change. The original launch script and its two-line stdout are in `setup/`; no stderr file was captured. Original Cargo artifact listing SHA-256: `917f2fec897c58da5ae077fe07d21808c25f1485ed9ab9840e871b41f8bbf923`. That machine-specific listing is not part of this receipt.
