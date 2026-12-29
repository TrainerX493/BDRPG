## PASS — #395 / PR #396 independent native and supplemental-control evidence audit

**Findings:** 0 Critical, High, Medium or Low. No remaining acceptance blocker within this audit’s scope.

### Exact provenance

Reviewed product `e52c3371deedec2dffca69f5cc768fccb6a29781`, master `1202b69735161b305410baf28c04d9da60442207`, clean merge trial `0add997f07f086eebf72d0ffd2946f438157e9d7`.

Recomputed both release executable hashes. The prior verified baseline differs from current master only in 442 `docs/reviews/` paths. Eight build-input and five runtime-library hashes match.

### Native evidence

- **364/364 capture hashes and 22/22 named saved-model hashes verified**, without missing or extra captures across all 14 completed runs.
- All 12 matched fitted Front/Side/Top baseline–candidate crops are pixel-identical across both window sizes and scales.
- Independently measured connected geometry landmarks during zoom and pan. Zoom width factors were 1.15–1.31, with anchor residuals no greater than 2.46 physical pixels. Unclipped edges translated exactly −27/+19 pixels; clipped lower edges correctly truncate.
- Physical clipping evidence includes the gold door reaching 110 pixels along the right edge, teal Step reaching 26 pixels along the left edge, and ramp geometry reaching the top edge. Fit restores the exact fitted Top image.
- Original A Side/Top mouse-Fit, A/B keyboard-Fit and A/B cycle observations contained mistargeted calibration actions. Retain these, rather than crediting them. `recover-a` independently restores Side/Top using mouse Fit, Space and Enter; `recover-b` restores Top with focused Space. C/D keyboard and cycle captures restore exactly. The recovered map-switch sequence returns to identical fitted Hall geometry.
- Native paste wheel, held middle gesture and release leave both Geometry and map crops unchanged. Native edit/Undo/Redo changes and restores the expected images. Navigation-only saved bytes match the fixture exactly. Intentional paint followed by Undo leaves only the expected allocation high-water change, 81→82.
- Native wheel routing: the adjacent-seat attempt changed the list by 2,448 pixels without changing Geometry; this is not evidence of a single egui batch. The settled Geometry wheel changed Geometry by 14,987 pixels without changing the list. Ordinary foreign wheel subsequently changed 3,843 list pixels without changing Geometry.
- Exact project/session/reset and internal history, copy and actor invariants are supported by the independently executed workspace regressions, not inferred solely from screenshots.

### Supplemental held-divider control

The actual detached specimen patches and release test executable hashes match the retained artifacts:

| Specimen | Patch SHA-256 prefix | Executable SHA-256 prefix | Result |
|---|---|---|---|
| `heldclean` | `b606ba6d` | `b1fa4fd8` | PASS |
| `helddenied` | `05f4780a` | `82427325` | Intended behavioral failure |

The clean supplemental test covers paste and stale-image cases across both actual divider handles and both scales, with held motion followed by release and legitimate primary-resize recovery. The mutant adds only the premature `if !allowed { return; }` at `desktop/src/preview/panel/geometry.rs:354`; it fails the first paste/right-divider/scale-1 assertion at `desktop/src/preview/panel/tests/geometry.rs:1583`, recording `drag=Some(real divider handle)`. This independently demonstrates the denied-path protection; it does **not** establish separately failing mutations for the later stale-image cases because execution stopped at the first assertion. Retain the earlier same-frame surviving controls without crediting them as failures. The existing committed regression has its own intended-failure control.

### Final gate

Actual stock native paint, middle-pan and Ctrl-wheel smoke completed **last**, at 20:04:46 UTC, exit 0, `status=passed`, `step=4-zoom`, using the exact candidate release executable.

This was a read-only audit of existing source and independently executed receipts. I ran no builds, tests, native sessions or proofs and made no repository changes. The two physical owner-only checks remain separate under #28. No claim is made about complete P3, Bend, model or persistence verification.

<details><summary>Fresh Max reviewer brief</summary>
Audit exact candidate/base binary provenance, all raw native screenshots and model traces, fitted/zoom/pan/clip/keyboard/ownership evidence and calibrations, actual stock smoke, and supplemental held-divider clean and mutated specimens. No execution or changes.
</details>
