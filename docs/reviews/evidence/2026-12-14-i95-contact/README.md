# Which obstruction comes first? · #95

**Proposed guarantee:** Given the same ordered solids, body and path, the fast mathematical search must return exactly the same first contact as an independent geometric search. This includes *why* a path is blocked. Returning the wrong wall is an error even when both searches refuse the same move.

[Read the unsigned law](unsigned/contact_law.bend) · [Meaning and examples](unsigned/README.md) · [Production boundaries](bridge.md) · [Replay](REPLAY.md) · [What the type covers and what rejects changes](CHECK.md)

## What would be approved

For **all** bodies, finite ordered scenes and queries expressible by [these types](unsigned/contact.bend), compare `M.first` with [`S.exact`](unsigned/contact_spec.bend). The equality includes Clear vs Blocked, the first obstructed leg, infimum of distance along that leg, original solid rank and source tag. A touching face alone is legal. An overlap immediately after departure has entry distance zero. Equal distances on the same leg go to the earlier record, not the smaller tag.

The first search computes open intervals and folds per-solid results. The second walks unit-interval midpoints and clamps the body centre to the original solid. Its use of integer cuts is exact for these orthogonal legs, not a proposal to sample the game world every millimetre. Both share types and Base. Neither calls the other’s collision or winner functions. The type rules out nonpositive body dimensions and diagonal segments. Every rational instance in this domain has a translation and scaling to natural coordinates.

**Scope of any future approval:** [unsigned input manifest](unsigned/UNSIGNED.sha256), SHA-256 `f01e7e2220ac8d3710d14bf34af44730086f37f4ca7a805229887ed61f7363e2`. It pins the declaration, both definition files, their written interpretation, Base and the same BendTT and Bend binary identities as the earlier plan law. The declaration alone is `c930d5fea7d4b32c93cb3064566b346156c1a1720ad9ad5a1c050807e5ff766d`. Check the manifest itself and every line. Any meaning change requires review of a new package. The scripts, proposed next obligations and production results are evidence, not imports or assumptions.

**Unsigned and unproved.** The ordinary Bend front end reports *one open obligation*, not a successful verdict. No proof implementation or checker-kernel run. This would not certify Rust, the event loop, authored geometry, support, indexing or the choice of route. In particular it cannot notice an omitted wall if the compiler never supplies it to either side. The existing signed laws are unchanged.

## What the comparisons found

| Evidence | Result |
|---|---|
| [#94 historical replay](../2026-12-14-i94-deep-law-assessment/README.md) | The pre-#84 kernel falsely refused 12 of 80 exact-height crossings. The correction and current kernel refused none. At 1,799 and 1,801 mm the respective controls still pass and block. For #99, 8 of 504 custom-slab maps disagree with exact geometry. |
| [Standing, sweep and actor](kernel/observations.txt) | All 32 directional queries across 16 two-ceiling steps gave the expected first source, even starting from floors that cannot launch a player. On seven custom-slab controls, every attempt asked permission exactly once for a physically permitted link, never for a physical refusal. Every denial or refusal preserved the actor. Geometry itself differed on two maps. |
| [First-source tie](kernel/first.txt) | Rust chose a slab over an equally early, earlier-ranked wall in 8 of 56 exact ties. All 364 strictly ordered controls picked the expected source. All tested walks were blocked as expected. This measures attribution, **not** a new movement failure. Both custom-slab studies use the kernel, not surfaces supported by desktop Preview. |
| [Model comparison](tests/parity.txt) | Both unsigned Bend definitions matched all 422 exact observations, including 96 blocked. No errored, skipped or truncated evaluation counted. |
| [Deliberately wrong answers](tests/variants.txt) | All ten candidate variants executed and disagreed with the unchanged specification on concrete inputs. These falsify the corresponding *mutated equalities*, not the proposed one. A compilation failure or broken proof would not count. |

The permission finding is about the **observed physical gate**, not the mathematically correct one. At 44/66 in [#99](https://github.com/TrainerX493/BDRPG/issues/99), a player enters a space where a new player cannot stand. Shift everything two cells east and all three answers wrongly block. Agreement between sweep and standing is necessary on these fixtures but not sufficient.

## Why stop at this boundary?

It checks an entire family of queries, including empty scenes, duplicate sources, negative coordinates after translation, stair lifts, stationary legs and arbitrary finite paths. It has both successful and blocked observations and an independent search order. In contrast, simply asking that a successful arrival can stand lets a reject-all implementation pass.

With B boxes and J legs, the candidate needs O(B × (1+J)) box/leg work, not a step per unit. The specification can take O((1+B) × Σ max(1, leg length)) work for a nonempty path before counting natural arithmetic. Scaling a tall scene to one denominator is a mathematical device, not a practical runtime. The bounded harness took 6.81 s on one development host, with a peak child RSS of 145,932 KiB. Neither number predicts proof cost. The hard steps are connecting the midpoint witness to the interval cut and preserving rank when changing the order of search. Leave a production bridge, index completeness, support and callback histories as separate obligations, not convenient premises of this equality.
