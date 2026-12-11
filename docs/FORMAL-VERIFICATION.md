# Formal verification and Rust/Bend feasibility

Status on 2026-12-07: Bend 2 and its proven kernel accept two deletion laws, reference integrity and exact effect, for every graph of the reference model in [LAWS.bend](../verification/LAWS.bend). On 10,000 seeded random graphs, the Rust kernel's `Erase` and the model's `erase` leave the same nodes and links ([Rust/Bend parity](#rustbend-parity)). That agreement is test evidence about those graphs, not a proof about the Rust kernel.

On 2026-12-11 (#51), Gate steps 2 and 3 ran on a second fixture: 65 cases of heading steps, elevation matching and directed connections. The fixture's expected answers, an independent Rust reference, the Rust kernel and a Bend model agree on every case ([Connection fixture](#connection-fixture)). That is evidence about those 65 cases. A bounded check also compares the kernel's continuation with the reference on every exit list of up to two headings. Nothing about the new model is proven yet, and its 18 candidate laws await the owner.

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
| Reference model and differential tests | The owner's decision on the [candidate connection laws](#candidate-laws) | 10,000 random graphs agree on deletion; 65 connection cases agree. |
| Bend subprocess | The same harness design for any later fixture | Repeatable, failures observable, 0.23–1.1 s per run depending on load. Inputs above about 30 KB overflow the JavaScript lane's stack, so the deletion harness sends batches. |
| Native compiled integration | Compile the same pure model, inspect its supported calling convention, then call and compare the fixture through Rust | `bend -o` emits C, JavaScript or a native binary. None built or called from Rust yet. |

Next: the owner decides which [candidate connection laws](#candidate-laws) to lock.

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
- **Erase.** `Erase(x)` removes floor `x` and keeps the transitions whose `from` and `to` both differ from `x`, as `erase` does. It also vacates the cell's boundaries, removes layout anchors, stair runs and the start; the model has none of these and the harness does not compare them.
- **Absent IDs.** Rust rejects erasing an absent node with `MissingNode` and keeps the map. For a well-formed graph and an absent ID, `erase` changes nothing, so the harness compares the unchanged map.
- **Derived links.** A compiled map also links adjacent floors and doors. The model does not cover them. The generator keeps floors apart, and the harness checks that the compiled revision holds no other links.

### Gate step 4 statement

- **Formal proof.** A and B hold for the model for every graph and every ID, and the meaning laws hold for the helpers. B fixes membership, not multiplicity; the random comparison and the kernel test check repeated links as multisets. None of this says anything about Rust.
- **Tested.** On 10,000 random graphs from two seeds, Rust's `Erase` and the model's `erase` leave the same nodes and links. The Rust test checks the first 1,000 graphs of seed 26 against `erase` restated in Rust as an exact multiset. This is empirical evidence about those inputs. Bend's answers come from its JavaScript runtime evaluating the model, a path the kernel verdict does not cover.
- **Trusted.** Bend's front end and runtime, the kernel, Lean and the C compiler above, the generator, the harness's parsing and comparison, and the correspondence argued under [Model and kernel](#model-and-kernel).
- **Not established.** That Rust's `Erase` satisfies A and B outside the generated shape: adjacent floors with their neighbor and door links, stair transitions, edit histories, maps above 6 floors or IDs above 4,999. That Rust's other edits preserve reference integrity. Nothing is checked exhaustively.

### Gate step 5 decision

The owner decided on 2026-12-06: deepen the deletion laws before any new fixture. #26 replaced the five case-table laws with the two above, locked in LAWS.bend and compared with the kernel on random graphs. Gate step 2's fixture followed in #51 ([Connection fixture](#connection-fixture)). Bend stays an opt-in subprocess check, outside `tools/verify.sh` and CI, and native compiled integration stays deferred.

## Connection fixture

Gate steps 2 and 3 for heading steps, elevation matching and directed connections (#51, 2026-12-11). The fixture's expected answers, the Rust reference, the kernel and Bend agree on all 65 cases, in 20 runs with identical output. [Parity log](reviews/evidence/2026-12-11-bend-connections/parity.log) · [controls](reviews/evidence/2026-12-11-bend-connections/controls.log)

```sh
cargo test --locked --offline --test connection_cases               # reference, kernel and the bounded check; part of tools/verify.sh
cargo run --locked --offline --example bend_connections -- 20       # RUNS; adds Bend. BEND=<path> picks another executable
bash docs/reviews/evidence/2026-12-11-bend-connections/controls.sh <scratch dir>
```

### Fixture

[connection-cases.txt](../verification/connection-cases.txt) holds one case per line, its expected answer after ` = `. Each label starts with its category: 22 heading cases (13 ordinary, 3 blocked, 4 ambiguous, 2 malformed) and 43 plan cases (20, 14, 3 and 6). Boundaries appear on all four sides. The test fails if a kind lacks a category.

- **Heading steps.** `H LABEL HEADING TURN MAX EXITS` turns HEADING, clockwise from north in 1/32 turns, by TURN signed ticks to get the requested heading, then chooses among EXITS. The answer `REQUESTED CHOSEN` gives `-` when nothing is chosen. The requested heading wins when it is an exit. Otherwise the choice is the one distinct exit within MAX ticks of it, the shorter way round, and there is none when no exit or two distinct exits qualify. A heading or exit of 32 or more is malformed.
- **Plans.** `M LABEL REACH FLOORS BOUNDARIES PORTALS` lists floors `id:x:z:level`, boundaries `node:side:face` (side `N`, `E`, `S` or `W`; face `wall`, `door` or `open`) and portals `from:to`. The answer lists every directed link `from>to:walk|door|portal`, or `-`.
  - Floor a links to floor b when b's column is a's north, east, south or west neighbour, their levels differ by at most REACH, and neither a's face toward b nor b's face toward a is a wall. That level test is the elevation matching. A door on either face makes the travel `door`.
  - A face lies on its floor's edge at that floor's level, so a level edge has one face and a step has two.
  - Each portal is one link in its own direction, never the reverse.
  - A repeated floor ID, two floors on one cell, a boundary or portal naming no floor, or two boundaries on one edge is malformed.
- Either kind answers `invalid` for a malformed case.

Three implementations answer each case:

- **Rust reference.** `reference` in [connection_cases.rs](../fixtures/connection_cases.rs) restates the rules above without kernel code.
- **Kernel.** `Heading::from_index`, `Heading::normalized` and `movement::continuation` answer heading cases. Plans run real `SetDimensions`, `Paint`, `SetBoundary` and `AddTransition` commands, then `compile().links()`. The kernel's `DuplicateNode`, `Occupied`, `MissingNode` and `EdgeOccupied` answer `invalid`; any other error fails the run.
- **Bend.** [connections.bend](../verification/connections.bend) is the model; [connection_parity.bend](../verification/connection_parity.bend) only parses and prints. `bend connections.bend --verdict` prints ALL PROOFS CHECK, which says only that both checkers accept its definitions: it holds no laws.

### Exchange

[bend_connections.rs](../examples/bend_connections.rs) writes the fixture's lines without their answers to one file, 3,197 bytes, and runs `bend verification/connection_parity.bend <file>` once per run. Bend prints `LABEL ANSWER` per case. The harness sorts link lists, so they compare as multisets, and requires all four answers to match. The fixture parser refuses any number Bend's `Nat.read` cannot read (above 2^48 − 1) or the kernel's types cannot hold (x and z in `i32`, level in `i16`, MAX in `u8`, REACH at most 399), so a line means the same on every side.

Every failure exits non-zero and names its cause, as the [deletion harness](#failure-behavior) does: no Bend executable, a non-zero Bend exit with its output, a malformed query (Bend exits 2), a malformed output line or answer, an unasked, repeated or missing label, output that differs between runs, and one `DISAGREE` line per case with all four answers. A model the checker rejects never runs.

### Determinism and cost

Twenty runs gave identical answers (SHA-256 `3fe0c1fe…`). Each Bend run took 0.43–0.99 s at a load average of 4.9–5.5 from other builds. One query alone took 503–688 ms and all 65 took 467–693 ms, so checking and startup dominate. Setup needs only the pinned `bend` binary; Lean serves only `--verdict`. The whole fixture fits one run, far below the JavaScript lane's 30 KB limit.

### Controls

[controls.sh](reviews/evidence/2026-12-11-bend-connections/controls.sh) mutates a copy of the crate. The unchanged copy passes, and each of 33 controls fails where it should. [controls.log](reviews/evidence/2026-12-11-bend-connections/controls.log) opens with the SHA-256 of every input.

| Mutation | Result |
|---|---|
| Rust reference: reach test strict, only a's own face checked, portals both ways, ambiguity ignored, no wrap past north, doors as walks, a south face on the north edge, two floors on one cell accepted | The test names the reference on the cases each breaks |
| Kernel: `within_step` drops the top of the reach, `continuation` ignores ambiguity, `compile` checks only its own face; the harness's kernel adapter swaps north and south | The test names the kernel; the continuation mutation also fails the bounded check |
| Fixture: one wrong expected answer | The test names the reference and the kernel; the harness reports `DISAGREE` |
| Fixture: a word where a number belongs | The parser names the line |
| Bend model: reach test strict, only a's own face checked, jumps both ways, ambiguity ignored, negative turns off by one, no wrap past north, edges ignore level, a south face on the north edge, two floors on one cell accepted | `DISAGREE` on the cases each breaks |
| Bend model with a linearity error | Bend refuses to run it: SOME PROOFS FAIL |
| Each exchange failure above, from a stand-in executable | Named, exit 1 |

### Model and kernel

- **Headings.** A model heading is a `Nat` below 32 and a turn is an unbounded integer; the kernel uses `Heading(u8)` and `i32` ticks, which the parser keeps in range.
- **Continuation.** The model and the reference state the choice directly, while the kernel scans the exits once. `kernel_continuation_matches_the_reference_on_every_short_exit_list` compares the kernel with the reference for every requested heading, every exit list of up to two headings and every MAX from 0 to 16: 575,008 cases, in about 0.6 s in a debug build. Longer lists are tested only on the fixture's few, and Bend only on the fixture.
- **Coordinates.** The model's integers are unbounded. The kernel's `i32` coordinates and `i16` levels are reached by the extreme-coordinate and extreme-level cases only.
- **Reach.** The harness sets `step_mm` to REACH × `elevation_mm` + `elevation_mm` / 2, which the kernel divides back to REACH.
- **Boundaries.** The kernel keys a boundary by its edge's ends and level. The model names the same edge by its north-west end, level and orientation. The harness gives each boundary its own ID, so a second one on an edge is `EdgeOccupied`.
- **Not compared.** Traversal and its geometric sweeps, stairs, layout surfaces, which door a link uses, and the generated exterior walls, which add no links.

### Gate step 4 statement

- **Formal proof.** None. The candidate laws below are unproven and unsigned.
- **Bounded checking.** The kernel's continuation equals the Rust reference's on every exit list of up to two headings, every requested heading and every MAX from 0 to 16. Bend is not part of this check.
- **Evaluated cases.** On the 65 hand-picked fixture cases, the expected answers, the reference, the kernel and the model agree. Bend's answers come from its JavaScript runtime.
- **Trusted.** Bend's front end and runtime, the fixture parser, the harness's comparison, and the correspondence above.
- **Not established.** Agreement on any other plan, or on longer exit lists; stairs, traversal and runtime permission; that the kernel or the model satisfies any candidate law.

### Candidate laws

[connection_laws_candidate.bend](../verification/connection_laws_candidate.bend) states 18 laws over every input of the model, for the owner's review. None is proven or signed, and `bend` reports 18 TODOs, so each statement is well-typed. LAWS.bend is unchanged.

Each law takes the helpers it names as given. The last column says what the law leaves open.

| Group | Laws | What they fix | Left open |
|---|---|---|---|
| Headings | `turn_range`, `turn_zero`, `turn_succ` | `turn` on every heading and turn: below 32, `h mod 32` at zero, one more mod 32 per tick. A full cycle and opposite-twice follow. | What `Int.succ` means |
| Continuation | `choose_requested`, `choose_sound`, `choose_unique`, `choose_ambiguous` | `choose` on every exit list: the requested exit if present, else the one distinct exit within the turn, else nothing | What `member` and `arc` mean. `arc` is 0 for any gap above 32, because `Nat.sub` stops at 0, so its meaning law must be limited to headings below 32. |
| Elevation | `dist_sym`, `dist_shift`, `dist_from_zero` | `dist` is the absolute difference | `Int.succ`; `matches` is read off its one-line definition |
| Neighbour links | `apart_unlinked`, `reach_blocks`, `wall_blocks`, `open_travel` | `step` on every pair of floors: no link unless the columns are neighbours, the levels match and neither face is a wall; then a door exactly when either face is a door | What `side_to`, `face_on`, `edge`, `edge_same`, `opposite`, `floor_at`, `is_wall`, `is_door`, `Int.same` and `Int.pred` mean |
| Bridge | `bridge` | On every plan, `connect`'s walk and door links are exactly `step` over every ordered pair of floors, counted with repeats | `count` and `pair_count` |
| Portals | `one_way` | Portal links are exactly the jumps, each in its own direction | `count`, `jump_count` and `Plan.jumps` |
| Derived | `reciprocal` | Every walk or door link has a reverse with the same travel | Nothing beyond the laws above, which imply it given the helpers |
| Integrity | `reference_integrity` | Every link of a valid plan joins two of its floors | What `valid`, `floors_ok`, `boundaries_ok`, `jumps_ok` and `has_id` mean. A `valid` that is always False would make this law hold vacuously, as #26's constant `wellformed` showed. |

Before a lock, as in #26, every helper in the last column needs a meaning law or the owner's reading. So do the candidate file's own helpers, `travel_same`, `travel_is`, `door_or_walk`, `is_portal`, `is_none` and `Plan.jumps`.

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
