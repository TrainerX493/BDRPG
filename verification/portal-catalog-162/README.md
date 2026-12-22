# Unsigned fixed two-live-Portal catalog regression (#162)

These are six checked finite pure-model regression roots, not an
owner-locked law or new Rust/Preview test. They retain the
signed PW1 files byte-for-byte. PW1-H and PW1-M quantify one stored directed
Portal in their snapshot; its archived alias witness is **absent**. The
signed R3 neighboring table does not store a typed Portal. The earlier
signed plan proofs preserve multiple source/destination Portal records but
their graph-level data does not provide PW1's full TransitionId lookup
and settlement over two simultaneously present rows.

The new supplied catalog holds exactly two typed Portal records simultaneously.
The reusable lookup tries the first row using unchanged PW1 `portal_at`,
which uses its full 64-bit `same_transition`. Only on None does it try the
other row with that same operation. It returns the actual first matching
complete row. The new follow function supplies the actual lookup result,
the exact requested typed Transition key, and the independent starting
state to unchanged PW1 `settle`. No selected row, successful step,
or result-state equality is a premise.

The six independent fixed statements use these literal supplied rows:

| Typed Transition ID | Source | Destination | Travel |
| --- | --- | --- | --- |
| 19 | Tile 23 | Tile 7 | Portal |
| 4294967315 = 2^32 + 19 | Tile 23 | Tile 61 | Portal |

The third requested Transition ID is 8589934611 (= 2*2^32 + 19), absent
from both rows. All three share low 32 bits of 19. The authored rows,
keys and expected outcome use the unchanged fixed-word constructors
from PW1 witnesses: the second and absent words set bit 32 or 33,
respectively, alongside the low bits of 19. Tile IDs use the separate
PW1/R3 TileId word type.

| Actual catalog order | Ask 19 from A | Ask 4294967315 from A | Ask 8589934611 from A |
| --- | --- | --- | --- |
| low row, high row | complete low-key Portal row, Landed Tile 7 | complete high-key Portal row, Landed Tile 61 | exact missing key, MissingLink retaining Tile 23 |
| high row, low row | complete low-key Portal row, Landed Tile 7 | complete high-key Portal row, Landed Tile 61 | exact missing key, MissingLink retaining Tile 23 |

Each of the six calls starts independently at Tile 23 on the same
supplied two-row contents. Expectations state literal typed keys, both
endpoints, travel and resulting state; they do not extract the expected
row or state from the subject's output. The missing Step contains its exact
typed requested key and retained State, and no selected row. There is no
third action following either positive movement. The Rust
`tests/portal_link_identity.rs` independently exercises two live links
with the same two representative IDs and destinations on a compiled map;
its separate absent test uses only one stored link. This declaration does
not extend that Rust test or establish Rust correspondence.

Limits: this is a supplied two-entry logical catalog, no map compiler or
geometric admission, duplicate full-key policy, arbitrary-length catalog,
arbitrary order beyond these two permutations, physics/standing/clearance,
persistence, presentation, editor or Rust correspondence. It makes no claim
that the pure model chooses an actual editor/runtime winner. No signed PW1
or R3 declaration/definition changes, no claim that #162 is complete.

The [declaration source manifest](DECLARATION-SOURCES.sha256) names the
complete project import closure of these three files, excluding external
Base, which remains the current separately pinned Bend toolchain's Base.
New replay work uses the existing
[2.0.41/Lean 4.34.0 toolchain](../toolchains/bend-2.0.41/README.md).
The [proof source manifest](PROOF-SOURCES.sha256) extends that exact
closure with the six complete bodies in [proof.bend](proof.bend). Each
body is a closed reflexivity obligation reducing the actual lookup and
the unchanged settlement to the independently specified full Step.

## Author and independent replay

Both runs checked the same nine project source files using pinned
Bend 2.0.41 and Lean 4.34.0, separately passing frontend formation,
actual mathematical verdict, stock emission/inventory, and direct
BendTT. The emitted books match byte-for-byte: 103,019 bytes,
177 unique definitions with all six named complete Type/body roots,
SHA-256 `4b46aa5369f8f043028dbd8de685a4a5e402209f14218be63b42f0bc345c6669`.
Both actual mathematical paths printed `ALL PROOFS CHECK`. The
[replay receipts](REPLAY-RECEIPTS.json) record precise source,
toolchain, checker, body and result digests plus the independently
matched output hashes. The tested source tree predates the
documentation-only delivery; exact proof inputs are unchanged.

Two separate disposable model controls were independently exercised:
omitting lookup of the second stored record incorrectly returned the
exact high-ID MissingLink and retained Tile 23; ignoring only the two
differentiating high bits in comparison selected the wrong complete
low-ID row and committed Tile 7. Both independently rejected the
intended `low_first_ask_high` equality against the proper full high-ID
row and committed Tile 61 (frontend rc1; not parsing/setup/timeout).
Both scope scripts verified the intended rejection and exited zero,
with no OOM. Because the checker stopped at that first failing root,
no later mutant-root rejection is claimed. No direct invalid
proof-body control is claimed. Stock inputs and signed files were
unchanged; modified subjects and raw books/logs are not shipped.

These checks establish exactly the six finite roots. They are not
a new signed law or a proof of general map, geometry, movement,
persistence, editor or Rust correspondence. The earlier [signed PW1
scope](../portal-walk-162/laws/SPEC.md) and [two-live-link Rust
regression](../../tests/portal_link_identity.rs) remain separate.
Ordinary Verify is unchanged; this package does not add a source
gate or replay BendTT in CI. See the [review evidence
summary](../../docs/reviews/I162-TWO-LIVE-PORTAL-CATALOG.md).
