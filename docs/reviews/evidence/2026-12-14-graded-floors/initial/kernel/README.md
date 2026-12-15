# Ordinary graded floors: kernel replay

Use synthetic inputs only. These steps do not require an authored project or
a graphical editor. Keep each mutation in a separate disposable worktree;
do not edit a candidate branch. The source checkpoints are:

- 1becc41bf39ecb63d9dcddd1b42c8aaba447f83f: exact elevation tenths and
  in-memory Smooth preference records.
- 298e763599cd2572f27ae289b8c3169eb9b7c695: inferred wedges, shared checked
  paths and ten public kernel behavior cases.
- befc973de8872fa473dd886bb851732b9d3e213f: derived cosmetic fronts for clear
  stepped connections and the eleventh case. No extra collision solids.

Run with repository-pinned Rust 1.100.1, CARGO_BUILD_JOBS=2, offline cached
dependencies, and one isolated target at a time. The runs used a Linux scope
with MemoryMax=6G and MemorySwapMax=0. STOCK commands at the pinned heads:

    cargo test --locked --offline --lib --test graded_floors --test traversal --test bridge_route
    cargo test --locked --offline --test graded_floors --test traversal

The first command passed 70 at the 298e763 stage before formatting. The second
passed 41 at befc973, including the new stepped-front scenario. The two
historical tour inputs and the signed scopes were not edited. Native behavior
and code review are separate gates.

## Negative controls

From outside both disposable worktrees, with the directory containing this
record named CONTROL_DIR, run the two recipes:

    python3 -B "$CONTROL_DIR/mutations.py" "$DISPOSABLE_298E763" mutate
    python3 -B "$CONTROL_DIR/step_front.py" "$DISPOSABLE_BEFC973"

The scripts apply one narrow mutation at a time, restore the exact original
bytes and verify that the selected test fails as a test (exit 101, named
FAILED line, not a compilation error). Each new test has a positive clean
run and a specific fault it detects. For 298e763 there were twelve rejected
controls and all ten clean tests passed again. For befc973 the simulated
cosmetic face through an explicit opening failed its named case; the clean
case passed again. Both disposable checkouts returned to clean HEAD.
See results.txt and front-results.txt. Negative tests cover the stated
mutations, not every possible failure.

## Bounded resource sample

In the disposable befc973 checkout only, temporarily copy grade_cost.rs to
examples/probe_grade_cost.rs. Build and run from that checkout, then remove
the temporary example:

    cargo build --release --locked --offline --example probe_grade_cost
    for size in 8 128; do
        for mode in stepped smooth; do
            ./target/release/examples/probe_grade_cost "$size" "$mode"
        done
    done

Each process creates one wall-free ordinary map with contiguous sections at
0.0 and 0.6, verifies 32 or 8,192 selected sites, and reports the median of
seven synthetic compilation calls and the maximum requested heap delta.
Stepped and smooth are different finishes on the same floor topology. The
sample has no rendering, editor input, real projects, custom surfaces,
desktop allocations or parallel build. Times are illustrative and include
allocator instrumentation, not a benchmark against old master.

After compilation objects are dropped, 50 individual Smooth toggles fill
one real map undo log. Subtracting the current-map heap delta (standalone
copy rebuilt from the in-memory records) from live heap growth isolates
the heap held by those snapshots; neither current flags nor compiled
ramps count as undo. Smooth uses the same shared bucket storage as other
floor-owned data. The stock history accounting sees it through the counting
allocator and the retained preferences in records/from_records, though
its existing workload does not perform Smooth edits. No new estimator
or per-map limiter is required to count this case. The process's VmHWM
includes all allocations and stays a separate figure.

At 128 squared with 8,192 sites, the smooth case had 73.14 ms median compile
and about 29.6 MiB peak incremental requested heap while compiling, vs
58.47 ms and about 25.1 MiB with stepped faces. Retained undo for 50 toggle
transactions was about 2.74 MiB vs 2.27 MiB, with process peak RSS about
37.4 MiB vs 30.6 MiB respectively. Raw rows in cost-results.txt. These
single-map samples do not certify the 256 MiB aggregate undo budget across
arbitrary edits/maps, and do not compare desktop process RSS.
