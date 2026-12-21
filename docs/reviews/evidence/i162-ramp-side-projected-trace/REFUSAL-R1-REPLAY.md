# Wrong full destination: one actual-run refusal (R1)

This is separate supporting evidence for the unsigned RS-S1 candidate.
It is not a second candidate law or a control that changes an otherwise
valid proof. The unchanged authored scene has the same four rows, and
the actual Neighbor request keeps full source ID 27. The independent
destination word is 0x800000000000003d: all lower 63 bits match the
authored landing ID 61, and only bit 63 differs. None of the four
authored rows has that high bit set.

The R1 statement compares the full result of the actual model run to
`Refused`, not merely a projected result or a stand-alone guard.
An independent Bend 2.0.41 verdict using the pinned BendTT kernel
reported `ALL PROOFS CHECK` (exit 0, 329.040 ms) for this exact
supporting check. The terminal evidence SHA-256 is `0f1e5ad69fafc4b076cc421a2ed23ac5918885c509f4e432e12297eec3b11b71`.
This covers one input and does not assert refusal for all incorrect IDs,
numeric coordinates or physical support, or correspondence to Rust.

## Reconstruct the exact eight-path proof input

1. Create a new isolated scratch root. From the reviewed project source,
   copy the seven `verification/` paths in
   [REFUSAL-R1-SOURCES.sha256](REFUSAL-R1-SOURCES.sha256), keeping each
   relative path exactly as listed. The repository retains the original
   copies of these dependencies; this evidence directory does not
   duplicate or modify them.
2. Copy the exact bytes of [REFUSAL-R1.bend.txt](REFUSAL-R1.bend.txt) into
   that root as `checks/ramp-side-162-wrong-full-destination-refuses.bend`.
   Preserve the final LF and do not rewrite imports.
3. From that scratch root, verify all eight paths against the manifest
   with SHA-256 before any replay. The exact R1 entry SHA-256 is
   `d0fccb3c4216500a40261812259e78ddf8e1762688a75a945cc8c49230f9212f`; the exact relative-source manifest SHA-256 is
   `5ffe10f31bc2ab6ce7fab1a4d1820d7bdb4939e0d337718d2691a6648a2ed6d7`.
4. The target for an ordinary separate verdict replay is only this
   `checks/` entry, with the
   [pinned offline Bend 2.0.41/BendTT setup](../../../../verification/toolchains/bend-2.0.41/README.md).
   Its external Base source is pinned by the
   [unsigned semantic candidate](RS-S1-SEMANTIC-CANDIDATE.tsv); use
   the normal project isolation and serialized proof-check guidance.

The check remains outside the main 15-file ramp proof directory. The
normal source Verify step does not replay R1 or grant a law sign-off.
