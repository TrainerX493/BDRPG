# Bend 2.0.41 replay receipt index

Pre-placement evidence only. All listed hashes are SHA-256. The fresh
direct kernel was da51d56caf013a84caa49188b1f73027a176e1c5939b3176761c040fbf98e0fe
(Lean 4.34.0). Both successful CLI verdicts were followed by a direct
check of a separately emitted immutable book. The CLI-internal book was
not observed.

| Case | Separately emitted positive book |
| --- | --- |
| W500 | `6e2b42b2d2198c7c9968fda49c1980d8630397b80c7df6257ce55a289d508947` |
| W600 | `d49fa4c1b031a0b014795feadcf01989680e6e8565f9da295b1024b9d85e211b` |

| Case/check | Author capture | Independent capture |
| --- | --- | --- |
| W500 positive | `a5fba8ad607d2358b16b5fbc4a770d10cab50458e8d69bb027e86940da273106` | `789bc702287b71f17513e17c82f0ab834f38efc9130c8d0bdf08c25411b9ab0e` |
| W500 direct control | `3711f8bfc2a93ef28b39d39aa5559c5f522209d12d9615ed8e09469d0fbbcd48` | `afd241e417d7dbe891048188a45c406728b9eefc7cfd01574fe93d4d78e52e6b` |
| W600 positive | `07f92b60cb02aa6a76879c62069469defebbfd38058674583e8c15594520f386` | `79130f88498a296d22a2ae95750e983318cd7c29147bb7eb88e4cb1d5fea1d5a` |
| W600 direct control | `c93d901a52bec0c2b41c87ce91daca41ee39c01d7bffc3b01eca3d4e7cd0a447` | `f963bf0231adfa2567e2f9d205f003c52b358b9ad50092b8485f22b9feb76a8b` |

W500 substitutes the outbound-to-East proof for the required return to
West. W600 substitutes a Step equality for the required Halted Trace
equality. Both were rejected for the intended sole type mismatch at the
named theorem, with exit 1 and empty stderr; the full header inventory
and statement types remained unchanged. An initial W500 control gave the
intended rejection but failed its raw diagnostic assertion by eight bytes;
the reviewed correction fixed that assertion, not the proof or its control.

## Private scoped Git placement: passed

Exact immutable root tree `87c1b238688c2cac0f0a8f0f0ee20fd3ddb13409`
contains model subtree `0670b02daa7811ab1ff31d0736a179d8b4e74d33` at
`verification/wall-grazing-162/model` (67 regular Git blobs; W500 and W600
project to the respective 48- and 28-module inventories). Both fresh
`-o` emissions matched their independent Bend 2.0.41 books byte for byte
(W500: 437 definitions; W600: 295). Both books passed a direct check with
the exact existing kernel above. No kernel rebuild, separate CLI verdict,
or control replay was part of placement. The sealed placement capture is
`b183a3d1292faeb9376efa0dbb66f8cf8fd2567082283266bdf2e438fa26b0eb`.

This scoped model result is not full PR trial readback, which remains a
separate check. Ordinary hosted Verify is source-only for this package;
it does not run the proofs. The candidate is unsigned and this evidence
does not establish Rust editor behavior.
