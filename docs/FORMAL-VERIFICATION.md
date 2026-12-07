# Formal verification and Rust/Bend feasibility

Status on 2026-12-07: Bend 2 and its proven kernel accept two deletion laws, reference integrity and exact effect, for every graph of the reference model in [LAWS.bend](../verification/LAWS.bend). On 10,000 seeded random graphs, the Rust kernel's `Erase` and the model's `erase` leave the same nodes and links ([Rust/Bend parity](#rustbend-parity)). That agreement is test evidence about those graphs, not a proof about the Rust kernel.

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

### Laws

[LAWS.bend](../verification/LAWS.bend) holds the model and the owner-approved laws from #26; [PROOF.bend](../verification/PROOF.bend) imports it and proves them. The owner signed off on LAWS.bend on 2026-12-07 at SHA-256 `0335bad3bd4214e47c5c71e210803d9e26569926deb9af8a3dedd89c0cdfadba`, the file the verdict below checked. Changing a law, or a definition a law mentions, needs the owner's sign-off again; review compares the file's hash with this one.

A graph is a list of `Nat` node IDs and a list of directed links `Link{src, dst}`. `same` is ID equality, `node_of` and `link_of` are membership, and `wellformed` holds when every link's `src` and `dst` are nodes. `erase(g, x)` keeps the nodes other than `x` and the links with neither end at `x`. Equality and membership return `Bool`, so "exactly when" is an equation between `Bool`s.

| Law | Statement | Verdict |
|---|---|---|
| A · `reference_integrity` | For every `g` and `x`: if `wellformed(g) == True`, then `wellformed(erase(g, x)) == True` | Checked |
| B · `node_effect` | For every `g`, `x` and `y`: `node_of(erase(g, x), y) == and(not(same(y, x)), node_of(g, y))` | Checked |
| B · `link_effect` | For every `g`, `x`, `a` and `b`: `link_of(erase(g, x), a, b) == and(not(same(a, x)), and(not(same(b, x)), link_of(g, a, b)))` | Checked |

Each law follows by induction on the graph's node or link list; no proof evaluates cases of the laws.

- **B on nodes.** `nodes` inducts on the node list. At each node `h`, `put_node` splits erase's keep-or-drop, and `swap` shows that when `h` is `y`, testing `h` against `x` is testing `y`.
- **B on links.** `links` does the same over links, with `link_swap` applying `swap` to both ends.
- **A.** `within` inducts on the links and applies `nodes` to each kept link's ends. A kept link has neither end at `x`, so both ends survive erasure.
- **Steps.** `dist`, `shuffle`, `within_step` and the other `Bool` lemmas are identities over at most six `Bool`s, proven by case split; none mentions a graph. `put_link` and `put_within` unfold one step of `put`.

`same_refl` and `same_eq` prove that `same(a, b)` is `True` exactly when `a` and `b` are equal `Nat`s, so `not(same(y, x))` in B means `y ≠ x`. `node_seen`, `link_seen` and `dangling_link` show that membership finds what a graph holds and that a link to a missing node is ill formed, so neither helper is constant. These sanity lemmas live in PROOF.bend, outside the locked file.

[Verdict log](reviews/evidence/2026-12-07-deep-deletion-laws/verdict.log) · [kernel translation](reviews/evidence/2026-12-07-deep-deletion-laws/PROOF.bendtt) · [controls](reviews/evidence/2026-12-07-deep-deletion-laws/controls.log)

### Negative controls

[controls.sh](reviews/evidence/2026-12-07-deep-deletion-laws/controls.sh) runs each control with `--verdict` and fails unless it fails as stated.

| Mutation | Result |
|---|---|
| `erase` keeps links into `x`, keeps links out of `x`, drops self-links that avoid `x`, or keeps node `x` | The verdict fails in `links` or `nodes`. A [refutation](reviews/evidence/2026-12-07-deep-deletion-laws/refute/) derives `Empty` from the targeted law's statement on a graph of one or two nodes. It checks against the mutant and fails against the real model. The first two also refute A. |
| A `?TODO` proof, or a law's proof deleted | `1 TODO found` |
| An `@unsafe` proof | `defs that depend on @unsafe: LAWS.node_effect` |
| `wellformed` always `True`, with A's proof replaced by `{==}` | A becomes vacuous and checks; `dangling_link` fails |
| The same with `dangling_link` deleted | ALL PROOFS CHECK, so only review catches it |

A failed proof alone does not show which law a mutant breaks, because the proofs restate erase's keep test and any rewrite of it breaks them. The refutations show the law itself is false.

### Trust

Bend has no separate trust report. `--verdict` prints ALL PROOFS CHECK only when both checkers accept every definition outside Base and none relies on `@unsafe` or foreign code.

- PROOF.bend imports only Base and LAWS.bend. Neither has an `@unsafe` definition, foreign effect or `?` placeholder. Bend has no axiom or postulate form. A law without a proof counts as an open TODO and fails.
- The kernel translation holds 56 definitions: LAWS.bend's model and three laws, PROOF.bend's 21 lemmas and helpers, and the Base definitions they use. Each has a body. Its law types match the statements above.
- The verdict trusts the front end's translation, which has no proof, the kernel source (including its `.bendtt` parser, whose `partial def`s no Lean theorem covers), Lean 4.34.0 and the C compiler behind `leanc`. The `bend` front end is the published release binary, checked only by its asset digest, not rebuilt from the commit. The kernel source contains no `sorry`, `axiom` or `admit`, and Lean accepted every proof in it while building. This verdict does not audit what the kernel's theorems state.
- The verdict cannot tell whether a helper means what its name says. A constant `wellformed` makes A vacuous and still checks. Review therefore compares LAWS.bend's hash with the approved text and reads every helper a law unfolds to. The sanity lemmas catch a constant helper only while they stay in PROOF.bend.

The Rust test `erase_removes_exactly_the_node_and_its_links_on_random_graphs` checks the first 1,000 [shared random graphs](#rustbend-parity) against B restated in Rust, using real erase commands, and requires the set to include absent IDs, self-links and repeated links. This is test evidence. The [portable passage cases](../verification/passage-cases.json) independently exercise the Rust/Wasm ABI on ordinary, stepped, blocked, malformed and ambiguous input.

| Integration alternative | Next experiment | Current evidence |
|---|---|---|
| Reference model and differential tests | Gate step 2's fixture | 10,000 random graphs agree on deletion. |
| Bend subprocess | The same harness design for the next fixture | Repeatable, failures observable, 0.25–0.6 s per run. Inputs above about 30 KB overflow the JavaScript lane's stack, so the harness sends batches. |
| Native compiled integration | Compile the same pure model, inspect its supported calling convention, then call and compare the fixture through Rust | `bend -o` emits C, JavaScript or a native binary. None built or called from Rust yet. |

Next: Gate step 2's fixture, per the owner's [Gate step 5 decision](#gate-step-5-decision).

## Rust/Bend parity

On 2026-12-07 (#26) the Rust kernel and the Bend model left the same graph on all 5,000 random graphs from seed 26, in 3 runs with byte-identical output, and on all 5,000 from seed 7. [Parity log](reviews/evidence/2026-12-07-deep-deletion-laws/parity.log) · [controls](reviews/evidence/2026-12-07-deep-deletion-laws/controls.log)

With `bend` 2.0.40 on `PATH` (installed as above; the controls also need Lean):

```sh
cargo run --locked --offline --example bend_parity -- 5000 3     # COUNT RUNS [SEED]; BEND=<path> picks another executable
bash docs/reviews/evidence/2026-12-07-deep-deletion-laws/controls.sh <scratch dir>
```

[deletion_graphs.rs](../fixtures/deletion_graphs.rs) generates the cases from a seed with SplitMix64. The kernel test and the harness both call it, so they share one case source. Each graph has up to 6 distinct node IDs below 4, 64 or 5,000, and up to 8 links among them. One link in six is drawn as a self-link and one in six as a repeat of an earlier link. Three cases in four erase a node of the graph; the rest erase any ID in range, which may be absent. Seed 26's 5,000 graphs include 1,508 that erase an absent ID, 3,268 with a self-link and 2,696 with a repeated link, and erasing removes 8,353 links in all.

For each case the harness, [bend_parity.rs](../examples/bend_parity.rs), paints the nodes three cells apart and adds one Portal transition per link, using real `Paint` and `AddTransition` commands. It checks that the map holds the generated graph, applies a real `Erase`, and reads the floors and transitions afterward. It runs `bend verification/deletion_parity.bend <queries>` as a subprocess and compares Bend's node and link lists with Rust's as multisets, so a lost duplicate link counts as a disagreement.

The harness is an example rather than a test. Every Clippy run compiles it, but it runs only on request, so `tools/verify.sh` passes on a machine without Bend. An ignored test or an environment switch would make the suite's result depend on the machine.

### Encoding

A query is an ASCII line, `LABEL X NODES LINKS`. NODES is `n,n,...`, LINKS is `s:d,s:d,...`, and either is `-` when empty. Bend prints `LABEL NODES LINKS` for `erase(graph, X)`. Labels are `g<index>`.

[deletion_parity.bend](../verification/deletion_parity.bend) calls LAWS.bend's `erase` and only parses and prints. It also imports PROOF.bend, so Bend's checker refuses to run it while any law fails. `bend <file> <args>` checks the file and its imports with Bend's own checker, then runs `main` on the JavaScript lane; the kernel is not involved. That lane overflows its stack on inputs of about 30 KB, because Base's `String.split` recurses once per character, so the harness sends 100 graphs, about 11 KB, per Bend run.

### Failure behavior

Every failure below exits non-zero and names its cause. The [controls](reviews/evidence/2026-12-07-deep-deletion-laws/controls.sh) produce each one and fail unless the harness reports it.

| Failure | Observed |
|---|---|
| No Bend executable | `could not start`, exit 1 |
| Bend exits non-zero | The harness prints the status, batch, stdout and stderr, exit 1 |
| Malformed query | Bend prints `malformed query: <line>` to stderr and exits 2 |
| A model change breaks a law | Bend's checker refuses to run, prints SOME PROOFS FAIL, exit 1 |
| Malformed, missing, duplicate or extra answers | Each is named, exit 1 |
| Output differs between runs | Stops at the first differing run, exit 1 |
| Disagreement | One `DISAGREE` line per graph, with the input and both results, exit 1 |

A changed model runs only if its laws are removed too. With the laws removed, the four `erase` mutations above disagree with Rust on 68, 77, 134 and 208 of 300 graphs. A kernel `Erase` that keeps transitions into the erased node disagrees on 68.

### Repeatability and cost

Three runs of seed 26 returned the same answers (SHA-256 `a40e6ac3…`). Each run of 5,000 graphs made 50 Bend runs. The four logged runs took 14.9–29.8 s, 0.3–0.6 s per Bend run, on the 8 threads of the host above while other work raised its load average from 5.1 to 6.4. Most of a Bend run is checking the proofs and starting up: one graph took 256–295 ms and a batch of 100 took 250–310 ms. Setup needs only the pinned `bend` binary.

### Model and kernel

The comparison tests the model against the kernel only as far as the two describe the same thing:

- **IDs.** A `NodeId(u64)` becomes its integer as a `Nat`. `NodeId`s are equal exactly when their integers are, and `same_eq` proves `same` is `Nat` equality.
- **Nodes.** A map keys floors by `NodeId`, so its nodes are distinct. The model allows repeated nodes but receives none.
- **Links.** Each transition becomes the link `(from, to)`; its ID and kind are dropped. Two transitions with the same ends become two equal links, so the comparison counts them.
- **Erase.** `Erase(x)` removes floor `x` and keeps the transitions whose `from` and `to` both differ from `x`, as `erase` does. It also vacates the cell's boundaries, removes layout anchors, stair runs and the start; the model has none of these and the harness does not compare them.
- **Absent IDs.** Rust rejects erasing an absent node with `MissingNode` and keeps the map. For a well-formed graph and an absent ID, `erase` changes nothing, so the harness compares the unchanged map.
- **Derived links.** A compiled map also links adjacent floors and doors. The model does not cover them, and the generator keeps floors apart.

### Gate step 4 statement

- **Formal proof.** A and B hold for the model for every graph and every ID, and `same` is `Nat` equality. They say nothing about Rust.
- **Tested.** On 10,000 random graphs from two seeds, Rust's `Erase` and the model's `erase` leave the same nodes and links. The Rust test checks the first 1,000 graphs of seed 26 against B restated in Rust. This is empirical evidence about those inputs. Bend's answers come from its JavaScript runtime evaluating the model, a path the kernel verdict does not cover.
- **Trusted.** Bend's front end and runtime, the kernel, Lean and the C compiler above, the generator, the harness's parsing and comparison, and the correspondence argued under [Model and kernel](#model-and-kernel).
- **Not established.** That Rust's `Erase` satisfies A and B outside the generated shape: adjacent floors with their neighbor and door links, stair transitions, edit histories, maps above 6 floors or IDs above 4,999. That Rust's other edits preserve reference integrity. Nothing is checked exhaustively.

### Gate step 5 decision

The owner decided on 2026-12-06: deepen the deletion laws before any new fixture. #26 replaced the five case-table laws with the two above, locked in LAWS.bend and compared with the kernel on random graphs. Gate step 2's fixture comes next. Bend stays an opt-in subprocess check, outside `tools/verify.sh` and CI, and native compiled integration stays deferred.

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
