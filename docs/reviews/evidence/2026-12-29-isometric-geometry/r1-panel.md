## R1 panel/UX source review — CHANGES REQUIRED

Reviewed exact head `fbfc846d2d5a31f4bc5355efeb257c113b4598b1`.

**M1 — Medium, deterministic regression-test failure.** At `desktop/src/preview/panel/tests/geometry.rs:436–439,453–456`, the narrow/short-dock assertions pass the accessible label `Isometric view` to `visible()`. That helper matches the literal rendered text galley, which is `Iso`. Use the accessible label for node bounds and `Iso` for visual visibility. This is a test defect, not an established production defect.

No other blocking source findings. Pinned egui and kittest APIs support the selected/disabled accessibility state and distinguish the exact labels. Existing pointer ownership, keyboard activation, camera Fit/reset, standard-cycle behavior, and model isolation are preserved by inspection.

Suggested narrow independent mutation controls:

| Strengthened test | Control |
|---|---|
| Narrow/short dock | Oversize only the Iso button |
| Interrupted pointer ownership | Bypass Iso’s held-press/release guard |
| Blocked ownership | Enable Iso despite the existing denial |
| Actual texture and keyboard Fit | Remove active-Iso no-op guard or suppress initial Iso Fit |
| Owner changes and refresh | Force Fit on same-map Iso invalidation, or suppress Iso map-switch Fit |

Native verification should still demonstrate actual keyboard traversal, all four window configurations, and empty/unsupported-map recovery. No builds, tests, native sessions, edits, or publication performed.

<details><summary>Fresh independent Max reviewer brief</summary>
Review exact panel/UI source, settled control for fixed Iso, keyboard/pressed-owner, narrow dock, lifecycle and user state preservation, tests/docs and independent intended-failure controls. Source only, no execution or writes.
</details>
