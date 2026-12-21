# Fractional first stair treads: exact checks

Pinned Rust and Cargo 1.100.1, locked and offline. One Rust selection
per invocation, one guarded scope, separate fresh targets.

```sh
CARGO_BUILD_JOBS=4 cargo test --offline --locked -p bdrpg --test traversal \
  fractional_stair_crossing_binds_compiled_first_treads_to_clearance -- --exact --nocapture
```

| Exact tree | Check | Independent result |
| --- | --- | --- |
| `96f3dfe48e8f7465daea545ce5a31a00e480658f` | Reviewed stock | 1 passed; 35 filtered; 6.692 s |
| `83d6bc369da09aff0f9aaaec530aa8a9d57848ef` | Disposable rounded tread output | 1 intended failure; 35 filtered; 6.751 s |

The control rounds the public tread Y to the nearest millimetre after
`tread.meters()`, leaving the route and the already computed
traversal unaffected by that source change. It does not alter the
expected test values. The test reaches the first lower tread min
comparison and reports `233 mm != 233.33333333333334 mm`. Subsequent
assertions do not run after that failure. The control is not shipped.

Independent original console SHA-256 receipts:

- Stock: `586795343aa8a6c3552e2a67101a4c442eefa9db51173e5007582d5f07b5b10a`
- Rounded control: `ce8ef30e5adbc74e98c6ceeac79a8750f1915b8ed27306c6747ed9346a125f32`

No other traversal selectors, native editor, browser or Bend checks
were run for these local receipts. Ordinary hosted verification is separate.
