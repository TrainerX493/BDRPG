# PR #470 — current boundary hover (#469)

| Round / exact reviewed source | Verdict | Independent report |
|---|---|---|
| R1 / local prepared patch | CHANGES REQUIRED (source) | [R1/R1b](https://github.com/TrainerX493/BDRPG/pull/470#issuecomment-8299175484) |
| R1b / 659fdb1b | PASS source; actual pending | [R1/R1b](https://github.com/TrainerX493/BDRPG/pull/470#issuecomment-8299175484) |
| R1c / 980943a3 | PASS source | [lint-only reinspection](https://github.com/TrainerX493/BDRPG/pull/470#issuecomment-8299271704) |
| Exact actual merge trial ccb7d91c | PASS | [final independent review](https://github.com/TrainerX493/BDRPG/pull/470#issuecomment-8301022179) |

R1 fixed unavailable/mismatched compiled-row hint suppression, the explicit Door highest-joined-floor or painted-base fallback and routed Pointer/Move suppression. R1c only applied pinned Clippy’s equivalent unsigned `is_multiple_of` expression; tests unchanged. No open code findings. Exact review/evidence records are pinned in [evidence/2027-01-02-i469-boundary-hover](evidence/2027-01-02-i469-boundary-hover/README.md).

All applicable actual clean/hosted gates, six intended-failure controls and four matched native pairs passed. Final stock passed last. Two interrupted original native attempts are explicitly separate/uncredited; independently passing traced retries established static behavior, not timing equivalence or the original signal cause. Owner-requested diagnostic evidence documents observed scope/host resource measures and limitations. No per-side height storage/editing or persistence/proof changes; #331 and #330 remain separate.

Executed product trial ccb7d91c3f0ee3a81c94c5ee85913decf72bcfcc tree 785b81376d6687632f0253d897b9dc5cee1cc862. Final review/evidence Markdown is documentation-only; final hosted requalification required. Stable checkpoint: `checkpoint/i469-boundary-hover` (tag after verified merge).
