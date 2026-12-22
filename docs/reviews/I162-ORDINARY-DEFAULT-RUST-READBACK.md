# #162 ordinary-default Rust graph readback

Independent review: **PASS** for the exact test source and the separately
executed ordinary stale-wall fault control. This is scoped evidence
on the tested current-base source, not a new hosted CI or merge result.

The [new single-root Rust test](../../tests/ordinary_default_topology_readback.rs)
compares actual compiled graph records with the independent literal
expectations already checked by [#297's seven Bend cases](../../verification/ordinary-default-162/checks.bend).
Neither Rust run invoked a Bend subprocess. This is a finite shared-expected-result
comparison, not a direct live differential, a proof of Rust refinement,
or a new signed law.

## Authored input and observations

The immutable [#288 disposable project fixture](evidence/2026-12-22-i126-ordinary-elevation/fixture.json)
has SHA-256 `309e7afc2c1ff69935d12835c825e171bbfebdea555f40e1d5f4a7ec65805ec8`.
The test copies these exact bytes into the existing temporary TestDir and
opens it normally with `Project::open`. It checks the authored floor IDs,
coordinates, exact saved elevation ticks, 250 mm elevation increment,
unchanged stored 250 mm physical allowance, and the absence of explicit
transitions, legacy Stair runs and Smooth marks for these selected Steps
maps. Each one-wall/above-cap variant uses an independent in-memory edit of
map 3. No Save takes place; the test verifies the original temporary
manifest is unchanged.

The oracle is a complete typed map of `LinkId::Neighbor(from, to)`
keys and `Link { from, to, travel: Walk }` payloads from separately
listed literals. It compares all actual `CompiledMap::links()` entries
as a BTreeMap, detecting any unexpected key, missing key, wrong endpoint
payload or travel. No production link filter or expected-value
reconstruction from actual compiled data is used; this is canonical map
equality, not a claim that Rust follows the Bend list order.

| Checked model case | Exact compiled expected result |
| --- | --- |
| ord_chain03, map 1 (0/30/100 ticks) | 11→37, 37→11, 37→92, 92→37 |
| ord_chain07, map 3 (0/70/100 ticks) | 211→237, 237→211, 237→292, 292→237 |
| ord_direct10_refused, map 5 (0/100 ticks) | Valid authored plan, empty complete link map |
| ord_above_cap_refused, map 3 without 292 and with 237 moved to 71 ticks | Valid authored plan, empty complete link map |
| ord_lower_wall, map 3 plus Wall at 211 North | Only 237→292 and 292→237 |
| ord_upper_wall, map 3 plus Wall at 237 South | Only 237→292 and 292→237 |
| ord_explicit_lower, map 1 with explicit 250 mm compiler graph allowance | Empty complete link map |

The first six use the actual default `Dungeon::compile()` policy.
The final control calls the explicit lower-allowance compiler on the
same unchanged map; this selects 10 exact ticks at these dimensions
without changing its stored support-transfer/riser allowance.

[#288's earlier evidence](I126-ordinary-elevation-neighbors.md) already
checks selected routes and traversal, generated walls, refusal and
real Steps/Ramps Preview behavior. Its east-west Rust chains count
links and check selected key/travel; its one-wall cases contain just
two floors and expect an empty graph. The new witness instead binds the
literal northward authored #288 maps to #297's expected full typed maps,
including the unrelated 237↔292 pair which must survive either wall
on the 211↔237 pair. This does not replace any earlier validation.

## Executed author verification

The author-tested base is `c9edfcd923474f1cc2114d8d51300b7d76632e29`,
source-only staged tree `89662cda0d36390fee049b15cd76b8aac8c3d752`,
canonical patch SHA-256
`e21827efda691335898e294cfe4915753fb2624de3de18f4bf6f5fd69b7e0f9c`.
Test source SHA-256
`fe68cd705fad7f4e89e2efd5daab3c833d7bdbed485204bb6326ec76fe941f6f`.
The source-provenance inventory SHA-256
`210cdf7bdd431f387268eff1b12c2553086808c70d9afdb0490168cd8f93324d`
includes the exact #288 fixture, #297 proof sources/receipts, current
compiler, authored domain and Cargo lock/toolchain inputs. The earlier
formatting-only correction did not change the test's values or logic.

Rust/Cargo 1.100.1, four jobs/offline, a fresh isolated target, exclusive
6 GiB/no-swap scope. Root formatting returned 0. The author ran exactly:

```sh
cargo test --locked --offline -p bdrpg --test ordinary_default_topology_readback \
    exact_ordinary_default_topology_matches_checked_bend_cases -- --exact
```

One Rust test passed, containing all seven complete-map cases above
(0 failed, 0 ignored, 0 filtered). This is not seven separately selected
tests. Fresh compilation/link took 6.57 seconds, test execution 0.00 seconds.
The scope ran 2026-12-22 07:20:19–07:20:26 UTC, peak 696,029,184 bytes,
no OOM or kills, both guards released. All separate numeric statuses 0.

| Author receipt | SHA-256 |
| --- | --- |
| Terminal batch | `4176f10744e819dc96b1584791fdd3c803ab6b4b417292c5e645d9f5b093e6b7` |
| Formatting receipt | `cd74d07880647f188b1183b8c09213aae57f63f1109cbe1a272f5312f7a87807` |
| Selected test receipt | `b3425edc5d91e0984a6cd8d950dcc1ef935143dab1178a066a56f8dbc18d6a04` |
| Selected test stdout | `5678b36afcdd2ed46ee77163b96858b905227cad09845e91d2084e95cd8e597f` |
| Compilation/test stderr | `0e364121a46d5d55945dcbbd89b9003b28083d9fa41e4ff2295a6f447fbbb41e` |

## Independent repeat and intended fault

A fresh reviewer independently verified the exact same test source and
fixture, and reproduced the positive in a fresh target: root formatting,
focused test, inner and scope statuses all 0; 1/1 selected test with all
seven cases accepted, stdout byte-identical to the author. Rust/Cargo
1.100.1, four jobs offline, warnings denied. Fresh compile/link took
6.63 seconds; test execution was 0.00 seconds. The guarded scope ran
2026-12-22 07:21:44–07:21:51 UTC, peak 611,213,312 bytes.

In a separate disposable source tree, the reviewer introduced a minimal
stale ordinary Wall-state fault that suppresses a later unrelated pair.
Only the intended `src/navigation.rs` delta changed relative to the
tested candidate; the test source and saved fixture remained byte
identical. The fault tree is `c7e9621315d65bae30fb9f15ca593a2844e7b4eb`
and its delta SHA-256 is
`ab1dc5f1193c8ad60834bbed7ab5773bba9596ba65bddad04f2e5268dff5a387`.
No fault code or compiled output is shipped.

The fault's separate fresh-target build succeeded in 6.42 seconds and
formatting passed, then its one selected test exited 101 at
`ord_lower_wall: complete typed graph` after the earlier cases.
The actual map was empty; the independently listed expectation was both
237→292 and 292→237 with their complete Walk payloads. This is the
intended assertion failure, not a build or setup failure. The original
two-floor Wall-empty case cannot distinguish loss of an unrelated pair;
the new complete-map assertion does. Fault scope 07:21:51–07:21:58 UTC,
peak 604,045,312 bytes. Both runs used the 6 GiB/no-swap guard with no
OOM or kills; the control inner/scope status 101 is expected and the
combined verification returned 0. Both guards were released.

| Independent receipt | SHA-256 |
| --- | --- |
| Positive scope | `4ff43521bbf6736fce1f246dbb92f148563f9075f371cb743f8fa7848d7dc868` |
| Positive selected stdout (identical to author) | `5678b36afcdd2ed46ee77163b96858b905227cad09845e91d2084e95cd8e597f` |
| Positive compile/test stderr | `c21c0cc9a003803d4afbc29fe2754ed9b59b5a2d8168683ef15a0df81b60db4e` |
| Fault scope | `7cfe23e7d92327ee1d2386305888a0ed37cb41a7329232c28893ace27c60469a` |
| Fault selected stdout | `c9575e65b676a26ccfb2af4271b7bc7bf08f2d5b1e3f71963b28835adfa0b6a9` |
| Fault compile/test stderr | `30b21533704550541f510a36170f6960c62a1688843c7464af356bf41caf3620` |

## Limits and integration

This is a test-only observation of the current graph compiler on fixed
ordinary inputs. It establishes neither general correspondence nor physical
standing, support, clearance, wall rendering, movement, persistence
correctness, runtime permission, future formats or editor behavior.
Nothing changed in production, the signed proof sources or the hosted
workflow. #162 and the broader #286 retirement remain open.
