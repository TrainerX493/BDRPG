# New directory projects with exact elevations

Linux, 2026-12-14. The focused checks ran on the edits before the local commits, then the source files were hashed at the committed tree. No editor or live input is involved.

- Base: 07e6a46d9d0c6d56dd527c3b0ef460c3d2566660.
- Storage: 4d2cf87d8cd3a0b11022dcaac93026dbcf80f1c0.
- Combined with kernel 1becc41bf39ecb63d9dcddd1b42c8aaba447f83f at ffe053a3be4c91165a6cbad994ba00af2a865c8a.
- Native codec: 650ae8a92000d06d178da646c169bd256e8380d7; tree 66b72fd83238494944a3cb8a2d13678634a5d5af.

## Replay on disposable data

Use a clean checkout of the codec commit with the repository's pinned Rust toolchain and cached locked dependencies. Use a local Linux filesystem supporting directory fsync and RENAME_NOREPLACE, not a live project. Run one Cargo command at a time. The test fixture is embedded in tests/graded_project.rs as FIXED. fixed-v3.json is the exact 1,047-byte literal, SHA-256 27a2a01eb0c740cf57ee736e97442bb9cd7a38641f7798fde518d506d9798aca. The test creates fresh unique child folders and cleans its own temporary directory.

```sh
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
export RUSTFLAGS="-D warnings"
cargo test --locked --offline -p bdrpg --test graded_project a_fixed_graded_project_keeps_signed_tenths_metadata_and_retired_ids -- --exact
cargo test --locked --offline -p bdrpg --test graded_project --test create_project
cargo clippy --locked --offline -p bdrpg --test graded_project --test create_project -- -D warnings
cargo test --locked --offline -p bdrpg --test graded_project --test create_project --release
```

The exact filter is a replay shortcut. Both full focused profiles ran with 11/11 passing (five publication, six format checks), and the focused Clippy run passed. The compiler and tests ran under a 6 GiB scope with swap disabled. CHECKS.txt keeps named results and the observed red controls. SHA256SUMS covers the files here. SOURCE-SHA256SUMS covers the six implementation and test files relative to the repository root.

## Manual round trip

1. Open only the embedded synthetic manifest in a new private temporary folder via Project::open. Its map ID is 7, its floor ID 8 has -6 tenths and Smooth enabled, and custom surface ID 3 has +15 tenths. The elevation increment is 251 mm.
2. Call Project::create_new on a distinct absent sibling name. Reopen the new project. Compare every authored record, including the ID high-water marks, and the exact opaque metadata numbers. The fixed input is deliberately not pretty-printed; its whitespace need not match the newly written format.
3. Call Project::create_new a second time on another distinct absent sibling. The first and second newly encoded project.json files matched byte for byte. Adding a new map to the reopened in-memory document returned ID 31, not 8. No replacement operation is part of this recipe.
4. The mixed-map check confirms that ordinary maps retain cardinal v2 bytes for their capture records. A map that needs fractional heights or even a dormant Smooth override uses cardinal v3 under project_version 1. Smooth survives extrema, undo, redo and reopen. A custom surface alone can require v3.

## Negative controls and limits

The checks refused occupied empty folders, a regular file and a dangling link before encoding; a late empty directory and a winning concurrent publication remained intact. The latter was interleaved deterministically inside the first encoder. A failed encoder left the disposable parent empty. Positional cell, custom surface and spatial records, mixed or repeated height keys, non-integer or out-of-range heights, missing Smooth IDs, duplicate IDs and non-live owners were rejected.

Three storage and four codec mutations produced their named failures and were removed before final verification: unexpected output byte, omitted abort cleanup, false collision success, shifted floor, shifted custom surface, disregarded Smooth-only grades and discarded project metadata. Additional test-first failures exposed premature encoding at an occupied path, positional heights and an unnamed Smooth list.

The parent is trusted and stable. Unsupported platforms do not fall back to replacement. A failed parent sync after publication is distinguished from failure before creation. A real post-publication sync fault, unsupported filesystems, non-Linux execution, power loss and hostile parent mutation were not exercised. No claim about other save operations, the full workspace suite, formal proofs or GUI behavior.
