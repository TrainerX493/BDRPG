# Plan compilation and heading requests · #55

Evidence at `603521f1f9c540b5f0dce5526318f1bcf8e2c01c` on `0593f076724808cab088e6ff6a3745dd1c423e1f`. [Owner-approved statements](https://github.com/TrainerX493/BDRPG/issues/55#issuecomment-7654407771) and [approval record](https://github.com/TrainerX493/BDRPG/issues/55#issuecomment-7668696491). Each root binds one law, one specification, the shared model, Bend's base, kernel source and executable. [Proof implementation hashes](../../../../verification/connection-proofs.sha256) are separate, not owner signatures.

| Before | After | Negative controls |
|---|---|---|
| Plan law alone: 1 TODO | Bend checks the model against the ordered plan specification for every Plan. The rebuilt kernel checks the same theorem. | Trivial proof and reversed passage endpoints both rejected. |
| Heading law alone: 1 TODO | Both checks pass for every start, signed turn, acceptance limit and exit list. | Trivial proof and incorrect period both rejected. |

[Checker transcript](proofs.log) includes the translated types, complete translation hashes, and counts of definitions with bodies and explicit dependencies. The [formal verification notes](../../../FORMAL-VERIFICATION.md#approved-connection-laws) explain the spec choices and trust boundary. These are statements about the Bend model, **not** proofs of Rust correspondence, evaluator correctness or design intent.

## Reproduce

Use a clean checkout with the locked Rust toolchain and dependencies, workshop prerequisites for `tools/verify.sh`, Python 3, the pinned Bend 2.0.40 tree and a direct Lean 4.34.0 binary on PATH. Keep the Lean toolchain available when HOME changes. Point BEND_HOME at the tree that contains `bin/bend` and `bend2`. The five support files hashed by the runtime replay implement I/O and are not proof inputs. The offline verifier checks source pins without invoking Bend.

```sh
set -eu
p=docs/reviews/evidence/2026-12-13-bend-connections
export BEND_NO_TELEMETRY=1
unset BEND CARGO_TARGET_DIR
tools/verify.sh
python3 -IB "$p/pins.py"
python3 -IBu "$p/replay.py"
cargo test --locked --offline --test connection_cases
cargo run --locked --offline --example bend_connections -- 2
cargo run --locked --offline --example bend_connections -- --generated 10000 60
cargo run --locked --offline --example bend_connections -- --generated 10000 7
python3 -IBu "$p/replay.py" --runtime target/bend-connections
python3 -IBu docs/reviews/evidence/2026-12-11-bend-generated-comparison/controls.py
```

The proof replay starts with a new HOME and no cached checker. It verifies both roots against the six expected files, checks the separate deletion signature, and runs the generated translations directly through the Lean-built kernel. Do not treat the offline hash checks as proof replay.

- [Offline and Rust results](checks.log): verifier phase and suite summaries, connection tests, fixture and generated comparisons. Local checkout paths are replaced by `<checkout>`. Run times are observations.
- [Pin controls](pins.log): 24 individual corruptions rejected, including the two signed manifests. [Prior parity controls](baseline60.log): the expected disagreements and missing-hash errors are deliberate.
- [Ordered comparison and eight mutations](runtime.log): the typed model matched all 20,068 adapter results before Rust's canonical sort. The specifications matched 19,878. The JavaScript evaluator overflowed for **190 invalid starts**, 95 per seed, before the heading specification could reject them. Each reproduced separately; two signed-turn directions were checked at the 48-bit boundary. The model returned invalid. No failing input was dropped or counted as a match. The unbounded natural-number theorem does not establish totality of this evaluator.

## Independent R1 controls

Run after the commands above with the same tools. The temporary directory must be new. Compare each transcript, including exceptions, rather than relying on the process exit status alone.

```sh
set -eu
p=docs/reviews/evidence/2026-12-13-bend-connections
d=$(mktemp -d)
for probe in falsify oracle boundary; do
  python3 -IBu "$p/$probe.py" > "$d/$probe.log"
  cmp "$p/$probe.log" "$d/$probe.log"
done
```

- [Falsification](falsify.log): check the translated dependency graph and deliberately change model logic, specification logic, proof bodies and one translated conclusion. The archived script gives the checker its own temporary HOME rather than relying on the caller to supply an empty one. The original reviewer script’s SHA-256 was `9b7a05f19a030e34983197515c8569813af8589c45ac552e4ea051cbd086f68d`.
- [Independent oracle](oracle.log): compare 20,068 ordered outputs with a separate Python calculation and check 1,910 more cases against both Bend definitions. The extra inputs are not Rust test coverage.
- [Evaluator boundary](boundary.log): for `H edge 1 281474976710655 0 0`, the JavaScript model overflows at [turn addition](../../../../verification/connections.bend#L57), while the specification returns `0 0`. Starting at zero, subtracting one from the turn or negating the turn restores agreement. These turns exceed the [Rust fixture range](../../../../fixtures/connection_cases.rs#L66). The script is unchanged except for a trailing blank line.

All three archived scripts reproduced the reviewer’s transcripts byte-for-byte.
