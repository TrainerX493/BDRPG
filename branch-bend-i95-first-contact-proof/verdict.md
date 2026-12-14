# First contact · #95

On 5f9f5ba336b61e53942af1d7ceed86a4ea2d59d6, the declaration has one unsolved obligation. The checker uses the same approved declaration and definitions byte for byte, then loads the separate proof at 77bf660d74382fcacbbf707896676eaa52ed7f84.

[Approval record](https://github.com/TrainerX493/BDRPG/issues/95#issuecomment-7711508809) · [Replay contract](https://github.com/TrainerX493/BDRPG/blob/77bf660d74382fcacbbf707896676eaa52ed7f84/verification/first-contact/proof.json)

```text
contact approved inputs and proof sources match f01e7e2220ac8d3710d14bf34af44730086f37f4ca7a805229887ed61f7363e2
Lean: 0 Lean (version 4.34.0,
Declaration alone: 1 1 TODO found
Proof: 0 ALL PROOFS CHECK
Translation: 0
242 definitions; translation SHA-256 0ecbf614639afa4873fcfb353f24d15184c7d5c25620acfc6c2c03fe53c1b969
contact__law_3a_first__contact__equivalence : ∀x0 : contact_3a_Body -> ∀x1 : (List -.Q2 -contact_3a_Solid) -> ∀x2 : contact_3a_Query -> {(contact_3a_first x0 x1 x2) == (contact__spec_3a_exact x0 x1 x2) : contact_3a_Answer}
Direct kernel: 0 ALL PROOFS CHECK
Reflexivity rejected: 1 In contact__law_3a_first__contact__equivalence:
proof_control rejected: 1 SOME PROOFS FAIL Location: shift
model_control rejected: 1 SOME PROOFS FAIL Location: level_pair
Restored: 0 ALL PROOFS CHECK
```

The verdict concerns equality inside Bend. It does not verify the Rust implementation or evaluator.
