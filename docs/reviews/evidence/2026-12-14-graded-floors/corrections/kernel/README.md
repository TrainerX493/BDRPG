# Graded floor R1 kernel correction

Synthetic evidence for the two kernel findings. Baseline:
8927b57b695cff70c757e132d9d7af97ec0837b5. Corrected kernel:
bc46acc61ab493ba0040a75a07ddc82d823866ca. Both are exact Git commits.
The R1 corrections are one coupled patch: exact wedge contact is shared by
the graded movement and the guard protecting existing stair sweeps.

## Contact and compatibility

X/Z positions use integer numerators with the map's even subgrid density
(2 through 65,534) per millimeter. This represents half-mm widths exactly,
and keeps the translation of a custom-surface edge exact even at signed
cell limits. Heights use tenths of a millimeter; a legacy stair may divide
that numerator by its riser count (at most 1,024). For the shipped dimension
bounds, signed horizontal differences are below 2^65, vertical numerators
below 2^46, and the worst signed incline margin is below 2^96. Integer
buckets are ceiling-divided in the same units for both solids and queries.
Very wide shapes are not expanded into unbounded buckets.

Contact means a nonempty open interval on the existing sweep; exact
tangency is clear. Compare entry ratios by checked products, or by
continued fractions if the products do not fit. The first leg wins;
inside it, use the first contact, then insertion rank only for equal
ratios. No epsilon, float snapping or global solver switch. The exact
walker sees the same incline as displayed; distant, unaffected walk and
standing verdicts and existing stair verdicts retain the legacy solver.

A ramp never adds links. Prevent actual overlap with the body swept on
an existing valid flight, whether approached from its departure, arrival
or an interior cell. The exact wedge guard excludes only real contact,
not plan overlap; the owner's set preference is retained as dormant.
An overhead flight remains independent: +8 levels keeps the wedge present
and obstructed in both directions, whereas the +9 control clears both.
No permission is consulted for a physical refusal. These are measured
software results, not a new checked law or a claim about untested physics.

## Replay

Run in a clean disposable worktree for the stated commit with the pinned
Rust 1.100.1, only cached dependencies, one workload at a time, and a 6 GiB
scope without swap. The corrected commands were:

    cargo test --locked --offline --lib --test graded_contacts --test graded_floors --test traversal --test bridge_route
    cargo test --locked --offline --test graded_contacts
    cargo test --locked --offline --lib navigation::exact::tests::even_unrepresentable_cross_products_keep_order_and_equal_ratios -- --exact
    cargo clippy --locked --offline --lib --test graded_contacts -- -D warnings

Against the baseline, the first contact control set failed three expected
cases: false tangency block, false-positive passage through a real tiny
overlap, and the legacy arrival conflict. After correction the main focused
run passed 77, then all seven final contact tests plus the wide-ratio
control and focused Clippy passed. The latter includes a first blocker only
2/(2 × 65,434 × 10) mm later than another at a large signed coordinate.

The independent R1 probe sources were used without edits. The SHA-256 of
the reviewer's main.rs is
29fcbb81707c6f3d546ab949657f6cb087584f80af6fe236e3b37c906ea7a25d;
the SHA-256 of examples/secondary.rs is
a5586c4126ed10922927367fe06c34228571d8a8f1cc0beac3b6820914eb4595.
In the clean corrected worktree build the debug library with Cargo offline.
Then compile each original source using rustc --edition 2021, with
--extern bdrpg=THE_CORRECTED_LIBBDRPG_RLIB, -L dependency=target/debug/deps
and one additional -L dependency directory for each populated
target/debug/build/*/out. Run each probe and require no MISMATCH row.
Both restored outputs are in main.txt and secondary.txt; these separate
runs do not count as unit tests or replace independent review.

In the corrected disposable worktree, run python3 -B mutations.py using
the script supplied with this evidence. It checks the exact fixed HEAD,
temporarily changes one expression, demands the named case fail as a test,
restores the original bytes, and ends with all seven focused tests green.
Each of the five controls was caught: closed tangency, snapped subgrid,
distant solver switch, missing interior flight guard and coarse overlap.

## Bounded resource sample

The same small standalone grade_cost.rs synthetic measurement used for the
earlier grade implementation was built as a temporary release example
with --locked --offline, then removed. Copy it to
examples/probe_r1_grade_cost.rs in the disposable checkout if replaying.
Run the built example with 8 stepped / 8 smooth / 128 stepped / 128 smooth.
The test places 32 or 8,192 physical grade sites, measures seven compiles
per case, then 50 single checkbox changes. See cost.txt. In the 128² sample:
stepped 51.73 ms / 24.35 MiB and smooth 113.07 ms / 41.25 MiB for median
compile and peak requested-heap delta. Retained compiled heap was 12.16
and 13.14 MiB; the temporary solver index is not kept with the map. The
8² medians were 0.14 and 0.35 ms. These model-only figures do not measure
editor input-to-frame delay or constitute a controlled cross-host benchmark.

Undo-only heap growth after 50 Smooth toggles was 2.27 / 2.74 MiB,
after subtracting changes in the current map. Separately process peak RSS
was 29.61 / 49.34 MiB in the 128² probes. No new data is retained in history
by the exact solver, and these single-map figures do not certify the 256
MiB aggregate undo budget. They do expose the cost of an unusually dense
all-ramp scenario for integration review.
