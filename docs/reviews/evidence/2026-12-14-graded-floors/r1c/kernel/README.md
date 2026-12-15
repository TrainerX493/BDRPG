# K1b: agree on exact grade landings

Baseline: b8a474cdf9f19573587e54a246f96527f400d4f3 (tree
19919823a18860db8ceb5cfa33133cda61848115). Correction: 2fcf247043ff46461a8cf83587f1d0ecc3251986
(tree ca1b38e4a4f572742d13f8cd172f354f2c307068). This packet is a synthetic
kernel replay, not an independent review, a desktop run, or a new signed
proof. It does not replace earlier inclined-plane evidence.

## What changed

At a flat tile beside a profile, the old center check used floating
point even when the same center ended an exact grade sweep. It could
refuse standing where the sweep just passed, or allow standing inside a
roof the sweep correctly blocked. Resolve this at ordinary route ends.
Seed only walks that already need exact geometry. Where exact standing
and the selected standing result disagree, use exact for that floor and
both directions of every incident ordinary route. Repeat until the
frontier reaches agreeing standing results. A clean handoff does not
convert the next links. Each nonprofiled candidate floor is checked
once; an undirected ordinary pair is selected at most once. There is no
fixed one-tile radius, all-pairs search, hard-coded epsilon, or global
switch. The existing exact contact calculation and tie order are unchanged.

Keep legacy flight geometry and its existing sweep reason. A previously
clear authored flight cannot bypass a *newly* obstructed exact landing
at one of its ends; a previously refused flight is never reopened or
rediagnosed by this guard. No flight or portal grows the frontier. A
portal consults the shared standing result as before, without a swept
path. The authored graph, tile IDs, permissions and save format do not
change. No active profile means the same legacy boundaries and verdicts.

## Numeric controls

With cell width C, body width W, even subdivision density D, and roof
edge at subdivision j, positive transverse overlap in mm is
((C + W) D - 2 C j) / (2 D). A zero result touches but does not enter
the body. For C=1990, W=1592, D=30 and j=27 this is exactly zero.
j=26 strictly penetrates; j=28 is clear. At C=1999, W=891, D=65534,
j=47372 penetrates by only 4/131068 mm, even after translating to a
signed map limit. j=47373 strictly clears. Both approach/reversal and
standing must agree. Tests reflect the axes, include rear and side
movement and both signed translations, and check permissions only
after physical clearance. The legacy controls separately cover a wholly
whole-level map, Smooth turned off, and an unrelated active ramp.

The original independent probe logs one MISMATCH for Smooth=false
because it compares the deliberate unchanged legacy solver to an exact
oracle. Keep it as a compatibility control, not a claimed fix of
wholly ungraded maps. The baseline printed two additional Smooth
MISMATCH rows; the corrected kernel prints none. Its other 288 roof,
144 flight, 240 mixed chain, 23,120 footprint and 655,351 elevation
samples still pass. In its three-sample 128² run, the dense 16,256-ramp
median was 346.7 ms baseline and 353.6 ms corrected, with cumulative
peak process RSS 131,704 vs 131,452 kB. Sparse/no-ramp points varied
within the small sample. This is not native input latency or a
general performance claim.

## Replay and records

Use the pinned Rust toolchain, locked offline default features, one
6 GiB scope without swap and at most two Cargo jobs. Only synthetic
maps are involved. At the candidate:

    cargo test --locked --offline --lib --test graded_seams --test graded_planes --test graded_contacts --test graded_floors --test traversal --test bridge_route
    cargo clippy --locked --offline --lib --test graded_seams -- -D warnings

The baseline's five named controls fail as tests; all 94 focused
candidate checks and Clippy pass. The reviewer source and lockfile
were copied byte-for-byte. Change only the replay Cargo.toml's local
path to the tested checkout, then run it in release offline normally:

    cargo run --locked --offline --release --manifest-path REPLAY/Cargo.toml

On the correction require no Smooth=true MISMATCH and one Smooth=false
legacy control. reviewer-original.sha256 pins the original four files
without modifying them. The red and green logs are distinct.

The negative-control script takes source.sha256, verifies the exact
test candidate bytes, temporarily changes one expression at a time and
requires the named test to fail in behavior, not at compile time. It
restores all bytes and reruns the focused suites. All eight deliberate
behavior regressions were caught; the final 94-test and Clippy rerun
passed with the restored bytes. Use it only in the
dedicated disposable kernel checkout and within the same cap:

    python3 -B mutations.py SOURCE_SHA256

No native rendering or optional workflows are part of this receipt.
