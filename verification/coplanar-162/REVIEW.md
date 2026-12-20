# BDRPG #162: two flat-floor law statements for approval

[Issue #162](https://github.com/TrainerX493/BDRPG/issues/162) · R7 · December 17, 2026

**This would approve work on proofs of two exact model statements. It is not a signature, merge approval, or claim that the editor already satisfies them.**

1. **162.S, full-footprint support.** For two adjacent full tiles at the same height, the finite checker must agree with the independent rule for the entire square footprint at every rational point along each offered segment. Touching a support edge is allowed. Hanging over the edge or lifting off the support plane is not. Each floor’s center and boundaries are derived from its authored coordinates, not from whatever the checker returns.
2. **162.C, straight ordered route.** A canonical route must follow the straight segment between the named tile centers, in order. It can add points or repeat a point, but it cannot detour or backtrack. A route with the right geometry but the wrong tile, map, world or snapshot identity must be rejected.

**Why these are worth proving.** The first rule cannot pass just because the center of the body is on a tile. The second distinguishes supported geometry from a valid route. The statements distinguish touching the edge from overhang, supported detours from the correct route, and correctly addressed routes from identical geometry with incorrect addresses. Arithmetic and identity comparisons have independent meaning requirements.

**Where the claims stop.** This first proof is for a pure exact-rational model of ordinary full coplanar tiles. It does not verify Rust, the real-number continuum bridge, file or number encoding, stairs, ramps, custom floors, collision clearance, doors or permissions. Checks of the actual Rust editor remain separate. If eligible Rust behavior disagrees with the requirement, we fix the code or its observation adapter instead of weakening the law.

**What was checked.** An independent reviewer checked the statements, domain, definitions, and proposed positive and negative cases. Both frozen sources passed Bend’s type and import checks. No theorem was proved, no formal witness was executed, and no law was signed.

## Exact bytes for approval

| Item | SHA-256 |
|---|---|
| 162.S · coplanar_support_law.bend | `47b56ff249006156ae47fccb45ff962328c91ca40c6b522c33863f07f713ff02` |
| 162.C · coplanar_canonical_law.bend | `048ea88d8e6116864a31443d8e1c40d7f21143e7dda253aa2f02ecc29ea3f2e9` |
| Reviewed R7 revision inventory | `38f411924812f5b72a691a923ff34eee99126796aaa39fd999d5324418858df2` |

The exact package contains both statements and all nine other package sources they import. Its `APPROVAL-MANIFEST.sha256` pins them, this review text, and its toolchain lock. `TOOLCHAIN.sha256` identifies the pinned Bend 2.0.40 and Lean 4.34.0 files, including Base, the BendTT source and compiler binaries. Base’s packaged support fragments are listed for drift detection; these statements do not invoke their effects. The repository’s existing checker trust assumptions still apply. Any change to the approved statement or its pinned inputs requires renewed review and approval.
