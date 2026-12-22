# #162 / #286 ordinary Step headroom: Rust correspondence

**Independent scoped source and runtime review: PASS.** The new
`ordinary_step_headroom_matches_fixed_bend_observations` test in
[the existing ordinary contact trace](../../src/navigation/flat_support_trace.rs)
compares the four fixed answers already checked in
[#311's integer model](../../verification/ordinary-step-headroom-162/README.md).
The [Bend checker results](I162-ORDINARY-STEP-HEADROOM.md) are unchanged.
Neither Rust run invoked Bend. This is finite shared-expected-result
correspondence, not a new law or proof of the production kernel.

## Authored mapping and observations

Use one model unit = 500 mm, two adjacent 2,000 mm cells, a 1,000 mm
wide and high body, and the 250 mm elevation increment. The authored
Tile Spaces 11 and 37 have stored heights 20 and 80 ticks (500 and
2,000 mm). The ordinary 1,500 mm rise is admitted by the default
1,750 mm link limit. The roof is custom Surface 7, subgrid rectangle
[3, 1] to [4, 3] at density four. Only its underside changes between
3,000 and 2,500 mm. There are no walls, generated walls, ramps or
legacy transitions in this authored fixture.

The independently specified ascent foot positions in millimetres are
(1000, 500, 1000), (1500, 500, 1000), (1500, 2000, 1000),
(3000, 2000, 1000), reversed for descent. The test compares the full
two-link graph and both planned routes before checking the actual
collision observations and the ordinary typed Preview results.

| #311 case | Low / high standing | Ascent | Descent |
| --- | --- | --- | --- |
| Exact head touch | Clear / Clear | Clear; commits 37 | Clear; commits 11 |
| One-unit overlap | Clear / Clear | Roof 7; leg 1, 1,000 mm (2/3 of leg); retains 11 | Roof 7; leg 0, 500 mm (1/3 of leg); retains 37 |

The test asserts the actual segment prefix: all three legs per clear
direction, two on blocked ascent and one on blocked descent. Rust
stops at its first blocked leg; there is no purported observation of
later unexecuted legs. The entry observations are the actual rounded
`f64` segment fractions for the independently specified integer-mm
distances and verified leg lengths. Both positive round trips and
blocked origins are checked through the existing typed Preview API.
The existing test-only trace admits the ordinary compiler's normal
candidate selection, including its full-scan fallback; the test does
not require a particular bucket traversal or establish indexed-only
correctness.

Rust compiles two distinct floor planes in addition to the custom
roof. Neither floor can obstruct these fixed routes: the low plane
is at or below the feet, and the high plane is touched only at the
edge during the lift and by the feet after the lift. The model roof
has one unit of vertical thickness and the Rust surface has zero
thickness. Every queried foot height is at most 2,000 mm, below both
roof undersides, so the upper roof face is irrelevant to these
observations. This is not a general plane/slab equivalence. The
complete raw solid list binds Rust slot 2 to the custom Surface 7,
which corresponds to the model's sole obstacle, tag 7 at rank 0.
The test does not equate the numeric Rust slot with model rank.

## Exact verification

- Tested base `94bec43d36a820d0350b43664aea9155e2a96576`; test-only
  head `d1d63f8b596dbd3776afcebdc4bbc682953a7c69`; source tree
  `c53eb9b5a45031d4ccae946516714484e57fea2d`.
- Canonical source diff SHA-256
  `806115e75c876735f71c8b74808b103c86dc13f0f46e1f6d1cf73034011557fc`
  (`git diff --binary --full-index --no-color --no-ext-diff BASE HEAD`).
  Test file SHA-256
  `290808254b7224baed5b5bee26f84c41fb2796566c5bc7be12f6cad0a09c5c04`.
  Standalone pinned formatting, whitespace and all four original
  #311 source-manifest digests passed.
- Rust/Cargo 1.100.1, offline, four jobs, 6 GiB/no-swap guarded scopes,
  fresh targets for separately compiled specimens. Both positive
  executions selected the same one library test, not separate tests
  per route:

```sh
cargo test --locked --offline -p bdrpg --lib \
    navigation::flat_support_trace::ordinary_step_headroom_matches_fixed_bend_observations -- --exact
```

| Execution | Observed outcome |
| --- | --- |
| Author cold stock | 1 passed, 41 filtered; 6.730 s and 717,574,144-byte peak. The wrapper returned 2 after the completed test due to a malformed receipt variable; Cargo's status was not captured. The test output itself reports PASS. |
| Author warm stock receipt | Same exact previously built target; 1 passed, 41 filtered; Cargo and scope rc0 (32 ms). No new cold compilation or independent review is claimed for this receipt. |
| Author isolated fixture control | Only the touch case's roof underside changed from 6 to 5 model units, with the clear expectation retained. Fresh build succeeded; 0 passed, 1 failed, 41 filtered, rc101 at the intended observed-prefix assertion for ascent (actual two legs, expected three); 6.672 s and 727,826,432-byte peak. |
| Independent fresh stock | Exact unchanged source, separately compiled; 1 passed, 41 filtered, rc0. |
| Independent isolated behavior control | Separately compiled 1 mm shift in the expanded lower roof face for the overlap case; rc101 at the intended `one-unit overlap` first-contact leg 1 assertion. Winner fraction was 0.6673333333333333 rather than 0.6666666666666666 with the same roof identity and slot. The reviewer did not reach the later public Preview return assertion on that failing run. |

The two controls reached named assertions rather than setup or compiler
failures. The first mirrors the model's fixture-lowering control;
the second challenges the measured entry rather than just which
obstacle wins. Neither control is shipped. The clean test source
did not change during author or independent verification.

| Sealed receipt / log | SHA-256 |
| --- | --- |
| Author consolidated neutral receipt | `aae5410be7a33a9f742a3b1baa7bce53b59183ca86242882666810fc785d69c5` |
| Author cold test log | `052d53773e5b6a2b5428cf5f5bd8653d35f14e8bf3ca6f0402660f40677f7a30` |
| Author warm test log | `3aff70c1c143ff61785cd40e16b3d6a687abf4ab6884623a2d53cf3fca6df1cd` |
| Author fixture-control diff | `9a8ea6321af1a4bfbad14f87bcfc5898cbcaa453bb30d26c4b4deb25001a818a` |
| Author fixture-control log | `554f4ee2e3124094fe556f481c47f7e97c6e24ce56fa5989c9f5e44d365be152` |
| Independent final manifest | `8e7d5b984124c032beace9dcbca07226cd74a7e41358d37671b7a5d4f9986484` |
| Independent stock log | `e18d2349b8a0084f4d3fa700ea9b5aae775bffaa1b370aeb344374a465366e72` |
| Independent behavior-control diff | `8b5939f0f3c78cf2411d4aaa3054e54334fdd5081f8fe51f399fdea049e0533c` |
| Independent behavior-control log | `f1e12ef2130a73d5ea79230afd2d858c67a8569f6c13d8768394e4d32069ba6e` |

No new production, signed-law, proof or workflow changes. The receipt
covers the stated fixed geometry and typed movement observations only;
it is not general support or clearance evidence, a persistence
round trip, a native editor check, or a legacy Stair retirement
approval. These focused tests do not establish that the full suite
or hosted CI passed. #162 and #286 remain open.
