# Formal verification and Rust/Bend feasibility

Status on 2026-12-06: Bend 2 and its proven kernel accept all five deletion laws in [PROOF.bend](../verification/PROOF.bend). The laws describe a standalone reference model. They say nothing yet about the Rust kernel.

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

Each law holds by computation on a two-case abstraction of IDs: every proof is `{==}` after at most one case split, so the verdict confirms that the model's case table says what the laws say. Its real content is the `Deleted`/`Kept` partition, whose mapping to concrete IDs is #3.

Negative controls show each verdict depends on the model for the stated law; the law text itself is protected only by review, since a weakened statement still checks. Five model mutations each falsify one law, and the verdict fails at that law. A `?TODO` proof and a law without a proof both fail. The kernel alone rejects a translation whose `node_after` keeps the deleted node. Base already declares a `Focus` constructor, so the owner chose new names for the model's constructors: `Focus` became `Deleted` and `Other` became `Kept`. No law changed otherwise. [Verdict log](reviews/evidence/2026-12-06-bend2-verdict/verdict.log) · [controls](reviews/evidence/2026-12-06-bend2-verdict/controls.log) · [before the rename](reviews/evidence/2026-12-06-bend2-verdict/before-rename.log) · [kernel translation](reviews/evidence/2026-12-06-bend2-verdict/PROOF.bendtt)

### Trust

Bend has no separate trust report. `--verdict` prints ALL PROOFS CHECK only when both checkers accept every definition outside Base and none relies on `@unsafe` or foreign code.

- The source imports only Base and has no `@unsafe` definition, foreign effect or `?` placeholder. Bend has no axiom or postulate form. A law without a proof counts as an open TODO and fails.
- The kernel translation holds 13 definitions: the model, the five laws, and Base's `Bool` and `Nat`. Each has a body. Its law types match the statements above.
- The verdict trusts the front end's translation, which has no proof, the kernel source (including its `.bendtt` parser, whose `partial def`s no Lean theorem covers), Lean 4.34.0 and the C compiler behind `leanc`. The `bend` front end is the published release binary, checked only by its asset digest, not rebuilt from the commit. The kernel source contains no `sorry`, `axiom` or `admit`, and Lean accepted every proof in it while building. This verdict does not audit what the kernel's theorems state.

[PROOF.bend](../verification/PROOF.bend) models membership of a node or directed link after deleting a distinguished ID. `Deleted` denotes equality with the selected ID. `Kept{n}` retains the identity of another node. Mapping concrete IDs to this partition is a separate correspondence obligation (#3).

The Rust test `deletion_matches_membership_model_for_three_ids_and_both_link_states` checks 54 input combinations, including self-links and absent links, using real erase commands. This is bounded test evidence. The [portable passage cases](../verification/passage-cases.json) independently exercise the Rust/Wasm ABI on ordinary, stepped, blocked, malformed and ambiguous input.

| Integration alternative | Next experiment | Current evidence |
|---|---|---|
| Reference model and differential tests | Run the deletion membership cases through both implementations, compare keyed results and record normalized ID mapping | Rust half exercised. Bend half pending. |
| Bend subprocess | Run the same cases with structured input/output, test nonzero exits, repeatability and wall time | `bend` runs on the host. No case data exchanged yet. |
| Native compiled integration | Compile the same pure model, inspect its supported calling convention, then call and compare the fixture through Rust | `bend -o` emits C, JavaScript or a native binary. None built or called from Rust yet. |

Next, execute the shared cases through the Bend model and record disagreements and timings before selecting integration. The checked reference model still needs a correspondence argument for Rust.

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
