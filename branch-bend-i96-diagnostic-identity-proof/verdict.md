# Diagnostic identity · #96

On fd94d497ced5a3483f9fd1318c650a6da0ca54f8, the declaration has one unsolved obligation. The checker uses the same approved declaration and definitions byte for byte, then loads the separate proof at bff18ec8c7d0752aca921c840a58dcf8466c734c.

[Approval record](https://github.com/TrainerX493/BDRPG/issues/96#issuecomment-7711510531) · [Replay contract](https://github.com/TrainerX493/BDRPG/blob/bff18ec8c7d0752aca921c840a58dcf8466c734c/verification/diagnostic-identity/proof.json)

```text
identity approved inputs and proof sources match d310f980e24142da2e935eec9b15026c2883a0c890784c7ea833e29ac59d37ee
Lean: 0 Lean (version 4.34.0,
Declaration alone: 1 1 TODO found
Proof: 0 ALL PROOFS CHECK
Translation: 0
211 definitions; translation SHA-256 c8494f7875becd4da398838e1d0438920dc0cc479fdaba311f541d584bda4e96
identity__law_3a_diagnostic__identity : ∀x0 : (List -.Q2 -identity_3a_Entry) -> {(identity_3a_run x0) == (identity__spec_3a_exact x0) : (List -.Q2 -identity_3a_Observation)}
Direct kernel: 0 ALL PROOFS CHECK
Reflexivity rejected: 1 In identity__law_3a_diagnostic__identity:
proof_control rejected: 1 SOME PROOFS FAIL Location: order
model_control rejected: 1 SOME PROOFS FAIL Location: direction
Restored: 0 ALL PROOFS CHECK
```

The verdict concerns equality inside Bend. It does not verify the Rust implementation or evaluator.
