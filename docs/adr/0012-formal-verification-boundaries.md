# Bend proofs and Rust implementation correspondence are distinct obligations

Rust implements the kernel, the editor and the runtime. Bend 2 (the dependently typed bendlang/bend, not the original parallel Bend) is a significant requirement for proving selected discrete structural laws against a separate reference model (Master §14). A verified Bend model does not by itself establish that the Rust code is correct. Correspondence needs differential tests, or stronger integration where that proves feasible. Every claim must say whether it rests on formal proof, runtime validation, numerical geometry testing, integration testing or an unverified assumption. Laws are never weakened to make checking easier.

## Consequences

Until a Bend 2 checker runs in the development environment, the proof count is zero, and Rust work continues on bounded tests (see [FORMAL-VERIFICATION.md](../FORMAL-VERIFICATION.md)).
