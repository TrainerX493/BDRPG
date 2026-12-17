//! Opt-in receipt for the ordinary two-floor unit test, in the kernel's raw units.
use super::{Block, CompiledMap, Link, LinkId, Obstruction, Point, Travel, Traversal};
use crate::dungeon::{Dungeon, Edit, NodeId};
use crate::layout::SurfaceRef;
use crate::metrics::Dimensions;
use crate::spatial::Cell;
use std::cell::RefCell;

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

#[derive(Debug)]
struct IndexedSegment {
    segment: Segment,
    walk: Option<(LinkId, Link)>,
    used_index: Option<bool>,
    candidates: Vec<ContactCandidate>,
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
