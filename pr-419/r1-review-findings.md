# PR 419 R1 independent source/counterexample evidence

Exact reviewed product f9cf83f179b522371abce96a1bc02df11d7cb2c4, against 5a7c05a855447e3586a5e4ac35e70b88fff6fa8c. Both review lanes used isolated synthetic process/Git/source/receipt/registry transports, not the actual host. Full private fixture verification: 92/92, 12 intended-control failures (3 diagnostic-only). See r1-fixture-controls.json. Original raw evidence remains private; SHA256 below identifies it, not a public path.

| Finding | Actual synthetic result | Retained original probe / log SHA256 |
|---|---|---|
| M1 Medium | Reviewed process became relevant during postscan remote checks. Incorrect handback released lease; incorrect report exposed eligible plan. Two independent witnesses. | e4137efa2144f567115179f6c4cc05b858711be225fd61870390baed6ebc6297 / b51182ab240a52939054c4c737777e39ce99f4a144eaa4bcd86f3fe501c7ba9f; e94dd5c5206d59b9897d46870d731a63f6972f9bc0ceb8629294e0ab43b4d288 / b32a71c987210f4fc6e4d319f1a59d502db2a91ac089dc7377519a064d46e854 |
| M2 Medium | Authorization returned HOLD on synthetic dir-fsync error, visible authorization nevertheless admitted an attempted handback at known proof digest. | 5d1d616d046159edb311669355294f46f8ab874415e645cb112cb70ce9ff4a89 / 7bdaa373ef78d915587fa9b74659ef24c48282b574198872ce518298e6ba6885 |
| L1 Low | Terminal handback fsync failure produced HOLD but visible ledger reflected changed lease; consumed grant could not replay. | 2bdcc57551d1757334e2642cb81ffabe2e9485c7258e96e47e1dd0820914420f / d2fb07b7a8bc49f78a1c06bdbd9c171a9de10094b0105abc5f1e465552e8a6fd |
| L2 Low | Two different opaque exceptions across the two report scans counted one rather than two. Same source probe also verified five missing-link, disappearing reviewed identity, late unrelated readable process and zombie cases. | 521df12c0adb8713aa4caeeaf1ba13c3bc120d3bc1832ebd5732fea5cdec2f19 / 51863e5dcc76181edcd58fd071e95f0bddcd592efc7544a31476b5d1ab732e8a |

Disposition: CHANGES REQUIRED for R1. See corrected product 98fa1a6c7a2d7744308433cf9a2cbbaa8afd57b2 and subsequent exact independent review. These are ordinary synthetic checks only; no real grant, process inspection, lease change, registry operation or cleanup occurred.
