# Formal verification and Rust/Bend feasibility

Status on 2026-12-07: Bend 2 and its proven kernel accept two deletion laws, reference integrity and exact effect, for every graph of the reference model in [LAWS.bend](../verification/LAWS.bend). On 10,000 seeded random graphs, the Rust kernel's `Erase` and the model's `erase` leave the same nodes and links ([Rust/Bend parity](#rustbend-parity)). That agreement is test evidence about those graphs, not a proof about the Rust kernel.

Gate steps 2 and 3 for headings and connections cover 68 hand-written cases and 20,000 seeded cases (#51, #60). The independent Rust reference, the kernel and Bend agree on those cases, including which door each link uses. A separate bounded check compares the two Rust implementations on every exit list of up to two headings. The [approved connection laws](#approved-connection-laws) now prove two equivalences inside Bend. The Rust comparison remains empirical. [Connection fixture](#connection-fixture)

[Which real failures do these laws rule out?](reviews/evidence/2026-12-14-i94-deep-law-assessment/coverage.md) The historical study compares the signed scope with physical traversal and editor execution. It proposes research, not new proof claims.

[Verification strategy](VERIFICATION-STRATEGY.md) maps the three correctness objectives to the signed laws and defines what authoring, Preview and storage must agree on.

## Toolchain for new verification work

For new proof replay and toolchain work, use [Bend 2.0.41 with Lean 4.34.0](../verification/toolchains/bend-2.0.41/README.md). The setup and replay below are retained for the historical Bend 2.0.40 receipts. The source-only CI gates are unchanged.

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

[LAWS.bend](../verification/LAWS.bend) holds the model and the owner-approved laws from #26; [PROOF.bend](../verification/PROOF.bend) imports it and proves them. The owner signed off on the three deletion laws on 2026-12-07 at SHA-256 `0335bad3bd4214e47c5c71e210803d9e26569926deb9af8a3dedd89c0cdfadba`. Reviews I26, I26b and I26c then showed weakened helpers that passed every automated check, so the owner approved laws that fix what the functions in A and B mean. The owner signs each LAWS.bend hash in a comment they post themselves on PR #33, and review compares LAWS.bend with that comment, not with this page. Agents post under the owner's account too, so review cannot tell from GitHub who wrote a comment; the owner vouches for their own signature. The owner signed the current hash on 2026-12-08 ([comment](https://github.com/TrainerX493/BDRPG/pull/33#issuecomment-7534993816), posted by the lead on the owner's instruction). Current LAWS.bend SHA-256: `0532d89cb81c23513d0d2606ee5274cbd1898091dd421e66857e0bb7c327137a`. The controls check LAWS.bend against this line, so that a stale page fails them. Changing a law, or a definition a law mentions, needs the owner's sign-off again.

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

B fixes which nodes and links remain, not how many copies of a repeated link remain. The random comparison and the kernel test check repeated links, because both compare link lists as multisets.

The meaning laws state what `same`, `node_of`, `link_of` and `wellformed` compute, the functions A and B mention besides `erase`. Each holds for all IDs and lists; `append` is Base's `List.append`.

| Law | Statement | Proof |
|---|---|---|
| `same_refl` | `same(a, a) == True` | Induction on `a` |
| `same_eq` | If `same(a, b) == True`, then `a == b` as `Nat`s | Induction on `a` and `b`; mismatched zero and successor give `False == True`, refuted |
| `node_of_one` | `node_of(Graph{[a], ls}, y) == same(a, y)` | `or(p, False) == p` |
| `node_of_append` | `node_of(Graph{append(ns, ms), ls}, y) == or(node_of(Graph{ns, ls}, y), node_of(Graph{ms, ls}, y))` | Induction on `ns`, with `or` associativity |
| `link_of_one` | `link_of(Graph{ns, [Link{a, b}]}, c, d) == and(same(a, c), same(b, d))` | `or(p, False) == p` |
| `link_of_append` | `link_of(Graph{ns, append(ls, ks)}, a, b) == or(link_of(Graph{ns, ls}, a, b), link_of(Graph{ns, ks}, a, b))` | Induction on `ls`, with `or` associativity |
| `wellformed_nil` | `wellformed(Graph{ns, Nil}) == True` | Computation on symbolic `ns` |
| `wellformed_append` | `wellformed(Graph{ns, append(ls, ks)}) == and(wellformed(Graph{ns, ls}), wellformed(Graph{ns, ks}))` | Induction on `ls`, with `and` associativity |
| `wellformed_one_link` | `wellformed(g) == and(node_of(g, a), node_of(g, b))` for `g = Graph{ns, [Link{a, b}]}` and every `ns` | `and(p, True) == p` |

What these pin, on every graph:

- **`same`** is exactly `Nat` equality, so `not(same(y, x))` in B means `y ≠ x`.
- **`node_of(Graph{ns, ls}, y)`** is "y occurs in `ns`", whatever `ls` is. For `Nil`: `node_of_append` with `Nil` and `[y + 1]` gives `same(y + 1, y) == or(node_of(Graph{Nil, ls}, y), same(y + 1, y))`, and `same(y + 1, y)` is `False` by `same_eq`, so `node_of(Graph{Nil, ls}, y)` is `False`. A list `h <> t` is `append([h], t)`, so `node_of_append` and `node_of_one` give `or(same(h, y), node_of(Graph{t, ls}, y))`.
- **`link_of(Graph{ns, ls}, a, b)`** is "a → b occurs in `ls`", whatever `ns` is, by the same steps with `link_of_one` and the one-link list `[Link{a + 1, a + 1}]`.
- **`wellformed(Graph{ns, ls})`** is "both ends of every link in `ls` occur in `ns`", by `wellformed_nil`, `wellformed_append` and `wellformed_one_link`.
- **`erase`**: B fixes which nodes and links `erase(g, x)` holds, but not their order or how many copies of a repeated link remain. The random comparison checks the copies of a repeated link against Rust. Nothing checks order, which matters neither for membership nor for the kernel's maps keyed by ID, and the generator never repeats a node.

Bend checks the laws. Review I26d also checked each step from the laws to every graph in Bend with the helpers left abstract; only the induction joining those steps is on paper. `has_node`, `has_link`, `links_within`, `put`, `keep_nodes` and `keep_links` appear in no law. They matter only through the functions above, so no helper that A or B depends on is left to review alone; review reads only the laws themselves. Copies of a repeated link in `erase`'s output are covered by the comparison, not by a law, and nothing covers their order.

Laws dropped as implied by the ones above:
- `wellformed_one_src` and `wellformed_one_dst` follow from `wellformed_one_link`, `node_of_one`, `same_refl` and `same_eq`.
- `has_node_nil`, `has_node_append`, `has_link_nil`, `has_link_append`, `links_within_nil` and `links_within_append` are the `node_of`, `link_of` and `wellformed` laws with the projection definitions of those three unfolded. The `Nil` cases follow as shown above.

[Verdict log](reviews/evidence/2026-12-07-deep-deletion-laws/verdict.log) · [controls](reviews/evidence/2026-12-07-deep-deletion-laws/controls.log). `bend verification/PROOF.bend -o PROOF.bendtt` regenerates the kernel translation byte for byte; the verdict log records its SHA-256.

### Negative controls

[controls.sh](reviews/evidence/2026-12-07-deep-deletion-laws/controls.sh) runs each control with `--verdict` and fails unless it fails as stated.

| Mutation | Result |
|---|---|
| `erase` keeps links into `x`, keeps links out of `x`, drops self-links that avoid `x`, or keeps node `x` | The verdict fails in `links` or `nodes`. A [refutation](reviews/evidence/2026-12-07-deep-deletion-laws/refute/) derives `Empty` from the targeted law's statement on a graph of one or two nodes. It checks against the mutant and fails against the real model. The first two also refute A. |
| A `?TODO` proof, or a law's proof deleted | `1 TODO found` |
| An `@unsafe` proof | `defs that depend on @unsafe: LAWS.node_effect` |
| `wellformed` always `True`, with the proofs of A and `wellformed_append` replaced by `{==}` | A becomes vacuous and checks; the verdict fails at `wellformed_one_link` |
| The same with the meaning laws deleted | ALL PROOFS CHECK, but LAWS.bend's hash differs from the recorded one |
| [`links_within`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/src_only.patch) checks only each link's `src` | Fails at `wellformed_one_link` |
| [`links_within`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/skip_self.patch) lets every self-link through | Fails at `wellformed_one_link` |
| [`has_link`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/undirected.patch) also accepts `b → a` | Fails at `link_of_one` |
| [`has_node`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/xor_node.patch) uses `xor`, so a repeated node cancels | Fails at `node_of_append` |
| [`has_link`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/xor_link.patch) uses `xor`, so a repeated link cancels | Fails at `link_of_append` |
| [`same(0n, 0n)`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/same_zero.patch) is `False` | Fails at `same_refl` |
| [`wellformed`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/at_most_one.patch) also requires at most one link (I26c W6) | Fails at `wellformed_append` |
| [`has_node`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/skip_third.patch) skips the third node (W1), [`links_within`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/dst_only.patch) checks only `dst` (W2), [`has_link`](reviews/evidence/2026-12-07-deep-deletion-laws/weak/first_directed.patch) checks direction only for the first link (W3) | The verdict fails; refutations show `node_of_append`, `wellformed_one_link` and `link_of_append` false |
| LAWS.bend as committed | Its SHA-256 matches the recorded one |

Each weakened-helper patch except W1–W3 also re-does whatever proofs the weakening breaks among the laws that still hold; the W6 patch re-proves A. With the target law's proof removed, the verdict reports `1 TODO found`, so every other law still checks. For every weakened helper, a refutation of the target law checks against the weakened definitions and fails against the real ones. W1–W3 have only the refutation.

A failed proof alone does not show which law a mutant breaks, because the proofs restate erase's keep test and any rewrite of it breaks them. The refutations show the law itself is false.

### Trust

Bend has no separate trust report. `--verdict` prints ALL PROOFS CHECK only when both checkers accept every definition outside Base and none relies on `@unsafe` or foreign code.

- PROOF.bend imports only Base and LAWS.bend. Neither has an `@unsafe` definition, foreign effect or `?` placeholder. Bend has no axiom or postulate form. A law without a proof counts as an open TODO and fails.
- The kernel translation holds 65 definitions: LAWS.bend's model and 12 laws, PROOF.bend's lemmas and helpers, and the Base definitions they use. Each has a body. Its law types match the statements above.
- The verdict trusts the front end's translation, which has no proof, the kernel source (including its `.bendtt` parser, whose `partial def`s no Lean theorem covers), Lean 4.34.0 and the C compiler behind `leanc`. The `bend` front end is the published release binary, checked only by its asset digest, not rebuilt from the commit. The kernel source contains no `sorry`, `axiom` or `admit`, and Lean accepted every proof in it while building. This verdict does not audit what the kernel's theorems state.
- The verdict cannot tell whether a helper means what its name says. The meaning laws fix `same`, `node_of`, `link_of` and `wellformed` on every graph, as argued above, and B fixes `erase` up to the order and copies in its output; the random comparison checks the copies of a repeated link, and nothing checks order. Review reads the law statements and compares LAWS.bend with the owner's signed hash.

The Rust test `erase_removes_exactly_the_node_and_its_links_on_random_graphs` runs real erase commands on the first 1,000 [shared random graphs](#rustbend-parity). It checks the result against `erase` restated in Rust as an exact multiset, and requires the set to include absent IDs, self-links and repeated links. This is test evidence. The [portable passage cases](../verification/passage-cases.json) independently exercise the Rust/Wasm ABI on ordinary, stepped, blocked, malformed and ambiguous input.

| Integration alternative | Next experiment | Current evidence |
|---|---|---|
| Reference model and differential tests | Recheck affected inputs under independent review if the model changes; a changed law or definition needs a new owner signature | All 10,000 deletion graphs and all 20,068 heading and connection cases agree. |
| Bend subprocess | The same harness design for any later fixture | Deletion runs took 0.23–1.1 s. Both harnesses keep each batch below the JavaScript lane’s string processing limit. |
| Native compiled integration | Compile the same pure model, inspect its supported calling convention, then call and compare the fixture through Rust | `bend -o` emits C, JavaScript or a native binary. None built or called from Rust yet. |

The [two approvals](#approved-connection-laws) cover the pinned statements and their inputs. They do not approve integrating Bend into the editor.

## Rust/Bend parity

On 2026-12-07 (#26) the Rust kernel and the Bend model left the same graph on all 5,000 random graphs from seed 26, in 3 runs with byte-identical output, and on all 5,000 from seed 7. [Parity log](reviews/evidence/2026-12-07-deep-deletion-laws/parity.log) · [controls](reviews/evidence/2026-12-07-deep-deletion-laws/controls.log)

With `bend` 2.0.40 on `PATH` (installed as above; the controls also need Lean):

```sh
cargo run --locked --offline --example bend_parity -- 5000 3     # COUNT RUNS [SEED]; BEND=<path> picks another executable
bash docs/reviews/evidence/2026-12-07-deep-deletion-laws/controls.sh <scratch dir>
```

[deletion_graphs.rs](../fixtures/deletion_graphs.rs) generates the cases from a seed with SplitMix64. The kernel test and the harness both call it, so they share one case source. Each graph has up to 6 distinct node IDs below 4, 64 or 5,000, and up to 8 links among them. One link in six is drawn as a self-link and one in six as a repeat of an earlier link. A graph with nodes erases one of them three times in four; otherwise, and always for a graph with no nodes, the case erases any ID in range, which may be absent. Seed 26's 5,000 graphs include 706 with no nodes and 1,508 that erase an absent ID, 3,268 with a self-link and 2,696 with a repeated link, and erasing removes 8,353 links in all.

For each case the harness, [bend_parity.rs](../examples/bend_parity.rs), paints the nodes three cells apart and adds one Portal transition per link, using real `Paint` and `AddTransition` commands. It checks that the map holds the generated graph, applies a real `Erase`, and reads the floors and transitions afterward. Before and after erasing, it also checks that every transition's ends are floors and that the compiled revision holds the same floors and exactly those links. It runs `bend verification/deletion_parity.bend <queries>` as a subprocess and compares Bend's node and link lists with Rust's as multisets, so a lost duplicate link counts as a disagreement.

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

A changed model runs only if its laws are removed too. With the laws removed, the four `erase` mutations above disagree with Rust on 68, 77, 134 and 208 of 300 graphs. A kernel `Erase` that also drops self-links away from the erased node disagrees on 104. One that keeps transitions into the erased node leaves them dangling, and the harness reports the dangling transition before it compiles the map or runs Bend.

### Repeatability and cost

Three runs of seed 26 returned the same answers (SHA-256 `a40e6ac3…`). Each run of 5,000 graphs made 50 Bend runs. The four logged runs took 11.6–21.3 s, 0.23–0.43 s per Bend run, on the 8 threads of the host above at a load average of 3.5–4.2. Most of a Bend run is checking the proofs and starting up: one graph took 251–338 ms and a batch of 100 took 245–269 ms. Setup needs only the pinned `bend` binary.

### Model and kernel

The comparison tests the model against the kernel only as far as the two describe the same thing:

- **IDs.** A `NodeId(u64)` becomes its integer as a `Nat`. `NodeId`s are equal exactly when their integers are, and `same_eq` proves `same` is `Nat` equality.
- **Nodes.** A map keys floors by `NodeId`, so its nodes are distinct. The model allows repeated nodes but receives none.
- **Links.** Each transition becomes the link `(from, to)`; its ID and kind are dropped. Two transitions with the same ends become two equal links, so the comparison counts them.
- **Erase.** `Erase(x)` removes floor `x` and keeps the transitions whose `from` and `to` both differ from `x`, as `erase` does. It also vacates the cell's boundaries, removes layout anchors, Smooth uphill and the start; the model has none of these and the harness does not compare them.
- **Absent IDs.** Rust rejects erasing an absent node with `MissingNode` and keeps the map. For a well-formed graph and an absent ID, `erase` changes nothing, so the harness compares the unchanged map.
- **Derived links.** A compiled map also links adjacent floors and doors. The model does not cover them. The generator keeps floors apart, and the harness checks that the compiled revision holds no other links.

### Gate step 4 statement

- **Formal proof.** A and B hold for the model for every graph and every ID, and the meaning laws hold for the helpers. B fixes membership, not multiplicity; the random comparison and the kernel test check repeated links as multisets. None of this says anything about Rust.
- **Tested.** On 10,000 random graphs from two seeds, Rust's `Erase` and the model's `erase` leave the same nodes and links. The Rust test checks the first 1,000 graphs of seed 26 against `erase` restated in Rust as an exact multiset. This is empirical evidence about those inputs. Bend's answers come from its JavaScript runtime evaluating the model, a path the kernel verdict does not cover.
- **Trusted.** Bend's front end and runtime, the kernel, Lean and the C compiler above, the generator, the harness's parsing and comparison, and the correspondence argued under [Model and kernel](#model-and-kernel).
- **Not established.** That Rust's `Erase` satisfies A and B outside the generated shape: adjacent floors with their neighbor and door links, edit histories, maps above 6 floors or IDs above 4,999. That Rust's other edits preserve reference integrity. Nothing is checked exhaustively.

### Gate step 5 decision

The owner decided on 2026-12-06: deepen the deletion laws before any new fixture. #26 replaced the five case-table laws with the two above, locked in LAWS.bend and compared with the kernel on random graphs. Gate step 2's fixture followed in #51 ([Connection fixture](#connection-fixture)). Bend stays an opt-in subprocess check, outside `tools/verify.sh` and CI, and native compiled integration stays deferred.

## Connection fixture

`tools/verify.sh` checks 68 hand-written cases and 512 generated cases for each of seeds 60 and 7 against the Rust reference. The generated test took 0.08 s in the recorded debug run. The optional Bend example also agreed on the 68 cases and on 10,000 generated cases per seed. [Commands, results and hashes](reviews/evidence/2026-12-11-bend-generated-comparison/parity.log)

```sh
cargo test --locked --offline --test connection_cases
cargo run --locked --offline --example bend_connections -- 2
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
  cargo run --locked --offline --example bend_connections -- --generated 10000
systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- \
  python3 docs/reviews/evidence/2026-12-11-bend-generated-comparison/controls.py
```

Set `CARGO_BUILD_JOBS=2` and put the pinned Bend executable on PATH or set `BEND` to its path. The positional argument in fixture mode repeats Bend and checks identical output. Generated mode accepts an optional seed after the case count. Append `--rust-only` to run the example without Bend. CI checks hashes and runs the Rust tests without invoking Bend.

### Fixture and generator

[connection-cases.txt](../verification/connection-cases.txt) holds the expected answer after ` = ` for each of 25 heading cases and 43 plan cases. Both groups cover ordinary, blocked, ambiguous and malformed cases. The generator writes the same query format with reproducible seed and case numbers in each label.

- **Heading steps.** `H LABEL HEADING TURN MAX EXITS` applies a signed turn to a heading, clockwise from north in 1/32 turns. The answer is `REQUESTED CHOSEN`, with `-` when no exit is chosen. The requested heading wins when present. Otherwise exactly one distinct exit must lie within MAX ticks, measured the shorter way round. A start or exit of 32 or more is invalid.
- **Plans.** `M LABEL REACH FLOORS BOUNDARIES PORTALS` lists floors as `id:x:z:level`, boundaries as `node:side:face` and portals as `from:to`. Boundary IDs are one-based positions in the boundary list. The answer lists directed links as `from>to:walk`, `from>to:door:ID` or `from>to:portal`. The answer is `-` when there are no links.
  - Neighbouring columns connect when the level difference is at most REACH and neither opposing face is a wall. A level edge shares one face. A step has two faces, and when both are doors the lower face supplies the ID.
  - Each portal contributes one directed link, including self-portals and repeated portals.
  - Repeated floor IDs, shared cells, missing boundary or portal endpoints, and two boundaries on one edge produce `invalid`.

[connection_graphs.rs](../fixtures/connection_graphs.rs) uses SplitMix64 and alternates heading and plan cases. It cycles all sixteen opposing face pairs across clear, wall, door and opening on stacked plans with neighbours at reach and one level on either side. It varies orientation, floor IDs, floor and boundary order, reach, and elevations including the limits. Each 10,000-case seed includes 625 dedicated two-door plans and 78 stacked plans with two distinct doors, for 703 plans that exercise door choice. Other plans cover exact reach, same-level edges, separated columns, repeated portals and malformed records. Heading cases carry 3–25 exits with repeats, offsets near half a turn and late requested exits. Malformed starts and exits cycle through 32, 33, 34, 255, 256 and 2⁴⁸ − 1. Malformed exits appear first, in the middle and last.

### Model and kernel

- **Rust reference.** [connection_cases.rs](../fixtures/connection_cases.rs) uses pairwise floor comparisons, its own edge representation, and a set of distinct nearby exits. The kernel adapter runs real `SetDimensions`, `Paint`, `SetBoundary` and `AddTransition` commands and reads the real compiler's links via `compile_with_ordinary_step_mm`. It uses the kernel's `Heading` and `movement::continuation` for requests. It explicitly selects the historical comparison limit REACH × elevation increment plus half an increment to exercise the kernel's rounding down; this is not a comparison against the new #126 default admission. The signed inputs and statements are unchanged.
- **Bend.** [connections.bend](../verification/connections.bend) computes the connections and checks the strict heading bound for the start and every exit before choosing a heading. [connection_parity.bend](../verification/connection_parity.bend) parses and prints the exchange. [connection-definitions.sha256](../verification/connection-definitions.sha256) records the two evaluated definition files, and `tools/verify.sh` requires and checks both entries. The evidence log records the Bend executable and `Base` digests separately. The historical candidate laws project travel kind only. The approved plan law in #55 preserves the ordered records, including door IDs.
- **Scope.** The parser limits headings to Bend's input range (0 through 2⁴⁸ − 1), turns to safe `i32` arithmetic, coordinates to `i32`, levels to `i16`, MAX to `u8`, and REACH to 399. The comparison reads compiled link topology. Traversal geometry, runtime permissions, stairs, layout surfaces and exterior walls are outside its scope.

### Exchange and controls

[bend_connections.rs](../examples/bend_connections.rs) sends queries in files of up to 10,000 bytes to stay below the JavaScript lane's string processing limit. One Bend process reads the files in order and prints one answer per label. The harness compares sorted link lists as multisets, preserving counts by source, destination and travel with door ID. It fails on invalid subprocess output, missing, repeated or unasked labels, differing fixture repeat output, or a disagreement naming the input and each answer.

[The controls](reviews/evidence/2026-12-11-bend-generated-comparison/controls.py) mutate a temporary copy of the kernel, Rust reference and Bend model in turn. On each side, the upper face winning disagrees on `doors-both-faces`, accepting heading 33 disagrees on `invalid-start`, exclusive reach disagrees on `exact-reach`, and dropping duplicate portals disagrees on `repeated-portals`. A Bend mutation that validates only the last exit disagrees on both an interior generated exit and the `malformed/interior-exit` fixture. The definition hash check rejects the changed Bend model and either omitted manifest entry. [Control output](reviews/evidence/2026-12-11-bend-generated-comparison/controls.log)

### Gate step 4 statement

- **Evaluated cases.** The kernel, reference and Bend agree on the 68 fixture cases and 20,000 generated cases. This samples plans of up to five floors, portal multiplicity, longer exit lists and malformed inputs. Bend's answers come from its JavaScript runtime.
- **Bounded checking.** The kernel and Rust reference agree on all 575,008 combinations of requested heading, exit lists of length zero to two, and MAX 0 to 16.
- **Trust and scope.** The comparison depends on the parser, kernel adapter, reference, Bend front end and runtime, and equality check. The evidence covers the evaluated inputs and the stated short-list bound.
- **Formal proof.** #55 establishes [two equivalences in the Bend model](#approved-connection-laws), independently of the fixture counts.

[Original #51 fixture evidence](reviews/evidence/2026-12-11-bend-connections/)

### Approved connection laws

The [two statements and manifests](https://github.com/TrainerX493/BDRPG/issues/55#issuecomment-7654407771) were [approved on 2026-12-13](https://github.com/TrainerX493/BDRPG/issues/55#issuecomment-7668696491). Each manifest pins the statement, readable specification, shared [implementation model](../verification/connections.bend), Base, BendTT source and Bend 2.0.40 executable. From 2026-12-19, a change to a statement, its specification or the model it mentions needs a new owner signature for the affected root; a change to Base, the BendTT source or the executable goes through independent review with an updated manifest. The proofs live in separate files.

| Statement | Approved manifest SHA-256 |
|---|---|
| [Plan compilation](../verification/plan_law.bend) | [`5ff4591440d3014d613593ed7e9e1653dfd6bd8cf2d76f358e8f72029a531637`](../verification/plan.sha256) |
| [Heading request](../verification/heading_law.bend) | [`362c3b9f3647d175601ced2e3557570d81ad54cf8e77533e0d05251d25c91bab`](../verification/heading.sha256) |

**Plans.** For every `Plan`, `compile_plan(p) == plan_spec(p)`. The model returns no result when validation fails, otherwise the exact ordered list of connections. The [specification](../verification/plan_spec.bend) counts occurrences of floors, identifies edges by their doubled midpoints and visits floor pairs with the portal list as its tail. The [proof](../verification/plan_proof.bend) relates these checks to the model’s validators and side lookup. It proves each row with an arbitrary tail, so the result preserves order, door IDs, directions and repeated portals. Invalid plans are included.

**Headings.** For every natural start and limit, signed turn and list of natural exits, `request_heading(h,t,limit,exits) == heading_spec(h,t,limit,exits)`. The [specification](../verification/heading_spec.bend) searches the 32 compass positions instead of traversing the exits to choose a continuation. The [proof](../verification/heading_proof.bend) covers invalid starts and exits, signed wraparound, the exact match and the unique distinct nearby exit. Neither the exit-list length nor the turn magnitude is bounded by the fixtures.

**What passed.** Both missing-proof declarations report one TODO when checked alone. Both proof files return `ALL PROOFS CHECK` with the pinned checker and again with a kernel built from the pinned source using Lean 4.34.0. The replay checks both translated theorem types and the complete emitted bytes. Reversing a source and destination or shifting the 32-tick period broke the respective proof. Replacing either final body with reflexivity also failed. The [checker trust limits](#checker-verdict) still apply. These are two equivalences between Bend definitions, not a proof that the specifications express every design intention, that the runtime is correct or that Rust implements them for every input.

**Runtime limit.** The existing Rust kernel, reference and Bend model agree on 20,068 cases. A separate replay compares the typed model and both specifications with the original Bend adapter’s ordered output, before Rust sorts the links. The model matches the ordered corpus throughout. The specifications match on 19,878 cases. On 95 invalid starts in each seed, the JavaScript evaluator computes `h + residue(t)` in [the heading specification](../verification/heading_spec.bend#L49) before rejecting the invalid start. At 2⁴⁸ this exceeds its largest immediate. The model still returns `invalid`. All 190 exceptions were reproduced individually. Do not use this evaluator as a total oracle for arbitrary input. The natural-number theorem, the signed sources and the observed overflow are separate facts.

The reverse can occur outside the Rust fixture’s turn range. In [the independent review](reviews/I55.md), a valid start of 1 and a positive turn of 2⁴⁸−1 overflowed the JavaScript model’s addition before wrapping. The specification returned the expected heading and continuation. Neither evaluator is a total oracle for the theorem.

[Replay instructions, checker output and controls](reviews/evidence/2026-12-13-bend-connections/). Neither proof changes the editor, the signed deletion laws or the decision to defer native Bend integration.

## Diagnostic identity

Choosing “Blocked #21 to #22” and inspecting Tile Space #22 must not silently select the opposite direction on return. [The approved statement](https://github.com/TrainerX493/BDRPG/issues/96#issuecomment-7711510531) compares **every** status and display, not just the final Inspector target. For every finite list of published catalogues and visible choices, `M.run(entries) == S.exact(entries)`. The [eight approved inputs](reviews/evidence/2026-12-14-i96-journal/identity/UNSIGNED.sha256) retain their historical filenames and bytes.

The [proof](../verification/diagnostic-identity/proof.bend) relates filtered indexing to counting visible predecessors, and typed identities to codes that preserve both endpoints. Three ordered searches (exact, subject, related) give the earliest positive maximum in the specification. Reconstructing the per-map choices from earlier facts gives the same recall even after a filter hides a choice, a revision changes and changes back, or a refusal leaves the display untouched. Induction on the remaining entries gives the whole list of observations, including empty histories and duplicate keys. A key need not distinguish identical occurrences.

[Replay and controls](reviews/evidence/2026-12-14-i96-diagnostic-proof/) checked the exact declaration with Bend 2.0.40 and a fresh BendTT kernel. A [finite control](reviews/evidence/2026-12-14-i96-journal/CHECK.md) also shows why both definitions matter: if both forget the destination, they agree on the wrong row at entry 8. The proof equates two Bend definitions. It assumes the supplied catalogues and choices; it does not certify their production, Rust's filter-only shortcut, desktop input, edits or the separate transaction study. Its `InvalidStairRun` and `AbstractStair` labels are historical: Rust no longer reports either finding ([#286](https://github.com/TrainerX493/BDRPG/issues/286)). The [checker trust limits](#trust) still apply.

## First contact

When a wall and a slab stop the same step, “blocked” alone does not identify the obstruction. [The #95 approval](https://github.com/TrainerX493/BDRPG/issues/95#issuecomment-7711508809) binds the whole [seven-input package](reviews/evidence/2026-12-14-i95-contact/unsigned/UNSIGNED.sha256). For every Bend body, ordered list of solids and query, `M.first(body, scene, q) == S.exact(body, scene, q)`. This compares Clear or all four fields: leg, entry distance on that leg, original list rank and source tag.

The [proof](../verification/first-contact/proof.bend) relates strict overlap on each expanded axis to clamping the doubled body centre to the solid. A moving leg changes just one natural coordinate. Splitting at the first unit interval yields either an immediate hit or a shifted answer on the shorter leg. Induction relates scanning the solids to testing midpoints in travel order. Lifting this to routes preserves the first leg and breaks exact ties by original list order. A stationary leg tests occupancy once; a route with no legs tests nothing. Solids may be flat vertically and tags may repeat.

[Replays and negative controls](reviews/evidence/2026-12-14-i95-contact-proof/) checked the unchanged declaration with Bend 2.0.40 and a fresh BendTT kernel. This proves agreement inside the integer model, not continuous geometry or Rust. The [translation and scaling argument](reviews/evidence/2026-12-14-i95-contact/unsigned/README.md), [production assumptions](reviews/evidence/2026-12-14-i95-contact/bridge.md) and [checker assumptions](#trust) remain separate. Historical Rust probes found [#99's fractional CustomSurface discrepancy](https://github.com/TrainerX493/BDRPG/blob/45a9a33a15c428e281b34c2f10c79bdb41737b08/docs/reviews/I162-I99-EXACT-TOUCH.md) and a separate fractional wall/slab tie discrepancy. #273 fixed the scoped off-cell CustomSurface cases on the exact integer-or-half-millimetre lattice without changing legacy Stair traversal. [#270](https://github.com/TrainerX493/BDRPG/blob/8c2949fee776bdbf79728462241fce737c15edfc/docs/reviews/I162-WALL-ROOF-TIE.md) checks a different ordinary equal-entry case where the Wall wins; it is not a replay or repair of the historical tie. Neither establishes general Rust collision correspondence.

[#97's comparison](../verification/production-97/README.md) (2026-12-25) has the signed models for first contact, plans and headings answer generated questions, and the normal suite compares the game with those answers. The historical tie discrepancy is gone. One known rounding difference remains, very far from the middle of a map and outside what the editor makes itself. [Another](../verification/production-97/README.md#known-difference), at the edges of Tile Spaces, is fixed. The model and the maps compare the first contact only. [FC-SET1](../verification/first-contact-visit-order-162/laws/FC-SET1.md) needs the index to find the same hits as a look at every solid that is left after repeated ones are dropped. On the scenes [a test compares every hit](../verification/production-97/README.md#what-is-compared) of whole legs along one axis with whole-number arithmetic. None differs, up to the rounding of doubles. For authored maps, ramps and the game in general that stays open. [The record for every signed law](reviews/I97-PRODUCTION-CORRESPONDENCE.md) says which code it is about, what ties them, and what running a model in the game or proving the Rust code would take.

## Coplanar support and route order

The [exact R7 statements and proofs](../verification/coplanar-162/README.md) cover two ordinary authored square floors sharing a cardinal edge at the same elevation. **162.S** relates the finite support checker to the whole square footprint over every rational point of every offered leg. Touching the closed support edge passes; overhang and off-plane points do not. **162.C** relates the directed-axis scan to ordered affine parameters on the straight segment between the authored centres, and proves that canonical routes pass the support checker. A supported detour or backtrack still fails the canonical check.

Both exact roots passed pinned BendTT at the [proof checkpoint](reviews/I162-coplanar-proof.md). The original statement approval permits proof work; it is not a proof signature or merge decision. The default check verifies source bytes, and [kernel replay](../verification/coplanar-162/README.md#optional-kernel-replay) is opt-in. The [Rust observations](reviews/I162-coplanar-proof.md#what-the-model-proofs-establish) are separate finite tests. Neither proof establishes production correspondence, continuous real-valued geometry, external encoding, collision clearance or runtime permission. [#162](https://github.com/TrainerX493/BDRPG/issues/162) is broader than these laws.

## Portal-to-Walk handoff and missing Portal

The [#246 sign-off](https://github.com/TrainerX493/BDRPG/pull/246#issuecomment-7878836101) covers the [PW1 specification](https://github.com/TrainerX493/BDRPG/blob/f52f1244e48232d0cbdcd8c55d87e90cebb65475/verification/portal-walk-162/laws/SPEC.md). [**PW1-H**](https://github.com/TrainerX493/BDRPG/blob/f52f1244e48232d0cbdcd8c55d87e90cebb65475/verification/portal-walk-162/laws/PW1-H.lock.tsv) proves that, on the same admitted immutable snapshot, the Portal A→B commits B and the ordinary cardinal Walk consumes that actual returned state to commit C. [**PW1-M**](https://github.com/TrainerX493/BDRPG/blob/f52f1244e48232d0cbdcd8c55d87e90cebb65475/verification/portal-walk-162/laws/PW1-M.lock.tsv) is a separate request from A for an absent full-width Transition ID: it reports `MissingLink` for that exact ID, selects no link and retains A.

Standing, valid Portal endpoints, a clear B→C Walk and ordinary play are assumptions of this typed projection. The [pre-sign-off independent BendTT receipt](https://github.com/TrainerX493/BDRPG/blob/f52f1244e48232d0cbdcd8c55d87e90cebb65475/docs/reviews/I162-PW1-PROOF.md#independent-checks-of-the-r2-repository-placement) records the proof check separately from the source check.

## Wall grazing on two fixed snapshots

The [#266 sign-off](https://github.com/TrainerX493/BDRPG/pull/266#issuecomment-7900015494) covers the [two fixed wall-grazing snapshots](https://github.com/TrainerX493/BDRPG/blob/320c03c67e314919065ab098a3244086feb35307/verification/wall-grazing-162/laws/SPEC.md). In [**WG-W500**](https://github.com/TrainerX493/BDRPG/blob/320c03c67e314919065ab098a3244086feb35307/verification/wall-grazing-162/laws/WG-W500.lock.tsv), the footprint touches the side wall without penetrating it. The outbound Walk reaches East, the returned pose is standable, and the reverse Walk uses that state to restore the complete original West state. In [**WG-W600**](https://github.com/TrainerX493/BDRPG/blob/320c03c67e314919065ab098a3244086feb35307/verification/wall-grazing-162/laws/WG-W600.lock.tsv), the attempted Walk is rejected and reports first wall contact 250 mm along the attempted leg. The player does not advance and the complete starting West state is retained. The [independent proof receipt](https://github.com/TrainerX493/BDRPG/blob/320c03c67e314919065ab098a3244086feb35307/docs/reviews/I162-WALL-GRAZING-PROOF.md#checked-results) records both results.

For both packages, [normal Verify's proof-source steps](https://github.com/TrainerX493/BDRPG/blob/e839d966aa56ff8d663e53a34ac9977fcbc49627/tools/verify.sh#L255-L258) check inventory and source bytes without replaying the proofs. These signed results cover only the stated Bend models, not general geometry or production Rust/editor correspondence. [#162](https://github.com/TrainerX493/BDRPG/issues/162) remains open.

## Ramp-side projected trace on one fixed scene

The [#275 sign-off](https://github.com/TrainerX493/BDRPG/pull/275#issuecomment-7904895595) covers [**RS-S1**](https://github.com/TrainerX493/BDRPG/blob/3528a2e5b3d3644968c329327c6945e07683ce5d/verification/ramp-side-162/fixed-projected-trace-t5r2.bend#L13-L18), its [readable specification](https://github.com/TrainerX493/BDRPG/blob/3528a2e5b3d3644968c329327c6945e07683ce5d/docs/reviews/evidence/i162-ramp-side-projected-trace/RS-S1-SPEC.md) and its [exact meaning inventory](https://github.com/TrainerX493/BDRPG/blob/3528a2e5b3d3644968c329327c6945e07683ce5d/docs/reviews/evidence/i162-ramp-side-projected-trace/RS-S1-SEMANTIC-CANDIDATE.tsv). On the pinned authored scene, the actual Bend model's `Neighbor` request from Tile Space #27 to #61 projects to `Forward` with exactly four records in order: a left-closed/right-open `Span`, a `Transfer`, a left-open/right-closed `Span`, and `Arrival` at the full 64-bit Tile Space ID #61. The law does not assume that the request succeeds.

The [independent review](https://github.com/TrainerX493/BDRPG/pull/275#issuecomment-7904023845) records that pinned BendTT accepted the stock book and [rejected a separate book with the wrong first-span flag](https://github.com/TrainerX493/BDRPG/blob/3528a2e5b3d3644968c329327c6945e07683ce5d/docs/reviews/I162-RAMP-SIDE-PROJECTED-TRACE.md#direct-invalid-proof-control) at the intended equality. [Verify on master](https://github.com/TrainerX493/BDRPG/actions/runs/50751537901) checked 17 proof sources and the exact statement bytes without running BendTT. The projection omits numeric points, including the transfer anchors and arrival point. The law does not establish standing or support, collision or clearance, other routes, or correspondence to Rust, Preview or the desktop editor.

## Ordinary reciprocity (OR-RC1)

The [#301 owner signature](https://github.com/TrainerX493/BDRPG/pull/301#issuecomment-7942987251) covers [OR-RC1](https://github.com/TrainerX493/BDRPG/blob/83dccec94392fe7c4116626d94cd8913a98ebb94/verification/ordinary-reciprocity-162/laws/SPEC.md), [lock](https://github.com/TrainerX493/BDRPG/blob/83dccec94392fe7c4116626d94cd8913a98ebb94/verification/ordinary-reciprocity-162/laws/OR-RC1.lock.tsv) SHA-256 `4fc3d555290d25275597b738b54b8ee6115ac811fe117d63d3c117841c705da2`. For this fixed cardinal two-floor shape, every positive natural-number rise and each of the five wall choices (none, either facing side, or either far side) form a valid model plan, including refused crossings. The two queried directed crossings both return OnFoot exactly at rises up to 70 saved ticks (0.70 Elevation inclusive) with no facing Wall; otherwise both return no crossing. This classifies the two model links, not the complete graph, standing, clearance, movement or Rust correspondence.

## Ordinary default elevation: bounded #162 coverage

| Merged evidence | What it establishes |
| --- | --- |
| [#288 Rust Walk commands](https://github.com/TrainerX493/BDRPG/blob/23060735aad757fb136c17b4d08cd876f3f38b72/tests/ordinary_elevation_routes.rs#L35-L172) | The stored step size stays at 250 mm. On the two synthetic three-floor chains (0.0→0.3→1.0 and 0.0→0.7→1.0), one Preview commits the exact adjacent IDs both ways. At either end, a direct skip reports the exact missing link, retains the source, and the next adjacent Walk on the same Preview succeeds. |
| [#297 Bend graph checks](https://github.com/TrainerX493/BDRPG/blob/4cfba3f2488b61dfcb0a22aa3b735fa8525d0c37/docs/reviews/I162-ordinary-default-topology.md) | Seven fixed ordinary-default topology cases compare complete modeled graphs, with checked threshold and bad-witness controls. This is finite model evidence, not a movement proof. |
| [#298 Lantern Abbey Save/reopen](https://github.com/TrainerX493/BDRPG/blob/c9edfcd923474f1cc2114d8d51300b7d76632e29/docs/reviews/I286-ABBEY-REOPENED-ROUTE.md) | One generated, bound sample preserves saved bytes and authored records and repeats the same 14 moves on a fresh Preview after reopen, including Door #1 both ways. This is one route and round trip, not general persistence coverage. |
| [#300 Rust–Bend graph readback](https://github.com/TrainerX493/BDRPG/blob/f559bf6139a4161a3290274eb8ab98694f8ec2ba/docs/reviews/I162-ORDINARY-DEFAULT-RUST-READBACK.md) | Compiles the saved #288 fixture and its specified variations in Rust and compares each full typed link map to the fixed #297 expected graph, including IDs and Walk payloads. It does not execute the Walks on those saved maps. |

Together these establish graph agreement on seven fixed inputs and movement on the separately named Rust fixtures. Link-map agreement alone does not establish movement, support, clearance or Save/reopen. Other map and geometry families, arbitrary command sequences, and a proof of correspondence to production Rust remain unestablished by these receipts. [#162](https://github.com/TrainerX493/BDRPG/issues/162) remains open.

Two later merged checks extend different parts of this picture:

- [#302 unsigned fixed Step chains](https://github.com/TrainerX493/BDRPG/blob/4eb212f7b3d6bf2497b5a99fcf510e51b7a6fa43/docs/reviews/I162-ORDINARY-STEP-CHAIN.md): four checked Bend roots compose the two named #297 graphs with the actual typed consumer. Both directions admit the two adjacent moves; a missing shortcut retains the current TileId, and the next adjacent request uses that retained state. This is one-field model state on fixed inputs, not a newly signed law, physical support or a Rust proof.
- [#303 translated ordinary ramp](https://github.com/TrainerX493/BDRPG/blob/bc57981b43dbcb943b5b66cec41cb5f13e7da136/docs/reviews/I162-TRANSLATED-ORDINARY-RAMP.md): the Rust kernel reports exact outbound and reverse support points and standable endpoints on one translated westbound ramp, and one actual Preview commits the round trip. [Master Verify](https://github.com/TrainerX493/BDRPG/actions/runs/51012497875) passed. This checks one ordinary route, not arbitrary translations, support along other routes, or general correspondence.

## Highest floor under the body (HS1)

The owner signed [HS1](../verification/highest-support-162/laws/HS1.md) on 2026-12-23 ([comment](https://github.com/TrainerX493/BDRPG/pull/349#issuecomment-8015357889)). In a Bend model of one straight walk over any list of flat, rising and falling floor pieces, the height given to the body is always the highest floor under it, or none when there is no floor there, and that answer is the only one that fits. The [package](../verification/highest-support-162/README.md) lists its checks. The normal suite pins its files and compares the game with the model's answers on 1,000 generated walks. The proof itself says nothing about the Rust code, which floors or ramps a map has, or whether a walk is allowed.

## Height, open ways and step size on a painted map (PM1)

The owner signed [PM1](../verification/painted-map-162/laws/PM1.md) on 2026-12-27 ([comment](https://github.com/TrainerX493/BDRPG/pull/356#issuecomment-8134960319)). It carries HS1 over to whole painted maps, with a Step or Ramp finish between any two tiles and ramps that turn and cross. In a Bend model, three laws hold for any tile heights, walls, finishes, Smooth uphill choices, tile size and body narrower than a tile. The player always stands on the highest floor under them, at a tile's center or on the way between two joined tiles. The way between two joined tiles is always open, whatever is painted. One lift is never more than 0.7 and a share of 0.7 more, as large as the body's share of a tile's width. That is 2,187.5 mm at the default sizes, higher than the player. All three laws are proved. None of them says anything about the game's own check for contact. The [package](../verification/painted-map-162/README.md) lists its checks, and which faults they catch and miss. The normal suite pins its files and compares the game with the model's answers on 303 generated maps, 61 of them also with doors. That is a sample, not a proof about the Rust code. Stacked floors, doors (see [PD1](#ways-through-doors-on-a-painted-map-pd1)), custom surfaces, portals, headroom, the thickness of walls beside a way and how a walk looks are left out.

## Ways through doors on a painted map (PD1)

The owner signed [PD1](../verification/painted-doors-162/laws/PD1.md) on 2026-12-30 ([comment](https://github.com/TrainerX493/BDRPG/pull/412#issuecomment-8227614796)). It adds doors to PM1's painted maps. A door's frame stands on the tile that it's painted on, and its opening counts from the higher of the two tiles that it joins. In a Bend model, three laws hold for any map, any number of doors, any heights of doorways and frames, and any sizes at which a body and a wall, neither without a width, fit on one tile. The second also asks for a player with a height. The third asks for a narrower body, up to 900 mm at the default tile and wall. A way is open exactly when its two tiles are joined and the player fits through each door on it, however high ramps and lifts take the feet inside the frame. If neither tile has a ramp, it's open exactly when they are joined, the body is no wider than each doorway, and the player is no taller than it or the door has no bar. (A frame without a height counts as no frame. The game has none.) And only ramps that lead up beside the way can shut a door, by lifting the player at most an eighth of how far they climb at the default sizes. So they don't shut a default door unless they climb more than 1.28. All three laws are proved, with PM1's proof. None of them says anything about the game's own check for contact, or about how a door looks. The [package](../verification/painted-doors-162/README.md) lists its checks, and which faults they catch and miss. The normal suite pins its files and compares the game with the model's answers on 347 maps. That is a sample, not a proof about the Rust code. Stacked floors, custom surfaces, portals, headroom under other floors and doors where nothing is joined are left out.

## Never replace unseen work

The owner signed [UW1](../verification/unseen-work-163/laws/UW1.md) on 2026-12-24 ([comment](https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8048800245)). In a Bend model of any number of editors that save at once, crash and share the disk with other programs, two laws hold after every history. No editor ever replaces a version of a project that its user hasn't opened, saved or agreed to replace, except one that another program writes in the instant after the last look. Nor does an editor take a path away from its folder or a kept copy out of one, or open, change or save a project by itself. And if no save is under way and the place still holds what the button is to replace, a save that nothing gets in the way of ends with the user's work in the file, or an empty project after New. The [package](../verification/unseen-work-163/README.md) lists its checks, its assumptions about the system, and 38 wrong ways of saving for which a law or a supporting result is false. The normal suite pins its files and compares the real save functions with the model on 13,942 histories, on real folders. Other tests make single steps of a real save fail. The proof itself says nothing about the Rust code, disk faults, power loss, macOS or Windows.

## Every map keeps its own work (MH1)

The owner signed [MH1](../verification/map-work-161/laws/MH1.md) on 2026-12-29 ([comment](https://github.com/TrainerX493/BDRPG/pull/387#issuecomment-8202274461)). In a Bend model of a project with any number of maps, one law holds after every list of steps. A project opens as it is. Only the map on the screen can change. A change of any kind makes it what the tool drew, as one step for Undo, which keeps 50. A refused or an equal change does nothing. A drag changes the map only when it is let go. Yes does what the question said while that map is open and unchanged, and nothing when it holds something else by then. Undo and Redo bring back exactly what was there. The law takes what a tool draws as given. It leaves out adding, renaming and deleting maps, and the numbers of floors, sides and portals. The [package](../verification/map-work-161/README.md) lists its checks, and 48 broken models for which the law is false. The normal suite pins its files and compares the editor's `Session` with the model's answers on 24 generated histories of mixed edits on three maps, [without some kinds](../verification/map-work-161/README.md#the-model-and-the-real-code) such as Floor's "Finish only" (#389). That is a sample, not a proof about the Rust code.

## A number is never given twice (ID1)

The owner signed [ID1](../verification/given-numbers-161/laws/ID1.md) on 2026-12-30 ([comment](https://github.com/TrainerX493/BDRPG/pull/403#issuecomment-8209624406)). It is three laws about a Bend model of how the editor numbers floors, sides, portals, Custom Surfaces and anchors. All three are proved, for every list of changes, Undo, Redo and saving and opening again. No two things are ever on the map with the same number, together or one after the other. A change that only adds new things of one kind, with the next free numbers, goes through, however many there are, and leaves what was there. And a thing is on the map only with a number that a change asked for, no more often than a change asked for it. That is an upper limit: a thing that gets lost doesn't go against it. What was done since the last save never happened, for the laws, when a project is closed without saving. The [package](../verification/given-numbers-161/README.md) lists its checks, and 33 broken models for which a law is false. The normal suite pins its files and compares the real code with the model's answers on 36 generated histories, 20 with the editor's `Session` and 16 that ask `Project::edit_map` for all five kinds and for wrong numbers. [Some edits](../verification/given-numbers-161/README.md#the-model-and-the-real-code), such as Floor's "Finish only" (#389), aren't in them. That is a sample, not a proof about the Rust code.

## Nothing gets lost (NL1, not signed yet)

[NL1](../verification/nothing-lost-161/laws/NL1.md) is four laws about a Bend model of what the map editor does to one map. All four are proved, for every map and every list of requests to a tool, Undo, Redo and saving and opening again. The owner hasn't signed them. Only an Erase, by any tool, takes something off the map: what was picked, and what needs something that isn't there any more. Every other thing is still there as it was, or changed in the one way that the request asked for. What was picked is gone. When the project file is in order, nothing on the map ever lacks what it needs, no two floors are in one place, and no two sides on one line. Undo, 50 steps back, Redo and opening bring back exactly what was there. The laws go by numbers, so they need ID1 beside them. They take as given which cells and sides a brush, a fill or a selection covers, and they don't say that a tool does everything that it was asked for. The [package](../verification/nothing-lost-161/README.md) lists its checks, and 44 broken models for which a law is false. The normal suite pins its files and compares the editor's `Session` with the model's answers on 16 generated histories. There the cells and sides come from the pointer and the brush, before the `Session` is asked. [Some steps](../verification/nothing-lost-161/README.md#the-model-and-the-real-code) aren't in them. That is a sample, not a proof about the Rust code.

## Without the unsaved mark, everything is saved

The owner signed [SM1](../verification/saved-mark-163/laws/SM1.md) on 2026-12-31 ([comment](https://github.com/TrainerX493/BDRPG/pull/430#issuecomment-8239403473)): two laws about a Bend model of how the editor knows when to show its unsaved mark. Both are proved, for every history of changes, Undo and Redo, new, renamed and deleted maps, and saves that work or fail, also into other folders. When there is no mark, the project's file has everything in the project: the maps with their names, what is on them, and which numbers were used. And when everything is as it was at the last save that worked, there is no mark, unless a map was renamed since. What a tool draws and what Undo brings back is taken as given. The [package](../verification/saved-mark-163/README.md) lists its checks, and 36 wrong editors for which a law is false. The normal suite pins its files and compares the editor's `Session` with the model's answers on 80 generated histories, on real folders: the mark, the folder, what a fresh reader finds in the file, and the whole project after every move. That is a sample, not a proof about the Rust code. The dialogs and the bar aren't part of it.

## Ordinary Wall Height history

The [#161 component](../verification/ordinary-history-161/README.md) equates two pure per-map history models for every finite admitted episode: known Open and already-bound, current-active Wall Height, Undo and Redo. It compares complete ordered before/invocation/result/after observations including retained frames and peer maps. Invalid, valid unchanged and exhausted commands are included. A changed edit branches only the target and evicts the oldest past frame only when the 50-step Undo budget is full.

The [independent normal and direct BendTT verdicts](reviews/I161-ordinary-history-proof.md) accepted the exact proof. The direct kernel rejected a separate copy with only the final proof term changed to reflexivity. Default verification checks package bytes only; kernel replay is opt-in. The separate 19-row Rust sample compares public readback, not private Rust history or the whole editor. This component excludes Inspect, authorization and native input, persistence, and unrelated authored state. Frame IDs and revisions are compared separately but share a fresh mint ordinal. It does not close #161 or claim a signature.

Since 2026-12-25 the models of this law, of [R2](../verification/typed-height-history-r2/README.md) and of [#196](../verification/mixed-history-161/README.md) [answer 2,524 generated histories](../verification/production-161/README.md), and the normal suite compares the game's `Session` with them. After every step it compares every map, its revision, and how many steps Undo and Redo have. What those steps hold is compared at the end of each history. That is a sample, not a proof about the Rust code.

## Wall Height Apply confirmation

The [B3 command proof](../verification/wall-height-160/README.md) ([#195 sign-off](https://github.com/TrainerX493/BDRPG/pull/195#issuecomment-7827554028)) covers one structural confirmation episode given an authoritative snapshot, an issued ledger assumed complete, and fair logical settlement. For a current, delivered and eligible confirmation, a different height commits once on its bound map and then reports `Changed`; an equal height reports `NoChange` without an edit. The relation checks refusal and non-current outcomes, effect order, capped Undo and Redo. A new revision is fresh relative to the supplied ledger, not a guarantee that the production ledger is complete. B3's `Changed` sets its own abstract `Unsaved`, distinct from U2's content-based `Saved` model.

The [U2 v3 UI bridge proof](../verification/wall-height-ui-u2/README.md) ([#203 sign-off](https://github.com/TrainerX493/BDRPG/pull/203#issuecomment-7832620580)) starts with one ordinary, stable decision after text interpretation. An allowed, valid equal-height draft renders Apply disabled and sends no command, so it is not B3's delivered `NoChange`. In a disallowed context the widget may be omitted. A ready, chosen change hands off once to the bound map, publishes once and then reports `Changed`. The model compares the full frame, including peers, history, revisions and allocations. A changed height may restore the modeled `Saved` status if the full dungeon matches its saved baseline and no other project dirtiness remains.

The [R2 shared history proof](../verification/typed-height-history-r2/README.md) ([#216 sign-off](https://github.com/TrainerX493/BDRPG/pull/216#issuecomment-7845988676), [source Verify on master](https://github.com/TrainerX493/BDRPG/actions/runs/50335592827)) establishes equal, complete ordered observations in two Bend models for every admitted finite sequence from a fresh map roster: opening a known map and making already-delivered valid Wall Height, Undo, or Redo requests on the current map. The comparison includes map-qualified revision identity, ordered history through the 50-step Undo cap and a new branch, and peer readbacks. R2 does not cover Apply enablement, `Saved`, or production Rust behavior.

The [B3 review](reviews/I160-wall-height-apply-proof.md) and [U2 review](https://github.com/TrainerX493/BDRPG/pull/203#issuecomment-7832398004) record independent pinned Bend and BendTT verdicts and rejection of deliberately invalid proof bodies. The default proof-source gates check package inventory and bytes; they do not replay proofs. Neither the proof verdicts nor the source gates demonstrate Rust correspondence.

Separately, the [Rust button definition](https://github.com/TrainerX493/BDRPG/blob/910936460a51d194a8cf1108bee6488c4b5063ac/desktop/src/dialogs/wall_height.rs#L61-L72) requires a valid, different height. The [native positive receipt](https://github.com/TrainerX493/BDRPG/issues/160#issuecomment-7816144740) records one ordinary Apply on editor revision `73366a89`: the target changed from 3,000 mm at R0 to 3,750 mm at R1, the control height stayed at 3,000 mm, and the disposable file was unchanged. The [accepted external report](https://github.com/TrainerX493/BDRPG/issues/160#issuecomment-7828822724) at `2ff50f3` supplies separate, bounded positive and rejection observations. It was not independently reproduced here.

A separate [typed Saved/peer/history check](reviews/I160-TYPED-SAVED-BASELINE.md) samples the public Rust state below the editor handoff: a Changed edit can restore the full saved dungeon, yielding Saved with a clean peer but Unsaved with a dirty peer. The trace also checks public Undo/Redo and revision readbacks. It does not observe handoff or publication order.

[#210](reviews/I160-I161-TYPED-CORRESPONDENCE-FEASIBILITY.md) assessed typed calls below the editor handoff. The [#160 pilot](reviews/I160-PILOT-CLOSE-OUT.md) also found, in the running editor, that a successful Apply commits the change before the dialog first disappears. This finite comparison does not prove Rust refinement. The [follow-up](https://github.com/TrainerX493/BDRPG/issues/220) must establish that each valid Apply reaches the intended map once and publishes once before reporting success. It must also check history, allocation and `Saved` state across supported input histories.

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
