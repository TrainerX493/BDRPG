//! Opt-in receipts for ordinary two-floor unit tests, in the kernel's raw units.
use super::exact::Fraction;
use super::{Block, CompiledMap, FollowError, Link, LinkId, Obstruction, Point, Travel, Traversal};
use crate::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use crate::layout::{Layout, SurfaceRef};
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Side};
use std::cell::RefCell;

#[path = "../../tests/common/w600.rs"]
mod w600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Query {
    Standing,
    Sweep,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Segment {
    query: Option<Query>,
    from: Point,
    to: Point,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ContactSource {
    FullScan,
    Wide,
    Bucket((i64, i64, i64)),
}

#[derive(Debug, PartialEq)]
struct ContactCandidate {
    via: ContactSource,
    slot: usize,
    source: Obstruction,
    expanded: Block,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ContactEntry {
    enter: f64,
    slot: usize,
    source: Obstruction,
}

#[derive(Debug)]
struct IndexedSegment {
    segment: Segment,
    walk: Option<(LinkId, Link)>,
    used_index: Option<bool>,
    candidates: Vec<ContactCandidate>,
    hits: Vec<(ContactSource, ContactEntry)>,
    winner: Option<ContactEntry>,
}

#[derive(Debug, Default)]
struct IndexTrace {
    walk: Option<(LinkId, Link)>,
    segments: Vec<IndexedSegment>,
}

impl IndexTrace {
    fn current_segment(&mut self) -> &mut IndexedSegment {
        self.segments
            .last_mut()
            .expect("contact search must follow its raw segment")
    }
}

#[derive(Default)]
struct Trace {
    query: Option<Query>,
    slabs: Vec<(Obstruction, Block)>,
    segments: Vec<Segment>,
    index: Option<IndexTrace>,
    exact_hits: Vec<(Fraction, usize, Obstruction)>,
}

thread_local! {
    static ACTIVE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

fn with_active<T>(f: impl FnOnce(&mut Trace) -> T) -> Option<T> {
    ACTIVE.with(|active| active.borrow_mut().as_mut().map(f))
}

fn with_index<T>(f: impl FnOnce(&mut IndexTrace) -> T) -> Option<T> {
    with_active(|trace| trace.index.as_mut().map(f)).flatten()
}

pub(super) struct WalkScope(Option<Option<(LinkId, Link)>>);

pub(super) fn walk(id: LinkId, stored: Link) -> WalkScope {
    WalkScope(with_index(|trace| trace.walk.replace((id, stored))))
}

impl Drop for WalkScope {
    fn drop(&mut self) {
        if let Some(previous) = self.0 {
            let _ = with_index(|trace| trace.walk = previous);
        }
    }
}

pub(super) struct QueryScope(Option<Option<Query>>);

pub(super) fn query(kind: Query) -> QueryScope {
    QueryScope(with_active(|trace| trace.query.replace(kind)))
}

impl Drop for QueryScope {
    fn drop(&mut self) {
        if let Some(previous) = self.0 {
            let _ = with_active(|trace| trace.query = previous);
        }
    }
}

pub(super) fn slab(source: Obstruction, block: Block) {
    let _ = with_active(|trace| trace.slabs.push((source, block)));
}

pub(super) fn segment(from: Point, to: Point) {
    let _ = with_active(|trace| {
        let segment = Segment {
            query: trace.query,
            from,
            to,
        };
        trace.segments.push(segment);
        if let Some(index) = &mut trace.index {
            index.segments.push(IndexedSegment {
                segment,
                walk: index.walk,
                used_index: None,
                candidates: Vec::new(),
                hits: Vec::new(),
                winner: None,
            });
        }
    });
}

pub(super) fn used_index(yes: bool) {
    let _ = with_index(|trace| trace.current_segment().used_index = Some(yes));
}

pub(super) fn candidate(via: ContactSource, slot: usize, source: Obstruction, expanded: Block) {
    let _ = with_index(|trace| {
        trace.current_segment().candidates.push(ContactCandidate {
            via,
            slot,
            source,
            expanded,
        });
    });
}

pub(super) fn hit(via: ContactSource, enter: f64, slot: usize, source: Obstruction) {
    let _ = with_index(|trace| {
        trace.current_segment().hits.push((
            via,
            ContactEntry {
                enter,
                slot,
                source,
            },
        ));
    });
}

pub(super) fn winner(enter: f64, slot: usize, source: Obstruction) {
    let _ = with_index(|trace| {
        trace.current_segment().winner = Some(ContactEntry {
            enter,
            slot,
            source,
        });
    });
}

pub(super) fn exact_hit(enter: Fraction, slot: usize, source: Obstruction) {
    let _ = with_active(|trace| trace.exact_hits.push((enter, slot, source)));
}

fn observe<T>(index: Option<IndexTrace>, f: impl FnOnce() -> T) -> (T, Trace) {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            ACTIVE.with(|active| {
                let _ = active.take();
            });
        }
    }

    ACTIVE.with(|active| {
        let mut slot = active.borrow_mut();
        assert!(slot.is_none(), "flat support observer is already active");
        *slot = Some(Trace {
            index,
            ..Trace::default()
        });
    });
    let _reset = Reset;
    let observed = f();
    let trace = ACTIVE.with(|active| active.take().expect("active flat support observer"));
    (observed, trace)
}

/// Whether the search with doubles used its index on one segment, and each hit's fraction,
/// slot and source. A solid in several buckets comes several times.
pub(super) fn hits<T>(search: impl FnOnce() -> T) -> (bool, Vec<(f64, usize, Obstruction)>) {
    let (_, trace) = observe(Some(IndexTrace::default()), search);
    let mut segments = trace.index.expect("index receipt").segments;
    let segment = segments.pop().expect("one segment");
    assert!(segments.is_empty(), "more than one segment");
    let hits = segment.hits.iter();
    (
        segment.used_index.expect("index choice"),
        hits.map(|(_, hit)| (hit.enter, hit.slot, hit.source))
            .collect(),
    )
}

/// The hits of the exact search.
pub(super) fn exact_hits<T>(search: impl FnOnce() -> T) -> Vec<(Fraction, usize, Obstruction)> {
    observe(None, search).1.exact_hits
}

const CELL_MM: u32 = 2_401;
const BODY_WIDTH_MM: u32 = 1_201;
const BODY_HEIGHT_MM: u32 = 1_800;
const WALL_HEIGHT_MM: u32 = 3_000;
const ELEVATION_MM: u32 = 251;
const LEVEL: i16 = -3;
const WEST: (NodeId, [i32; 2]) = (NodeId(31), [-7, 11]);
const EAST: (NodeId, [i32; 2]) = (NodeId(47), [-6, 11]);

fn two_flat_floors() -> Dungeon {
    Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: CELL_MM,
                wall_height_mm: WALL_HEIGHT_MM,
                body_width_mm: BODY_WIDTH_MM,
                body_height_mm: BODY_HEIGHT_MM,
                elevation_mm: ELEVATION_MM,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(WEST.0, Cell::new(WEST.1[0], WEST.1[1], LEVEL)),
            Edit::Paint(EAST.0, Cell::new(EAST.1[0], EAST.1[1], LEVEL)),
        ])
        .expect("valid two-floor fixture")
}

// Derive independent expectations from authored cells and physical dimensions.
fn authored_plane_mm() -> f64 {
    (i64::from(LEVEL) * i64::from(ELEVATION_MM)) as f64
}

fn block([x, z]: [i32; 2]) -> Block {
    let width = i64::from(CELL_MM);
    let (x, z) = (i64::from(x) * width, i64::from(z) * width);
    let y = authored_plane_mm();
    Block {
        min: [x as f64, y, z as f64],
        max: [(x + width) as f64, y, (z + width) as f64],
    }
}

fn feet([x, z]: [i32; 2]) -> Point {
    let middle = |coord| ((2 * i64::from(coord) + 1) * i64::from(CELL_MM)) as f64 / 2.0;
    [middle(x), authored_plane_mm(), middle(z)]
}

fn assert_public_walks(compiled: &CompiledMap) {
    // Establish the normal public behavior before looking at the private
    // receipt, so a mutation can't mistake refusal to move for loss of support.
    for (from, to) in [(WEST, EAST), (EAST, WEST)] {
        let id = LinkId::Neighbor(from.0, to.0);
        let metres = |cell| feet(cell).map(|mm| mm / 1_000.0);
        assert_eq!(compiled.traversal(id), Some(&Traversal::Walk));
        assert_eq!(compiled.standing_center(from.0), Some(metres(from.1)));
        assert_eq!(compiled.standing_center(to.0), Some(metres(to.1)));
        let mut preview = compiled.try_preview_at(from.0).expect("admissible origin");
        let mut permits = 0;
        preview
            .try_follow(id, |link| {
                assert_eq!(
                    (link.from, link.to, link.travel),
                    (from.0, to.0, Travel::Walk)
                );
                permits += 1;
                true
            })
            .expect("ordinary walk");
        assert_eq!(permits, 1);
        assert_eq!(preview.current(), to.0);
        assert_eq!(
            compiled
                .try_preview_at(to.0)
                .expect("admissible destination")
                .current(),
            to.0
        );
        assert_eq!(
            compiled
                .walk_route(id)
                .expect("ordinary foot route")
                .points(),
            &[metres(from.1), metres(to.1)]
        );
    }
}

#[test]
fn passes_authored_flat_slabs_and_feet_to_collision() {
    let map = two_flat_floors();
    let (compiled, trace) = observe(None, || map.compile());
    assert_public_walks(&compiled);

    assert!(
        trace.query.is_none(),
        "collision query tag was not restored"
    );
    assert_eq!(
        trace.slabs.len(),
        2,
        "raw emission must contain only two slabs"
    );
    for (id, cell) in [WEST, EAST] {
        let expected = (Obstruction::Surface(SurfaceRef::Floor(id)), block(cell));
        assert!(
            trace.slabs.contains(&expected),
            "raw slab mismatch: {:?}",
            trace.slabs
        );
    }

    assert_eq!(
        trace.segments.len(),
        4,
        "two standing checks and two sweep legs"
    );
    for (from, to, query) in [
        (WEST, WEST, Query::Standing),
        (EAST, EAST, Query::Standing),
        (WEST, EAST, Query::Sweep),
        (EAST, WEST, Query::Sweep),
    ] {
        let expected = Segment {
            query: Some(query),
            from: feet(from.1),
            to: feet(to.1),
        };
        assert!(
            trace.segments.contains(&expected),
            "raw {query:?} mismatch: expected {expected:?}; observed {:?}",
            trace.segments
        );
    }
}

fn expanded_block(cell: [i32; 2]) -> Block {
    let Block { min, max } = block(cell);
    let half = f64::from(BODY_WIDTH_MM) / 2.0;
    Block {
        min: [
            min[0] - half,
            min[1] - f64::from(BODY_HEIGHT_MM),
            min[2] - half,
        ],
        max: [max[0] + half, max[1], max[2] + half],
    }
}

#[test]
fn sends_indexed_flat_floor_slots_to_each_directed_walk() {
    let map = two_flat_floors();
    let (compiled, trace) = observe(Some(IndexTrace::default()), || map.compile());
    assert_public_walks(&compiled);

    let index = trace.index.expect("requested indexed receipt");
    assert!(index.walk.is_none(), "ordinary link tag was not restored");
    assert_eq!(index.segments.len(), 4, "two standings and two sweeps");

    // For centers at x = -6.5C and -5.5C and z = 11.5C, the fixture's
    // grid buckets are (-6, 0, 12) and (-5, 0, 12). Both body-expanded
    // slabs overlap each of these buckets. Fixed here, not read from Grid.
    const WEST_BUCKET: (i64, i64, i64) = (-6, 0, 12);
    const EAST_BUCKET: (i64, i64, i64) = (-5, 0, 12);
    for (from, to, buckets) in [
        (WEST, WEST, &[WEST_BUCKET][..]),
        (EAST, EAST, &[EAST_BUCKET][..]),
        (WEST, EAST, &[WEST_BUCKET, EAST_BUCKET][..]),
        (EAST, WEST, &[WEST_BUCKET, EAST_BUCKET][..]),
    ] {
        let sweep = from != to;
        let expected = Segment {
            query: Some(if sweep { Query::Sweep } else { Query::Standing }),
            from: feet(from.1),
            to: feet(to.1),
        };
        let observed = index
            .segments
            .iter()
            .find(|row| row.segment == expected)
            .unwrap_or_else(|| panic!("missing {expected:?} in {index:?}"));
        let expected_link = sweep.then_some((
            LinkId::Neighbor(from.0, to.0),
            Link {
                from: from.0,
                to: to.0,
                travel: Travel::Walk,
            },
        ));
        assert_eq!(observed.walk, expected_link, "wrong link for {expected:?}");
        assert_eq!(
            observed.used_index,
            Some(true),
            "query fell back to a full scan: {expected:?}"
        );
        assert_eq!(
            observed.candidates.len(),
            buckets.len() * 2,
            "wrong contact candidate count for {expected:?}: {:?}",
            observed.candidates
        );
        for &bucket in buckets {
            // Ordinal 0/1 are the authored insertion order of the two
            // noncoincident slabs (Floor #31, then Floor #47).
            for (slot, (id, cell)) in [WEST, EAST].into_iter().enumerate() {
                let candidate = ContactCandidate {
                    via: ContactSource::Bucket(bucket),
                    slot,
                    source: Obstruction::Surface(SurfaceRef::Floor(id)),
                    expanded: expanded_block(cell),
                };
                assert!(
                    observed.candidates.contains(&candidate),
                    "expected indexed handoff {candidate:?} for {expected:?}; observed {:?}",
                    observed.candidates
                );
            }
        }
    }
}

#[test]
fn w600_compiled_outbound_contact_matches_the_locked_case() {
    // Rust node IDs 1/2 map to model 23/61; Rust BoundaryId(1) maps to wall tag 83.
    let west = NodeId(1);
    let east = NodeId(2);
    let wall_id = BoundaryId(1);
    let west_cell = Cell::new(0, 0, 0);
    let east_cell = Cell::new(1, 0, 0);
    let edge = east_cell.edge(Side::South);
    let authored = w600::authored();
    assert_eq!(authored.start(), Some(west));
    assert_eq!(authored.floors().len(), 2);
    assert_eq!(authored.floors().get(&west), Some(&west_cell));
    assert_eq!(authored.floors().get(&east), Some(&east_cell));
    assert_eq!(authored.boundaries().len(), 1);
    assert_eq!(
        authored.boundaries().get(&edge),
        Some(&Boundary {
            id: wall_id,
            kind: BoundaryKind::Wall,
        })
    );
    assert!(!authored.exterior_walls());
    assert!(authored.transitions().is_empty());
    assert!(authored.smooth_uphill_tiles().next().is_none());
    assert_eq!(authored.layout(), &Layout::default());
    let dims = authored.dimensions();
    assert_eq!(
        (
            dims.cell_mm,
            dims.wall_height_mm,
            dims.wall_thickness_mm,
            dims.body_width_mm,
            dims.body_height_mm,
        ),
        (2_000, 3_000, 600, 1_500, 1_800),
    );

    let key = LinkId::Neighbor(west, east);
    let (compiled, trace) = observe(Some(IndexTrace::default()), || authored.compile());
    let index = trace.index.expect("requested indexed receipt");
    // Standing and the reverse Walk are also compiled, and one slot can be
    // visited more than once. Compare the selected result on the outbound leg.
    let mut outbound = index
        .segments
        .iter()
        .filter(|row| row.walk.is_some_and(|(id, _)| id == key));
    let row = outbound.next().expect("missing outbound sweep leg");
    assert!(outbound.next().is_none(), "more than one outbound leg");
    assert_eq!(
        row.walk,
        Some((
            key,
            Link {
                from: west,
                to: east,
                travel: Travel::Walk,
            },
        )),
    );
    assert_eq!(
        row.segment,
        Segment {
            query: Some(Query::Sweep),
            from: [1_000.0, 0.0, 1_000.0],
            to: [3_000.0, 0.0, 1_000.0],
        },
    );
    let cause = Obstruction::AuthoredBoundary(edge, wall_id);
    let winner = row.winner.expect("missing final outbound winner");
    assert_eq!(winner.source, cause);
    // The authored wall is indexed before both slabs. Slot 0 corresponds
    // to model rank 0 here, not to general rank equivalence after dedup.
    assert_eq!(winner.slot, 0);

    // To the Preview the same compiled verdict is a refusal, not a partial move.
    let mut preview = compiled.try_preview().expect("West admits standing");
    assert_eq!(preview.current(), west);
    assert_eq!(
        preview.try_follow(key, |_| true),
        Err(FollowError::Blocked(cause))
    );
    assert!(std::ptr::eq(preview.revision, &compiled));
    assert_eq!(preview.current(), west);
    assert_eq!(
        compiled.standing_center(preview.current()),
        Some([1.0, 0.0, 1.0])
    );

    // The body's east face reaches x=2000 when the foot reaches x=1250.
    // Entry is 250 of 2000 mm along the sole leg, exactly 1/8.
    let entry_mm = 2_000.0 - 750.0 - 1_000.0;
    assert_eq!(winner.enter, entry_mm / 2_000.0, "outbound entry fraction");
    assert_eq!(
        winner.enter * (row.segment.to[0] - row.segment.from[0]),
        250.0
    );
}

// Compare the ordinary sweep with #95's ordered integer scene. The
// new roof is not part of the signed WG-W600 snapshot.
#[test]
fn ordinary_wall_wins_equal_roof_entry_on_the_compiled_walk() {
    let west = NodeId(1);
    let east = NodeId(2);
    let roof_id = NodeId(3);
    let authored = w600::authored()
        .edited(&[Edit::Paint(roof_id, Cell::new(1, 0, 4))])
        .expect("ordinary full-tile roof over East");
    assert!(!authored.exterior_walls());
    assert!(authored.layout().custom_surfaces().is_empty());
    assert!(authored.smooth_uphill_tiles().next().is_none());

    let wall = Obstruction::AuthoredBoundary(Cell::new(1, 0, 0).edge(Side::South), BoundaryId(1));
    let floor = |id| Obstruction::Surface(SurfaceRef::Floor(id));
    let roof = floor(roof_id);
    let key = LinkId::Neighbor(west, east);
    let (compiled, trace) = observe(Some(IndexTrace::default()), || authored.compile());
    assert_eq!(
        trace
            .slabs
            .iter()
            .map(|(source, _)| *source)
            .collect::<Vec<_>>(),
        [wall, floor(west), floor(east), roof],
        "original solid insertion order"
    );
    assert_eq!(
        trace.slabs[0].1,
        Block {
            min: [2_000.0, 0.0, 1_700.0],
            // The ordinary roof in the wall's supporting column caps its top.
            // The body still overlaps the shortened wall at the same entry.
            max: [4_000.0, 1_000.0, 2_300.0],
        },
    );
    assert_eq!(
        trace.slabs[3].1,
        Block {
            min: [2_000.0, 1_000.0, 0.0],
            max: [4_000.0, 1_000.0, 2_000.0],
        },
    );
    let index = trace.index.expect("requested indexed receipt");
    let mut outbound = index
        .segments
        .iter()
        .filter(|row| row.walk.is_some_and(|(id, _)| id == key));
    let row = outbound.next().expect("missing outbound sweep leg");
    assert!(outbound.next().is_none(), "more than one outbound leg");
    assert_eq!(
        row.walk,
        Some((
            key,
            Link {
                from: west,
                to: east,
                travel: Travel::Walk,
            },
        )),
    );
    assert_eq!(
        row.segment,
        Segment {
            query: Some(Query::Sweep),
            from: [1_000.0, 0.0, 1_000.0],
            to: [3_000.0, 0.0, 1_000.0],
        },
    );
    assert_eq!(row.used_index, Some(true));

    // Both west faces are x=2000; subtract the 750 mm half-width and
    // the west starting x=1000. Each hit enters 250 mm along leg 0 (1/8).
    // This scene has no coincident boxes: Wall slot 0 and roof slot 3
    // match original ranks here. The #95 model answer is (0, 250, 0, 83),
    // keeping Wall tag 83 and giving each floor a separate tag.
    let enter = (2_000.0 - 750.0 - 1_000.0) / (3_000.0 - 1_000.0);
    let entries = [
        ContactEntry {
            enter,
            slot: 0,
            source: wall,
        },
        ContactEntry {
            enter,
            slot: 3,
            source: roof,
        },
    ];
    // A repeated visit does not create a new hit identity or change the entry.
    let mut seen = [false; 2];
    for (_, hit) in &row.hits {
        let entry_index = entries
            .iter()
            .position(|entry| entry.slot == hit.slot && entry.source == hit.source)
            .unwrap_or_else(|| panic!("unexpected hit {hit:?} on the tied leg"));
        assert_eq!(hit.enter, enter, "tied entry at slot {}", hit.slot);
        seen[entry_index] = true;
    }
    assert_eq!(seen, [true, true], "missing a tied source");

    let winner = row.winner.expect("missing final outbound winner");
    assert!(
        entries.contains(&winner),
        "winner must come from a tied hit"
    );
    assert_eq!(
        compiled.traversal(key),
        Some(&Traversal::Blocked(winner.source)),
    );
    let mut preview = compiled.try_preview().expect("West admits standing");
    assert_eq!(preview.current(), west);
    assert_eq!(
        preview.try_follow(key, |_| true),
        Err(FollowError::Blocked(winner.source)),
    );
    assert!(std::ptr::eq(preview.revision, &compiled));
    assert_eq!(preview.current(), west);

    // Even the reversed-priority control must still refuse and retain West.
    assert_eq!(winner, entries[0], "equal-entry Wall priority");
}

#[test]
fn authored_flat_full_scan_matches_the_indexed_walk() {
    let west = NodeId(1);
    let east = NodeId(2);
    let roof = NodeId(3);
    let east_cell = Cell::new(1, 0, 0);
    let wall_id = BoundaryId(1);
    let wall = Obstruction::AuthoredBoundary(east_cell.edge(Side::East), wall_id);
    let floor = |id| Obstruction::Surface(SurfaceRef::Floor(id));
    let key = LinkId::Neighbor(west, east);
    let link = Link {
        from: west,
        to: east,
        travel: Travel::Walk,
    };

    for (case, wall_thickness_mm, roof_level, expected_mm) in [
        (
            "roof before wall",
            600,
            5,
            [Some(1_950), None, None, Some(250)],
        ),
        ("roof grazes head", 600, 9, [Some(1_950), None, None, None]),
        ("roof and wall graze", 500, 9, [None; 4]),
    ] {
        let dimensions = Dimensions {
            cell_mm: 2_000,
            wall_height_mm: 3_000,
            wall_thickness_mm,
            elevation_mm: 200,
            body_width_mm: 1_500,
            body_height_mm: 1_800,
            ..Dimensions::default()
        };
        let authored = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dimensions),
                Edit::SetExteriorWalls(false),
                Edit::Paint(west, Cell::new(0, 0, 0)),
                Edit::Paint(east, east_cell),
                Edit::Paint(roof, Cell::new(1, 0, roof_level)),
                Edit::SetBoundary(
                    east,
                    Side::East,
                    Boundary {
                        id: wall_id,
                        kind: BoundaryKind::Wall,
                    },
                ),
            ])
            .expect("valid authored flat walk and overhead floor");

        // Author the reference boxes, in boundary-then-floor order, without asking
        // the compiler for solids, the index for candidates or contact for hits.
        let cell = i64::from(dimensions.cell_mm);
        let half_wall = i64::from(dimensions.wall_thickness_mm) / 2;
        let roof_y = i64::from(roof_level) * i64::from(dimensions.elevation_mm);
        // The only upper floor is in the wall's supporting East column.
        // Derive its cap directly from these authored integers, not compiled geometry.
        let wall_top = i64::from(dimensions.wall_height_mm).min(roof_y);
        let boxes = [
            (
                wall,
                [2 * cell - half_wall, 0, 0],
                [2 * cell + half_wall, wall_top, cell],
            ),
            (floor(west), [0, 0, 0], [cell, 0, cell]),
            (floor(east), [cell, 0, 0], [2 * cell, 0, cell]),
            (floor(roof), [cell, roof_y, 0], [2 * cell, roof_y, cell]),
        ];
        let from = [cell / 2, 0, cell / 2];
        let to = [3 * cell / 2, 0, cell / 2];
        let length = to[0] - from[0];
        let width = i64::from(dimensions.body_width_mm);
        let height = i64::from(dimensions.body_height_mm);

        // Only X moves and every face crossing is at a whole millimetre here.
        // Inspect each cell of travel at its midpoint, in doubled millimetres.
        // This gives the exact infimum of strict overlap, not a step simulation.
        let distances: [Option<i64>; 4] = std::array::from_fn(|rank| {
            let (_, low, high) = boxes[rank];
            (0..length).find(|&d| {
                let x2 = 2 * (from[0] + d) + 1;
                let z2 = 2 * from[2];
                x2 + width > 2 * low[0]
                    && x2 - width < 2 * high[0]
                    && from[1] + height > low[1]
                    && from[1] < high[1]
                    && z2 + width > 2 * low[2]
                    && z2 - width < 2 * high[2]
            })
        });
        assert_eq!(distances, expected_mm, "{case}: authored distances");

        let (compiled, trace) = observe(Some(IndexTrace::default()), || authored.compile());
        assert_eq!(
            trace.slabs,
            boxes.map(|(source, low, high)| (
                source,
                Block {
                    min: low.map(|mm| mm as f64),
                    max: high.map(|mm| mm as f64),
                },
            )),
            "{case}: complete raw solid list"
        );
        assert_eq!(compiled.links().get(&key), Some(&link), "{case}");
        let index = trace.index.expect("requested indexed receipt");
        let mut outbound = index
            .segments
            .iter()
            .filter(|row| row.walk.is_some_and(|(id, _)| id == key));
        let row = outbound.next().expect("missing outbound sweep leg");
        assert!(
            outbound.next().is_none(),
            "{case}: more than one outbound leg"
        );
        assert_eq!(row.walk, Some((key, link)), "{case}");
        assert_eq!(
            row.segment,
            Segment {
                query: Some(Query::Sweep),
                from: from.map(|mm| mm as f64),
                to: to.map(|mm| mm as f64),
            },
            "{case}: authored walk endpoints"
        );
        assert_eq!(row.used_index, Some(true), "{case}: expected the index");

        // These four boxes are all distinct, so only here is rank also the
        // compact Rust slot. Compare unique hits, allowing repeated visits.
        let expected_hits: [Option<ContactEntry>; 4] = std::array::from_fn(|rank| {
            distances[rank].map(|distance| ContactEntry {
                enter: distance as f64 / length as f64,
                slot: rank,
                source: boxes[rank].0,
            })
        });
        let mut hits = [None; 4];
        for &(_, hit) in &row.hits {
            let slot = hits
                .get_mut(hit.slot)
                .expect("hit outside the authored list");
            if let Some(previous) = slot.replace(hit) {
                assert_eq!(previous, hit, "{case}: inconsistent repeated hit");
            }
        }

        let winner = distances
            .into_iter()
            .enumerate()
            .filter_map(|(rank, distance)| distance.map(|mm| (mm, rank)))
            .min()
            .and_then(|(_, rank)| expected_hits[rank]);
        assert_eq!(row.winner, winner, "{case}: first contact");
        let traversal = winner.map_or(Traversal::Walk, |hit| Traversal::Blocked(hit.source));
        assert_eq!(compiled.traversal(key), Some(&traversal), "{case}");
        assert_eq!(hits, expected_hits, "{case}: all unique indexed hits");
    }
}

// Fixed correspondence to #311 (verification/ordinary-step-headroom-162):
// compare the already checked model answers with the actual ordinary compiler
// and its first-contact trace, not with a second Rust contact calculation.
#[test]
fn ordinary_step_headroom_matches_fixed_bend_observations() {
    use crate::layout::{LayoutEdit, Surface, SurfaceId};
    use crate::spatial::Elevation;

    const UNIT_MM: f64 = 500.0;
    let low = NodeId(11);
    let high = NodeId(37);
    let roof_id = SurfaceId(7); // model obstacle tag 7
    let roof_cause = Obstruction::Surface(SurfaceRef::Custom(roof_id));
    let floor = |id| Obstruction::Surface(SurfaceRef::Floor(id));
    let dimensions = Dimensions {
        body_width_mm: 1_000,
        body_height_mm: 1_000,
        eye_mm: 900,
        ..Dimensions::default()
    };
    // One model unit is a quarter of a 2,000 mm cell, a half body width,
    // and two stored whole elevations at 250 mm each. No input is rounded.
    assert_eq!(f64::from(dimensions.cell_mm), 4.0 * UNIT_MM);
    assert_eq!(f64::from(dimensions.body_width_mm), 2.0 * UNIT_MM);
    assert_eq!(f64::from(dimensions.body_height_mm), 2.0 * UNIT_MM);
    assert_eq!(f64::from(dimensions.elevation_mm), UNIT_MM / 2.0);
    let low_cell = Cell::new(0, 0, 2);
    let high_cell = Cell::new(1, 0, 8);
    // The #311 ordered X/Y/X route, before asking Rust for its compiled path.
    let up =
        [[2., 1., 2.], [3., 1., 2.], [3., 4., 2.], [6., 4., 2.]].map(|p| p.map(|u| u * UNIT_MM));
    let mut down = up;
    down.reverse();

    // (roof underside in model units, first (leg, distance) up/down).
    for (case, roof_units, first_up, first_down) in [
        ("head touch", 6_i16, None, None),
        ("one-unit overlap", 5, Some((1, 2.0)), Some((0, 1.0))),
    ] {
        let roof = Surface {
            min: [3, 1],
            max: [4, 3],
            level: Elevation::from_level(roof_units * 2),
        };
        let roof_y = f64::from(roof_units) * UNIT_MM;
        let authored = Dungeon::default()
            .edited(&[
                Edit::SetDimensions(dimensions),
                Edit::SetExteriorWalls(false),
                Edit::Paint(low, low_cell),
                Edit::Paint(high, high_cell),
                Edit::SetStart(Some(low)),
                Edit::Layout(LayoutEdit::SetSubdivisions(4)),
                Edit::Layout(LayoutEdit::AddSurface(roof_id, roof)),
            ])
            .expect("valid authored Step and custom roof");
        assert_eq!(authored.dimensions(), dimensions);
        assert_eq!(authored.floors().len(), 2);
        assert_eq!(authored.floors().get(&low), Some(&low_cell));
        assert_eq!(authored.floors().get(&high), Some(&high_cell));
        assert_eq!(authored.start(), Some(low));
        assert_eq!(authored.layout().subdivisions(), 4);
        assert_eq!(authored.layout().custom_surfaces().len(), 1);
        assert_eq!(
            authored.layout().custom_surfaces().get(&roof_id),
            Some(&roof)
        );
        assert!(!authored.exterior_walls());
        assert!(authored.boundaries().is_empty());
        assert!(authored.transitions().is_empty());
        assert!(authored.smooth_uphill_tiles().next().is_none());

        let (compiled, trace) = observe(Some(IndexTrace::default()), || authored.compile());
        assert_eq!(compiled.floors(), authored.floors());
        assert_eq!(compiled.dimensions(), dimensions);
        assert!(compiled.boundaries().is_empty());
        assert!(compiled.ramps().is_empty());
        assert!(compiled.allows_ordinary_step(low_cell.level, high_cell.level));
        assert_eq!(compiled.links().len(), 2, "{case}: complete graph");
        assert_eq!(compiled.traversals().len(), 2, "{case}: verdicts");

        // Rust supplies its two supporting floor planes as well as the roof.
        // They cannot penetrate the body on these four queries: the lower
        // plane is at/below the feet; during the lift the upper plane only
        // touches the front face, and then is at the feet on the crest.
        // #311's roof has positive thickness (500 mm here), whereas Rust
        // custom surfaces are planes. The maximum foot y is 2,000 mm, below
        // either roof underside, so the roof's upper face is irrelevant for
        // these queries. This is not a general plane/slab equivalence.
        assert_eq!(
            trace.slabs,
            [
                (
                    floor(low),
                    Block {
                        min: [0., 500., 0.],
                        max: [2_000., 500., 2_000.]
                    }
                ),
                (
                    floor(high),
                    Block {
                        min: [2_000., 2_000., 0.],
                        max: [4_000., 2_000., 2_000.]
                    }
                ),
                (
                    roof_cause,
                    Block {
                        min: [1_500., roof_y, 500.],
                        max: [2_000., roof_y, 1_500.]
                    }
                ),
            ],
            "{case}: complete raw solid list"
        );
        let index = trace.index.expect("requested ordinary collision receipt");

        // Each endpoint must be independently standable, not merely linked.
        assert!(compiled.obstructed_floors().is_empty(), "{case}");
        let standing: Vec<_> = index
            .segments
            .iter()
            .filter(|row| row.walk.is_none())
            .collect();
        assert_eq!(standing.len(), 2, "{case}: complete standing observations");
        for (id, point) in [(low, up[0]), (high, up[3])] {
            let row = standing
                .iter()
                .find(|row| row.segment.from == point)
                .expect("standing query at authored center");
            assert_eq!(
                row.segment,
                Segment {
                    query: Some(Query::Standing),
                    from: point,
                    to: point
                }
            );
            assert!(
                row.winner.is_none() && row.hits.is_empty(),
                "{case}: standing contact"
            );
            assert_eq!(
                compiled.standing_center(id),
                Some(point.map(|mm| mm / 1_000.0))
            );
            assert_eq!(compiled.try_preview_at(id).unwrap().current(), id);
        }

        for (from, to, points, first) in [(low, high, up, first_up), (high, low, down, first_down)]
        {
            let key = LinkId::Neighbor(from, to);
            let stored = Link {
                from,
                to,
                travel: Travel::Walk,
            };
            assert_eq!(compiled.links().get(&key), Some(&stored));
            let metres = points.map(|p| p.map(|mm| mm / 1_000.0));
            assert_eq!(compiled.walk_route(key).unwrap().points(), &metres);
            let rows: Vec<_> = index
                .segments
                .iter()
                .filter(|row| row.walk.is_some_and(|(id, _)| id == key))
                .collect();
            // Rust exits on the first blocked leg. The complete planned route
            // is asserted above; do not invent contact observations for the
            // later legs that Rust does not visit in the overlap case.
            assert_eq!(
                rows.len(),
                first.map_or(3, |(leg, _)| leg + 1),
                "{case}: {key:?} observed prefix"
            );
            for (leg, row) in rows.into_iter().enumerate() {
                assert_eq!(row.walk, Some((key, stored)));
                assert_eq!(
                    row.segment,
                    Segment {
                        query: Some(Query::Sweep),
                        from: points[leg],
                        to: points[leg + 1]
                    }
                );
                assert!(row.used_index.is_some(), "{case}: no contact search");
                let expected = first.filter(|(expected_leg, _)| *expected_leg == leg).map(
                    |(_, distance_units)| {
                        // Rust reports the rounded f64 entry fraction, not
                        // an integer distance. This fixture has integer-mm
                        // leg lengths with the expected fractions 2/3, 1/3.
                        let leg_mm: f64 = (0..3)
                            .map(|axis| (points[leg + 1][axis] - points[leg][axis]).abs())
                            .sum();
                        ContactEntry {
                            enter: distance_units * UNIT_MM / leg_mm,
                            // Actual slot 2 follows the two distinct floor
                            // planes; rank 0 in the Bend scene is its sole
                            // obstacle #7, not Rust's compact slot 0.
                            slot: 2,
                            source: roof_cause,
                        }
                    },
                );
                assert_eq!(
                    row.winner, expected,
                    "{case}: {key:?} first contact leg {leg}"
                );
                if let Some(entry) = expected {
                    // A winner must be observed, with no hidden alternative
                    // obstacle. Repeated visits to the same slot are normal.
                    assert!(!row.hits.is_empty());
                    assert!(row.hits.iter().all(|(_, hit)| *hit == entry));
                } else {
                    assert!(row.hits.is_empty(), "{case}: {key:?} no hits on leg {leg}");
                }
            }

            let verdict = first.map_or(Traversal::Walk, |_| Traversal::Blocked(roof_cause));
            assert_eq!(compiled.traversal(key), Some(&verdict));
            let mut preview = compiled.try_preview_at(from).unwrap();
            assert_eq!(preview.current(), from);
            match first {
                None => {
                    assert_eq!(preview.try_follow(key, |_| true), Ok(()));
                    assert_eq!(preview.current(), to);
                    assert_eq!(
                        preview.try_follow(LinkId::Neighbor(to, from), |_| true),
                        Ok(())
                    );
                    assert_eq!(preview.current(), from);
                }
                Some(_) => {
                    assert_eq!(
                        preview.try_follow(key, |_| true),
                        Err(FollowError::Blocked(roof_cause))
                    );
                    assert_eq!(preview.current(), from, "{case}: retained origin");
                }
            }
            assert!(std::ptr::eq(preview.revision, &compiled));
        }
    }
}

// Two noncoincident authored surfaces have exactly equal entry on one ordinary
// Walk. Their compact slots, not the order the index visits them, decide the
// winner. Reversing an import's record Vec does not change this authored map.
#[test]
fn ordinary_same_kind_tie_keeps_first_slot_in_both_record_orders() {
    use crate::layout::{LayoutEdit, Surface, SurfaceId};
    use crate::spatial::Elevation;
    use std::collections::BTreeMap;

    const WEST: NodeId = NodeId(11);
    const EAST: NodeId = NodeId(23);
    const NARROW: SurfaceId = SurfaceId(7);
    const WIDE: SurfaceId = SurfaceId(43);
    let dimensions = Dimensions {
        cell_mm: 2_000,
        body_width_mm: 500,
        body_height_mm: 1_800,
        wall_height_mm: 3_000,
        elevation_mm: 250,
        ..Dimensions::default()
    };
    let narrow = Surface {
        min: [6, 2],
        max: [10, 6],
        level: Elevation::from_level(6),
    };
    let wide = Surface {
        min: [6, 2],
        max: [10, 264],
        level: Elevation::from_level(5),
    };
    let authored = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dimensions),
            Edit::SetExteriorWalls(false),
            Edit::Layout(LayoutEdit::SetSubdivisions(8)),
            Edit::Paint(WEST, Cell::new(0, 0, 0)),
            Edit::Paint(EAST, Cell::new(1, 0, 0)),
            Edit::SetStart(Some(WEST)),
            Edit::Layout(LayoutEdit::AddSurface(NARROW, narrow)),
            Edit::Layout(LayoutEdit::AddSurface(WIDE, wide)),
        ])
        .expect("two ordinary floors and two distinct authored roofs");
    let records = authored.records();
    let mut reversed_records = records.clone();
    let surfaces = &mut reversed_records.layout.surfaces;
    assert_eq!(surfaces.as_slice(), &[(NARROW, narrow), (WIDE, wide)]);
    surfaces.reverse();
    assert_eq!(surfaces.as_slice(), &[(WIDE, wide), (NARROW, narrow)]);
    let reordered = Dungeon::from_records(&reversed_records).expect("valid reordered records");
    assert_eq!(
        reordered.records(),
        records,
        "same canonical authored state"
    );

    // A separate authored input differs along only one axis. With min X one
    // subgrid unit later, the earlier-slot roof now loses the outbound contact
    // comparison; its unchanged far X face still ties for the reverse Walk.
    let mut shifted_records = records.clone();
    let surfaces = &mut shifted_records.layout.surfaces;
    assert_eq!(surfaces[0], (NARROW, narrow));
    surfaces[0].1.min[0] = 7;
    let shifted = Dungeon::from_records(&shifted_records).expect("valid shifted roof");
    assert_eq!(shifted.records(), shifted_records);

    let floor = |id| Obstruction::Surface(SurfaceRef::Floor(id));
    let narrow_cause = Obstruction::Surface(SurfaceRef::Custom(NARROW));
    let wide_cause = Obstruction::Surface(SurfaceRef::Custom(WIDE));
    let west_mm = [1_000.0, 0.0, 1_000.0];
    let east_mm = [3_000.0, 0.0, 1_000.0];
    let expected_links = BTreeMap::from([(WEST, EAST), (EAST, WEST)].map(|(from, to)| {
        (
            LinkId::Neighbor(from, to),
            Link {
                from,
                to,
                travel: Travel::Walk,
            },
        )
    }));
    let mut canonical_winners = None;
    for (case, dungeon, narrow_min_x, outbound_fraction, outbound_narrow_wins) in [
        ("canonical", authored, 1_500.0, 0.125, true),
        ("reversed records", reordered, 1_500.0, 0.125, true),
        ("shifted min X", shifted, 1_750.0, 0.25, false),
    ] {
        let expected_slabs = [
            (
                floor(WEST),
                Block {
                    min: [0.0, 0.0, 0.0],
                    max: [2_000.0, 0.0, 2_000.0],
                },
            ),
            (
                floor(EAST),
                Block {
                    min: [2_000.0, 0.0, 0.0],
                    max: [4_000.0, 0.0, 2_000.0],
                },
            ),
            (
                narrow_cause,
                Block {
                    min: [narrow_min_x, 1_500.0, 500.0],
                    max: [2_500.0, 1_500.0, 1_500.0],
                },
            ),
            (
                wide_cause,
                Block {
                    min: [1_500.0, 1_250.0, 500.0],
                    max: [2_500.0, 1_250.0, 66_000.0],
                },
            ),
        ];
        let (compiled, trace) = observe(Some(IndexTrace::default()), || dungeon.compile());
        assert_eq!(
            trace.slabs.as_slice(),
            expected_slabs.as_slice(),
            "{case}: complete authored solid list"
        );
        assert_eq!(compiled.links(), &expected_links, "{case}");
        assert_eq!(compiled.traversals().len(), 2, "{case}");
        assert!(compiled.obstructed_floors().is_empty(), "{case}");
        let index = trace.index.expect("requested index receipt");
        assert_eq!(
            index
                .segments
                .iter()
                .filter(|row| row.walk.is_some())
                .count(),
            2,
            "{case}: exactly two ordinary sweep legs"
        );
        let mut winners = Vec::new();
        for (from, to, start, end, narrow_fraction, narrow_wins) in [
            (
                WEST,
                EAST,
                west_mm,
                east_mm,
                outbound_fraction,
                outbound_narrow_wins,
            ),
            (EAST, WEST, east_mm, west_mm, 0.125, true),
        ] {
            let key = LinkId::Neighbor(from, to);
            let link = expected_links[&key];
            let mut rows = index
                .segments
                .iter()
                .filter(|row| row.walk.is_some_and(|(id, _)| id == key));
            let row = rows.next().expect("missing ordinary sweep leg");
            assert!(rows.next().is_none(), "{case}: extra leg {key:?}");
            assert_eq!(row.walk, Some((key, link)), "{case}");
            assert_eq!(
                row.segment,
                Segment {
                    query: Some(Query::Sweep),
                    from: start,
                    to: end,
                },
                "{case}: authored route"
            );
            assert_eq!(row.used_index, Some(true), "{case}: indexed witness");

            // The four expanded boxes differ, so the two roof slots are
            // exactly 2 and 3 in this fixture. The wide roof's expanded X
            // spans buckets 1..=2, Z 1..=34: 68 horizontal buckets exceeds
            // the 64-bucket cutoff, so slot 3 is visited before bucket slot 2.
            let narrow_box = Block {
                min: [narrow_min_x - 250.0, -300.0, 250.0],
                max: [2_750.0, 1_500.0, 1_750.0],
            };
            let wide_box = Block {
                min: [1_250.0, -550.0, 250.0],
                max: [2_750.0, 1_250.0, 66_250.0],
            };
            assert_eq!(
                row.candidates.first(),
                Some(&ContactCandidate {
                    via: ContactSource::Wide,
                    slot: 3,
                    source: wide_cause,
                    expanded: wide_box,
                }),
                "{case}: later-slot wide roof visited first"
            );
            let mut saw_narrow = false;
            for candidate in row.candidates.iter().filter(|entry| entry.slot == 2) {
                assert_eq!(candidate.source, narrow_cause, "{case}");
                assert_eq!(candidate.expanded, narrow_box, "{case}");
                assert!(matches!(candidate.via, ContactSource::Bucket(_)), "{case}");
                saw_narrow = true;
            }
            assert!(saw_narrow, "{case}: missing narrow roof candidate");

            // Entries of 250 mm / 2000 mm (tie) and 500 mm / 2000 mm
            // (shifted outbound) have exact binary representations, not a
            // general floating-point tie or stable-ID ordering guarantee.
            let narrow_hit = ContactEntry {
                enter: narrow_fraction,
                slot: 2,
                source: narrow_cause,
            };
            let wide_hit = ContactEntry {
                enter: 0.125,
                slot: 3,
                source: wide_cause,
            };
            assert_eq!(
                row.hits.first().copied(),
                Some((ContactSource::Wide, wide_hit)),
                "{case}: later-slot hit is first observed"
            );
            let mut seen = [false; 2];
            for &(via, hit) in &row.hits {
                match hit.slot {
                    2 => {
                        assert_eq!(hit, narrow_hit, "{case}");
                        assert!(matches!(via, ContactSource::Bucket(_)), "{case}");
                        seen[0] = true;
                    }
                    3 => {
                        assert_eq!(hit, wide_hit, "{case}");
                        assert_eq!(via, ContactSource::Wide, "{case}");
                        seen[1] = true;
                    }
                    _ => panic!("{case}: unexpected hit {hit:?}"),
                }
            }
            assert_eq!(seen, [true, true], "{case}: both distinct hits");

            let expected = if narrow_wins { narrow_hit } else { wide_hit };
            let winner = row.winner.expect("one selected contact");
            assert_eq!(winner, expected, "{case}: exact winner {key:?}");
            winners.push(winner);
            assert_eq!(
                compiled.traversal(key),
                Some(&Traversal::Blocked(expected.source)),
                "{case}"
            );
            let mut preview = compiled.try_preview_at(from).expect("clear endpoint");
            assert_eq!(preview.current(), from);
            assert_eq!(
                preview.try_follow(key, |_| true),
                Err(FollowError::Blocked(expected.source)),
                "{case}"
            );
            assert_eq!(preview.current(), from, "{case}: retained origin");
            assert!(std::ptr::eq(preview.revision, &compiled));
        }
        match case {
            "canonical" => canonical_winners = Some(winners),
            "reversed records" => assert_eq!(canonical_winners.as_ref(), Some(&winners)),
            _ => {}
        }
    }
}

#[test]
fn unified_boundaries_are_the_only_wall_solids_in_canonical_edge_order() {
    let (left, middle, right) = (NodeId(1), NodeId(2), NodeId(3));
    let (a, b, c) = (Cell::new(0, 0, 0), Cell::new(1, 0, 0), Cell::new(2, 0, 0));
    let (exterior, opening, shared, door) = (
        BoundaryId(41),
        BoundaryId(13),
        BoundaryId(11),
        BoundaryId(3),
    );
    // The paint preference is not a compiler input: raw floor edits leave unassigned
    // sides unassigned, and a boundary has the same identity regardless of placement.
    // Allocate the boundaries in reverse edge order to distinguish edge ordering from
    // ID and edit ordering. Read the actual raw solid list, not a second compile-derived list.
    let authored = Dungeon::default()
        .edited(&[
            Edit::SetExteriorWalls(true),
            Edit::Paint(left, a),
            Edit::Paint(middle, b),
            Edit::Paint(right, c),
            Edit::SetBoundary(
                middle,
                Side::East,
                Boundary {
                    id: door,
                    kind: BoundaryKind::Door,
                },
            ),
            Edit::SetBoundary(
                left,
                Side::East,
                Boundary {
                    id: shared,
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::SetBoundary(
                left,
                Side::North,
                Boundary {
                    id: opening,
                    kind: BoundaryKind::Opening,
                },
            ),
            Edit::SetBoundary(
                left,
                Side::West,
                Boundary {
                    id: exterior,
                    kind: BoundaryKind::Wall,
                },
            ),
        ])
        .expect("valid explicit exterior, shared wall, opening and door");
    assert!(authored.exterior_walls());
    assert_eq!(authored.boundaries().len(), 4);
    let (compiled, trace) = observe(None, || authored.compile());
    assert_eq!(
        compiled
            .boundaries()
            .iter()
            .map(|plan| (plan.edge, plan.boundary.id, plan.blocks.len()))
            .collect::<Vec<_>>(),
        [
            (a.edge(Side::West), exterior, 1),
            (a.edge(Side::North), opening, 0),
            (a.edge(Side::East), shared, 1),
            (b.edge(Side::East), door, 3),
        ]
    );
    let door_cause = Obstruction::AuthoredBoundary(b.edge(Side::East), door);
    assert_eq!(
        trace
            .slabs
            .iter()
            .map(|(cause, _)| *cause)
            .collect::<Vec<_>>(),
        [
            Obstruction::AuthoredBoundary(a.edge(Side::West), exterior),
            Obstruction::AuthoredBoundary(a.edge(Side::East), shared),
            door_cause,
            door_cause,
            door_cause,
            Obstruction::Surface(SurfaceRef::Floor(left)),
            Obstruction::Surface(SurfaceRef::Floor(middle)),
            Obstruction::Surface(SurfaceRef::Floor(right)),
        ]
    );
    assert_eq!(
        trace.slabs[0].1,
        Block {
            min: [-100., 0., 0.],
            max: [100., 3_000., 2_000.]
        }
    );
    assert_eq!(
        trace.slabs[1].1,
        Block {
            min: [1_900., 0., 0.],
            max: [2_100., 3_000., 2_000.]
        }
    );
    assert!(!compiled
        .links()
        .contains_key(&LinkId::Neighbor(left, middle)));
    assert!(!compiled
        .links()
        .contains_key(&LinkId::Neighbor(middle, left)));
    for (from, to) in [(middle, right), (right, middle)] {
        let link = LinkId::Neighbor(from, to);
        assert_eq!(compiled.links()[&link].travel, Travel::Door(door));
        assert_eq!(compiled.traversal(link), Some(&Traversal::Walk));
    }
    let preference_off = authored.edited(&[Edit::SetExteriorWalls(false)]).unwrap();
    assert!(!preference_off.exterior_walls());
    assert_eq!(authored.boundaries(), preference_off.boundaries());
    let (compiled_off, trace_off) = observe(None, || preference_off.compile());
    assert_eq!(compiled_off, compiled);
    assert_eq!(trace_off.slabs, trace.slabs);
}
