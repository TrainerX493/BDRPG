# Click a map while finishing its name

Use disposable source copies only. These Linux egui_kittest checks drive the real shortcut router and workspace with synthetic events, not a native window or physical input. They use only temporary projects. The archived 1280×720 replay and the 1366×768 controls use UI scales 1 and 1.5.

In the repository root, set `kit` to the absolute path of this directory. Use Rust 1.100.1, the locked dependencies already cached, and a private Cargo target under a review or probe scratch directory.

```sh
(cd "$kit" && sha256sum -c SHA256SUMS)
export CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_NET_OFFLINE=true
trial() {
    systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 -- \
        cargo test --manifest-path desktop/Cargo.toml --locked --offline -- \
        "$@" --test-threads=1 --nocapture
}
```

## Before

At `4ea4d8f2c08f368e47fc8b0af15eec8364b091ab` (tree `10ba66e37c27802ec312c67e4d5446e3c6a91b83`), add just the three regression tests. Expect two assertion failures: the click that finishes typing leaves the old map inspected, and the wrapping case fails to inspect row 3. The rejected blank name is a passing control.

```sh
git apply "$kit/focused-red.diff"
trial map_tabs_count_the_click map_tabs_rejecting_a_blank map_tabs_ignore_the_old
```

## After

Use candidate `7d967fd5cb91c26cb2722a5e04c6ef396ff192fc` with its tests already included, or apply `production.diff` to the above tests-only copy. The same three assertions now pass, along with the other scoped tests.

```sh
trial map_tabs_ a_new_map_starts_ fields_pending_rename workspace::inventory::tests::find_
```

## Negative controls

Apply one diff in `mutations/` to the candidate at a time. Run the exact test named in `mutations/results.txt` and verify the assertion, not just a nonzero exit. Reverse the diff before the next control. For example:

```sh
git apply "$kit/mutations/02-auto-id.diff"
trial workspace::tests::map_tabs_count_the_click_that_finishes_a_name --exact
git apply -R "$kit/mutations/02-auto-id.diff"
```

## Extra checks

On a fresh candidate copy, add the non-shipping probes and the archived replay. The eight split patterns place update boundaries between the four pointer edges, including no boundary at all. The final digit and key edges share the update with the first release. The checks cover names above and below the target row, adding a map, tab restoration, interrupted presses, reflow, focus, text undo and map undo, leaving Find, and unchanged v2 and v3 dungeon records. The legacy and graded fixture checks are Linux-only.

```sh
git apply "$kit/expanded-controls.diff"
cat docs/reviews/evidence/2026-12-14-i49-tabs/reinspection/r1c/whole49-naming.rs >> desktop/src/workspace.rs
trial map_name_probe whole49_naming a_name_keeps_the_last_key a_wrapped_name naming_then_switching leaving_find_does_not_send
```

For the archived before trace, append the same file to a fresh base copy and run `trial whole49_naming`. The archived test asserts only the Enter path; compare its printed active and inspected IDs for the path without Enter. The new tests assert that path directly.
