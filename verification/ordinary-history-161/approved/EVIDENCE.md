# Evidence for this unsigned packet

**Executed and independently reviewed:** the R2 bridge used one authored
19-row plan and two byte-identical observations from fresh in-memory
Rust Sessions. The independent Bend public projection matched both.
The genuine trace distinguishes an unchanged B height from B’s
equal-door refusal without a state change, then restores B1, A2 and B2
at their original displayed revisions.

| R2 input | Observed result |
|---|---|
| Genuine captures | Exit 0, `PASS public-prefix-v1` |
| Only row 13’s recorded `HINV` changed to `H0` in a complete capture | Exit 1, `FAIL row=13 field=raw-result` |
| Final row alone omitted | Exit 2, `FAIL row=0 field=bad-trace` |

Those controls change the observation bytes, not the editor. The R2
bridge checks public state and raw typed returns for this fixture only.
It cannot see inactive revision labels, private history frames, or
native authorization. The private bridge and controls are not shipped.

**Not executed:** the proposed pure-law falsifiers are adversarial
readings, not case results. A changed valid height must defeat a
do-nothing subject. Same-height and equal-door requests must have
distinct replies even with identical armed histories. A branch on A
must not discard B’s future. A changed edit with 49 past frames and
one future must retain the oldest past frame. After a known Open(B),
an admitted Redo(B) on B’s empty future must not retarget A or report
that the target did not exist. None of these claims was evaluated or
proved for the two pure implementations.

**Proposed identity control, not run:** On A, take wall height
3000 → 3375 → 3000 mm, then Undo twice and Redo twice. The starting
and newest frames have the same height but distinct identities and
revisions. On a restored frame, change only the ID, or separately only
the revision, leaving heights, statuses and row order unchanged.
Either difference should fail exact agreement. This is not a control
for swapping a pair of numerically equal tokens.

The exact component had two independent Max source passes and passed
pinned front-end `--check-only` (exit 0, empty stderr).
This was a type/import check, not a proof verdict or model run.

## R2 evidence identities (SHA-256)

- Runner:
  `a779d9256169556b93a421b65d76452bdc5ba3cf2f7b4d5de7125d84143f8d00`
- Independent plan:
  `49b767bcaf70355e64a6724690693369d895efbce3c9915b3e1fc33264c55283`
- Genuine Rust observation (both captures):
  `c5d5fe91c3562fee34ca01f67a477d6ff4e1374a46883ab4f97f4a8d7d6e690f`
- R2 source manifest:
  `8f5c6e112476aee77606dcc63b4373d4bc61f334899959b05b348af1363c2ee8`
- R2 runtime receipt manifest:
  `4a440600df461b8afcd8156bb8f1a45566bc2a07f3b201260ad7f2576976d78a`

These digests identify prior evidence; those runtime inputs and tools
are not part of this packet’s pure statement imports.
