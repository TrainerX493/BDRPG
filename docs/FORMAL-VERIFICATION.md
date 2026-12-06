# Formal verification and Rust/Bend feasibility

Status on 2026-12-02: a standalone Bend 2 deletion model and proof bodies exist. The checker was unavailable. The formal proof count is zero.

## Availability and experiment

The intended tool is the dependently typed Bend 2 from bendlang/bend. The original parallel Bend implementation is a different toolchain. The upstream workflow pairs laws with definitions and supports a checker verdict. [Bend 2 project](https://github.com/bendlang/bend) · [language and verifier guide](https://github.com/bendlang/bend/blob/main/guide/GUIDE.md)

On this x86_64 Linux host, neither `bend` nor `bend2` was found. `bend verification/PROOF.bend --verdict` exited 127 before checking any source. A source/toolchain fetch from GitHub could not resolve the hostname. Backend version, typechecking, runtime performance and Rust interoperability are unknown.

[PROOF.bend](../verification/PROOF.bend) models membership of a node or directed link after deleting a distinguished ID. Its five laws cover removal of the selected node, preservation of other nodes, absence of incoming and outgoing incident links, and preservation of other links. `Focus` denotes equality with the selected ID. `Other(n)` retains the identity of another node. Mapping concrete IDs to this partition is a separate correspondence obligation. No foreign definitions, assumed axioms or placeholder proof terms are supplied.

The Rust test `deletion_matches_membership_model_for_three_ids_and_both_link_states` checks 54 input combinations, including self-links and absent links, using real erase commands. This is bounded test evidence. The [portable passage cases](../verification/passage-cases.json) independently exercise the Rust/Wasm ABI on ordinary, stepped, blocked, malformed and ambiguous input.

| Integration alternative | Next experiment | Current evidence |
|---|---|---|
| Reference model and differential tests | Run the deletion membership cases through both implementations, compare keyed results and record normalized ID mapping | Rust half exercised. Bend half pending. |
| Bend subprocess | Run the same cases with structured input/output, test nonzero exits, repeatability and wall time | Invocation only reached executable lookup. |
| Native compiled integration | Compile the same pure model, inspect its supported calling convention, then call and compare the fixture through Rust | No backend or ABI verified. |

On a host with Bend 2, record the release/build and backend, run the verdict, check every law and inspect its trust report. Then execute the shared cases and record disagreements and timings before selecting integration. A checked reference model would still require a correspondence argument for Rust.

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
