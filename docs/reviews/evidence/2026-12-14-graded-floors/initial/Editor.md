# Editor grade checks

Synthetic projects only. The checked editor commits, in order, are c56a19f, 037d912, 29d19d1, e916847, e84287f and b757cc4. The last of these includes the kernel step faces and the v3 project source checkpoint. The merge onto a553bb85 and the contract documentation left the editor source and test trees unchanged.

- Worker head: b757cc4507790e80a5fc897856a4fd5ca2b9cb8c
- Worker tree: 4db26eda4c558108e776a783ba5b9fec9902f205
- Desktop tree: 5a7eaa7f17d42df2e7ccf6304a4cbccd2d966c92
- Editor model tree: 813be0471eab18d9057b68169f2f5f8200f43340
- Combined digest of the ordered 18 editor files below: 75f3e85fc2a494ea18309aef89e10a9dd8deff7c1695c83b21714bd0fd4ccf6b

Run from a disposable checkout at the worker head with the pinned Rust toolchain, locked and cached dependencies, the ordinary default feature set, two Cargo jobs, and one Cargo command at a time. These runs used an offline Linux scope with 6 GiB and no swap.

    git diff --name-only a553bb85..HEAD -- desktop crates/editor-model | LC_ALL=C sort | xargs sha256sum | sha256sum
    cargo test --locked --offline -p editor-model --test session -- graded_copy fractional_strokes
    cargo test --manifest-path desktop/Cargo.toml --locked --offline -- graded_door graded_copy graded_capture smooth_uphill elevation step_fronts preview::route::tests preview::scene::tests map_picks_walk_the_stack the_inspector_frames
    cargo clippy --locked --offline -p editor-model --all-targets -- -D warnings
    cargo clippy --manifest-path desktop/Cargo.toml --locked --offline --all-targets -- -D warnings

The worker ran these formatted sources before committing. The two Session tests and all 28 focused desktop tests passed; both Clippy checks passed. The integrated verification is recorded separately. These are controls on the ordinary editor code, not substitutes for live desktop evidence.

## Failures detected during implementation

- Before the Smooth profile work, the controls showed a missing checkbox, flat movement and a hole in the rendered surface. The revised Inspector checks exercise both scales. A text-boundary check permits one physical pixel for glyph left bearing; interactive control bounds must fit.
- Before the step faces, a view from the low end of a step showed background through it. The four orientations and views from both sides check the face without closing a deliberate opening or the space below.
- Using the old map encoding for a capture fingerprint failed on a fractional floor. The checks now include changes in the canonical hash and restoration on undo.
- A deliberately rounded upper door reported 1 rather than 0.6. The blocked-route case rejects that loss of precision.
- Inferring the open file format only from current data lost v3 provenance on undo to all-whole data. The Session now tracks the opened source separately.
- Omitting the compatibility warning failed the fresh-copy form check. The form checks at both scales also cover cancellation and a missing parent. The synthetic successful publication checks reopening, retained history and unchanged source bytes.

There was no induced real post-publication sync failure. Pre-existing replacement or recovery behavior is not evidence for the distinct first-copy contract.
