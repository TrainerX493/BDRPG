# #162 ordinary Step-chain fixed model review

## Scope and verdict

**Independent Max scoped proof review: PASS.** The exact source review
and separate stock and intended-failure controls passed for the four
unsigned fixed regression roots. This is not a newly signed law or a
general correspondence theorem.

The proof composes the already checked #297 complete ordered ordinary
graphs through a strict lift of their OnFoot rows into the unchanged R3
typed consumer. Both original authored chains (0.0→0.3→1.0 and
0.0→0.7→1.0) admit two actual neighbor requests in each direction. The
end-to-end shortcut is missing in each direction of either chain; the
refusal records the requested key and retains the original current ID,
then the next ordinary neighbor request consumes that retained state.
The complete actor state in this model is the current typed TileId.
No selected link or successful transition is assumed. The signed
dependencies are unchanged.

## Exact independent evidence

- Tested base `f559bf6139a4161a3290274eb8ab98694f8ec2ba`; tested
  source tree `8e08efa362848cb75d1ed1477786c3c759e059b8`; tested source
  patch SHA-256 `9ffc11b0a5ae45efb6d8634a7931c2fbd0842dcbc9864ccad51d0347431fb3ca`.
- Bend 2.0.41 with pinned Base, Lean 4.34.0 and pinned compiled BendTT,
  exact eight-file declaration identity and nine-file proof closure.
- Author and independent frontend, actual verdict, separate stock
  emission and direct checker succeeded. The 569,285-byte stock books
  are identical (254 unique definitions; all four emitted Types and
  bodies identical). Stock SHA-256
  `67205aa9b9893f422e7af2e9d816f71fcf4de4680643f2625118169fc287ed8f`.
- Independent stale-origin control: exit 1 for `chain03_progress`,
  observing Landed 37 then WrongOrigin 11 instead of Landed 37 then
  Landed 92.
- Independent wrong-retained-current control: exit 1 for
  `chain03_skip_then_step`, preserving MissingLink (11→92 with
  current 11) but observing WrongOrigin 92 in place of Landed 37.
- Independent direct proof-body control: exit 1 at
  `statements_3a_chain03__progress` after replacing only its body with
  the accepted .7 progress body. The root Type and all other 253
  definition blocks remain byte-identical.
- All guarded scopes ended without OOM. No alternate tools or
  resource-budget changes were used.

All exact root, receipt, source delta and checker-output hashes are in
[REPLAY-RECEIPTS.json](../../verification/ordinary-step-chain-162/REPLAY-RECEIPTS.json);
the [package README](../../verification/ordinary-step-chain-162/README.md)
documents the bounded traces and optional pinned replay. Existing CI
source-pin checks remain unchanged; this unsigned package's two
manifests were checked separately, not by CI. The optional mathematical
replay is not added to CI.

## Limitations

This result proves only the fixed ordinary graph traces, not
continuous support or clearance, general collision or geometry,
Steps/Ramps physical motion, arbitrary graph paths, arbitrary ID
conversion, Rust refinement, editor/Preview behavior, or legacy
stair retirement. #162 stays open.
