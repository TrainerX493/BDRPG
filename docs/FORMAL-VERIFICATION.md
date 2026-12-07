# Formal verification and Rust/Bend feasibility

Status on 2026-12-06: Bend 2 and its proven kernel accept all five deletion laws in [PROOF.bend](../verification/PROOF.bend). The laws describe a standalone reference model. On 54 shared deletion cases, Rust's erase commands and that model give the same answers ([Rust/Bend parity](#rustbend-parity)). That agreement is test evidence about those cases, not a proof about the Rust kernel.

## Checker verdict

The tool is the dependently typed Bend 2 from [bendlang/bend](https://github.com/bendlang/bend), release 2.0.40, tag `v2.0.40` at commit `624dd9f4607cd29b0871a9b96d413bfb11e92f52`. The original parallel Bend is a different toolchain. The installed kernel source `bend2/bendtt.lean` and library `bend2/base.bend` match that commit byte for byte. [Language and verifier guide](https://github.com/bendlang/bend/blob/main/guide/GUIDE.md)

`bend` checks a file with its own checker, then `--verdict` translates it to BendTT and rechecks it with a small kernel whose consistency proof is written in Lean. The first `--verdict` compiles that kernel with Lean 4.34.0 (`lean -c`, then `leanc`) and caches it at `~/.bend/bendtt/a3833940d171cdc9/bendtt`. The run used an x86_64 Intel i7-1185G7 host with Omarchy Linux 7.3.6 and glibc 2.44. That host ran upstream `install.sh` with `BEND_HOME=~/.cache/bdrpg/bend-home`; the manual install below is equivalent and was rerun in review. Everything is installed for the user only:

```sh
cd ~/.cache/bdrpg
curl -fsSLO https://github.com/bendlang/bend/releases/download/v2.0.40/bend-2.0.40-linux-x64.tar.gz
echo "c9ff8d67bd903fb6ad9a26b43d8a62c01021de82a44d55ce4a3dcd4732113d6b  bend-2.0.40-linux-x64.tar.gz" | sha256sum -c
tar -xzf bend-2.0.40-linux-x64.tar.gz      # bend/bin/bend beside bend/bend2 and bend/guide
curl -fsSL https://raw.githubusercontent.com/leanprover/elan/v4.5.0/elan-init.sh -o elan-init.sh
echo "a620ff1641616222c8d37c54845492004bb84d6877cdbc944dd65c1aa685bf53  elan-init.sh" | sha256sum -c
ELAN_HOME=~/.cache/bdrpg/elan sh elan-init.sh -y --no-modify-path --default-toolchain leanprover/lean4:v4.34.0

export BEND_NO_TELEMETRY=1 ELAN_HOME=~/.cache/bdrpg/elan
export PATH="$ELAN_HOME/bin:$HOME/.cache/bdrpg/bend/bin:$PATH"
bend verification/PROOF.bend --verdict     # ALL PROOFS CHECK, exit 0
```

Of the elan downloads, only the installer script is pinned; it fetches the latest elan release, while the Lean toolchain the verdict depends on is pinned to v4.34.0. The first verdict took 26 s, almost all of it building the kernel. `BEND_NO_TELEMETRY=1` stops the daily version check against bend-lang.com.

| Law | Statement | Verdict |
|---|---|---|
| `deleted_node_absent` | For every `present`, `node_after(Deleted{}, present) == False{}` | Checked |
| `unrelated_node_preserved` | For every `id` and `present`, `node_after(Kept{id}, present) == present` | Checked |
| `outgoing_absent` | For every `dst: Key` and `present`, `link_after(Deleted{}, dst, present) == False{}` | Checked |
| `incoming_absent` | For every `src: Key` and `present`, `link_after(src, Deleted{}, present) == False{}` | Checked |
| `unrelated_link_preserved` | For every `src`, `dst` and `present`, `link_after(Kept{src}, Kept{dst}, present) == present` | Checked |

Each law holds by computation on a two-case abstraction of IDs: every proof is `{==}` after at most one case split, so the verdict confirms that the model's case table says what the laws say. Its real content is the `Deleted`/`Kept` partition; [ID mapping](#id-mapping) argues how concrete IDs map onto it.

Negative controls show each verdict depends on the model for the stated law; the law text itself is protected only by review, since a weakened statement still checks. Five model mutations each falsify one law, and the verdict fails at that law. A `?TODO` proof and a law without a proof both fail. The kernel alone rejects a translation whose `node_after` keeps the deleted node. Base already declares a `Focus` constructor, so the owner chose new names for the model's constructors: `Focus` became `Deleted` and `Other` became `Kept`. No law changed otherwise. [Verdict log](reviews/evidence/2026-12-06-bend2-verdict/verdict.log) · [controls](reviews/evidence/2026-12-06-bend2-verdict/controls.log) · [before the rename](reviews/evidence/2026-12-06-bend2-verdict/before-rename.log) · [kernel translation](reviews/evidence/2026-12-06-bend2-verdict/PROOF.bendtt)

### Trust

Bend has no separate trust report. `--verdict` prints ALL PROOFS CHECK only when both checkers accept every definition outside Base and none relies on `@unsafe` or foreign code.

- The source imports only Base and has no `@unsafe` definition, foreign effect or `?` placeholder. Bend has no axiom or postulate form. A law without a proof counts as an open TODO and fails.
- The kernel translation holds 13 definitions: the model, the five laws, and Base's `Bool` and `Nat`. Each has a body. Its law types match the statements above.
- The verdict trusts the front end's translation, which has no proof, the kernel source (including its `.bendtt` parser, whose `partial def`s no Lean theorem covers), Lean 4.34.0 and the C compiler behind `leanc`. The `bend` front end is the published release binary, checked only by its asset digest, not rebuilt from the commit. The kernel source contains no `sorry`, `axiom` or `admit`, and Lean accepted every proof in it while building. This verdict does not audit what the kernel's theorems state.

[PROOF.bend](../verification/PROOF.bend) models membership of a node or directed link after deleting a distinguished ID. `Deleted` denotes equality with the selected ID. `Kept{n}` retains the identity of another node.

The Rust test `deletion_matches_membership_model_for_three_ids_and_both_link_states` checks 54 input combinations, including self-links and absent links, using real erase commands. This is bounded test evidence. The [portable passage cases](../verification/passage-cases.json) independently exercise the Rust/Wasm ABI on ordinary, stepped, blocked, malformed and ambiguous input.

| Integration alternative | Next experiment | Current evidence |
|---|---|---|
| Reference model and differential tests | Gate step 2's fixture for heading steps, elevation matching and directed connections, if the owner accepts the [recommendation](#gate-step-5-recommendation) | All 216 deletion queries agree. |
| Bend subprocess | The same harness design for the next fixture | Repeatable, failures observable, about a quarter second per run. |
| Native compiled integration | Compile the same pure model, inspect its supported calling convention, then call and compare the fixture through Rust | `bend -o` emits C, JavaScript or a native binary. None built or called from Rust yet. |

Next, the owner decides Gate step 5.

## Rust/Bend parity

On 2026-12-06 (#3) the Rust kernel and the Bend model agreed on all 54 deletion cases, 216 membership queries in all, in 20 runs with byte-identical output. [Parity log](reviews/evidence/2026-12-06-bend-parity/parity.log) · [controls](reviews/evidence/2026-12-06-bend-parity/controls.log) · [timing](reviews/evidence/2026-12-06-bend-parity/timing.log) · [queries](reviews/evidence/2026-12-06-bend-parity/queries.txt) · [answers](reviews/evidence/2026-12-06-bend-parity/answers.txt)

With `bend` 2.0.40 on `PATH` (installed as above; Lean is not needed):

```sh
cargo run --locked --offline --example bend_parity -- 5     # 5 Bend runs; BEND=<path> picks another executable
bash docs/reviews/evidence/2026-12-06-bend-parity/controls.sh <scratch dir>
```

[deletion-cases.txt](../verification/deletion-cases.txt) holds the cases. Each map paints nodes 7, 11 and 42, holds Portal transition 17 from FROM to TO when LINKED is 1, and erases ERASE. The harness, [bend_parity.rs](../examples/bend_parity.rs), refuses the file unless it lists every combination exactly once. The Rust test above enumerates the same combinations in code. For each case the harness applies real `Paint`, `AddTransition` and `Erase` commands, compiles the map before and after erasing, and writes one query for each node and one for the transition. It then runs `bend verification/deletion_parity.bend <queries>` as a subprocess and compares the answers by label.

The harness is an example rather than a test. Every Clippy run compiles it, but it runs only on request, so `tools/verify.sh` passes on a machine without Bend. An ignored test or an environment switch would make the suite's result depend on the machine.

### Encoding

The queries are ASCII lines, `LABEL node KEY BIT` or `LABEL link SRC DST BIT`. A key is `D` for `Deleted{}` or `K<n>` for `Kept{n}`, and the bit is membership before erasing. Bend prints `LABEL BIT` for each query, with membership after erasing. A label is the case key plus `/node<id>` or `/link`. Rust reads the before bits from its compiled map and refuses a case whose map doesn't match it: every node present, and the transition present exactly when LINKED is 1.

[deletion_parity.bend](../verification/deletion_parity.bend) imports PROOF.bend unchanged and calls its `node_after` and `link_after`; it only parses and prints. It reads at most 1 MiB. `bend <file> <args>` checks the file and its imports with Bend's own checker, then runs `main` on the JavaScript lane. The kernel is not involved.

### Failure behavior

Every failure below exits non-zero and names its cause. The [controls](reviews/evidence/2026-12-06-bend-parity/controls.sh) produce each one and fail unless the harness reports it.

| Failure | Observed |
|---|---|
| No Bend executable | `could not start`, exit 1 |
| Bend exits non-zero | The harness prints the status, stdout and stderr, exit 1 |
| Malformed query | Bend prints `malformed query: <line>` to stderr and exits 2 |
| A model change breaks a law | Bend's checker refuses to run, prints SOME PROOFS FAIL with the law, exits 1 |
| Malformed, missing, duplicate or extra answers | Each is named, exit 1 |
| Output differs between runs | Stops at the first differing run, exit 1 |
| Disagreement | One `DISAGREE` line per query, exit 1 |

The laws fix every row of the model and Bend checks them before every run, so a model that answers differently runs only if a law is removed too. The `model_disagrees` control does both and the harness reports 6 disagreements: the transitions into the erased node. The `mapping_keeps_erased` control maps the erased ID to `Kept` and reports 69.

### Repeatability and cost

Three invocations ran Bend 20 times and every run returned the same answers (SHA-256 `11a885f3…`). One Bend run took 233–346 ms, median 264 ms, on the host above while other work kept its load average between 3 and 6 on 8 threads. Checking alone takes about 0.18 s and an empty input about 0.22 s, so evaluating the 216 queries adds roughly 20 ms. Setup needs only the pinned `bend` binary.

### ID mapping

The harness maps a node ID to `Deleted{}` when it is the erased ID and to `Kept{id}` otherwise, using the ID's own integer.

The model's key stands for an ID's relation to the erased one. Rust identifies nodes by `NodeId` equality, and `Erase` names exactly one. The mapping sends exactly the erased ID to `Deleted`. It gives every other ID a `Kept` key carrying its own value, so distinct IDs keep distinct keys, as PROOF.bend's comment requires. A transition is queried by its endpoints, each mapped the same way, so a self-link becomes `D D` or `K<n> K<n>`.

Limits:

- The model's answers depend only on `Deleted` versus `Kept`, never on `n`. The run therefore cannot catch a wrong or colliding `n`; injectivity rests on the argument above. A wrong `Deleted`/`Kept` split is caught, as `mapping_keeps_erased` shows.
- `Kept{n}` is a unary `Nat`, and the runner's `Nat.read` refuses IDs above 2^48 − 1. Large IDs would need a rank mapping, which the model accepts equally.
- The cases cover three IDs, one Portal transition and one erase on a fresh map. They do not cover neighbor or door links, other transition kinds, absent nodes, erasing a missing ID, edit histories or larger maps.

### Gate step 4 statement

- **Formal proof.** The five laws hold for the model for every key, ID and bit. They say nothing about Rust.
- **Evaluated cases.** On the 54 cases, Rust's erase and the model agree on all 216 queries. That is empirical evidence about those inputs. Bend's answers come from its JavaScript runtime evaluating the model, a path the kernel verdict does not cover; the front end, that runtime and the harness's parser and comparison are trusted.
- **Bounded checking.** Within this shape the cases contain every equality pattern among the erased, source and target IDs, with the transition present and absent. That exercises every row of `link_after` and the present-node rows of `node_after`. The absent-node rows are not exercised. Nothing is checked exhaustively beyond this shape.
- **Not established.** That the Rust kernel satisfies the laws for other maps, links or histories. This run adds no evidence for any other law.

### Gate step 5 recommendation

This is a recommendation for the owner. Nothing here adopts it.

**Recommendation:** keep Bend as an opt-in subprocess oracle and file Gate step 2's fixture as the follow-up. Keep native compiled integration deferred, and keep Bend out of `tools/verify.sh` and CI until the owner decides.

- Step 5's first three conditions hold for this run: the toolchain is pinned and repeatable, inputs and failures are observable, and parity holds on every agreed case. Whether cost and maintenance are acceptable is the owner's call; a run costs about a quarter second.
- The current model is a two-case table the Rust test already restates inline, so this run mainly proves the harness. A model with its own logic, such as heading steps or elevation matching, is where an independent oracle could catch a Rust bug.
- A subprocess is fast enough. Native integration would add clang to the build and depend on runtime internals that Bend's effects guide says carry no ABI promise.
- Costs: Bend 2 is young (2.0.x) and its front end is a trusted release binary. Its affine types and lack of `if` made even a line parser take several rounds, and each new fixture shape needs runner code.

If the owner declines, Bend stays deferred, this run stands as the T10 feasibility result, and Rust tests continue alone.

## Gate

1. Record Rust, Bend and backend versions and the host used. Confirm repeatable builds and execution on the development machine.
2. Define a tiny shared fixture for heading steps, elevation matching and directed connections. Include ordinary, blocked, malformed and ambiguous cases. Implement an independent Rust reference validator.
3. Run the same fixture through Bend using a small explicit data exchange, initially a file or subprocess experiment. Record encoding, failure behavior, determinism and setup effort. Measure representative runtime and record the size of the fixture and any limits.
4. Establish what the chosen tooling can actually justify. Separate evaluated cases and bounded exhaustive checking from a formal proof. Define the representation, trusted tooling and any assumptions before making stronger claims.
5. Record the result in [design decisions](DESIGN-DECISIONS.md). Proceed with integration only if the toolchain is repeatable, inputs and failures are observable, parity holds for the agreed cases, and cost and maintenance are acceptable. Otherwise continue with Rust validation and tests and leave Bend deferred.

## Candidate properties

- Logical headings stay in range. Opposite applied twice is identity. A full cycle wraps to its starting heading. The legacy workshop brush stays within its selected four-direction set. Native candidate laws cover integer lattice membership, permitted displacement multiples, reversal, reflection, cardinal rotation and exact residual offsets for loop closure. All of these native lattice laws await proof. See the full [law catalog](MASTER-DEVELOPMENT-DIRECTIVE.md#14-formal-verification).
- Every graph edge references existing anchors and compatible surfaces. An ordinary move across a solid wall or between unconnected elevations has no legal edge.
- Ordinary open boundaries yield reciprocal edges where expected. One-way special connections never imply a reverse edge.
- Compilation is deterministic for equivalent authored data and stable references. A bounded traversal query terminates and finds the expected routes on fixtures.
- When stateful links are added, evaluate reachability under explicit state assumptions. Finite fixture reachability alone does not establish global solvability or exclude softlocks.

Geometry tolerance, arbitrary runtime state and camera interpolation require separate evidence. Track each result with the statement, assumptions, method, artifacts and scope.
