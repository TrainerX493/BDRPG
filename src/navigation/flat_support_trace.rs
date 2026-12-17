//! Opt-in receipt for the ordinary two-floor unit test, in the kernel's raw units.
use super::{Block, LinkId, Obstruction, Point, Travel, Traversal};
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

#[derive(Debug, PartialEq)]
struct Segment {
    query: Option<Query>,
    from: Point,
    to: Point,
}

#[derive(Default)]
struct Trace {
    query: Option<Query>,
    slabs: Vec<(Obstruction, Block)>,
    segments: Vec<Segment>,
}

thread_local! {
    static ACTIVE: RefCell<Option<Trace>> = const { RefCell::new(None) };
}

fn with_active<T>(f: impl FnOnce(&mut Trace) -> T) -> Option<T> {
    ACTIVE.with(|active| active.borrow_mut().as_mut().map(f))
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
        trace.segments.push(Segment {
            query: trace.query,
            from,
            to,
        });
    });
}

fn observe<T>(f: impl FnOnce() -> T) -> (T, Trace) {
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
        *slot = Some(Trace::default());
    });
    let _reset = Reset;
    let observed = f();
    let trace = ACTIVE.with(|active| active.take().expect("active flat support observer"));
    (observed, trace)
}

#[test]
fn passes_authored_flat_slabs_and_feet_to_collision() {
    const C: u32 = 2_401;
    const BODY: u32 = 1_201;
    const Q: u32 = 251;
    const LEVEL: i16 = -3;
    let west = (NodeId(31), [-7, 11]);
    let east = (NodeId(47), [-6, 11]);
    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: C,
                body_width_mm: BODY,
                elevation_mm: Q,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Paint(west.0, Cell::new(west.1[0], west.1[1], LEVEL)),
            Edit::Paint(east.0, Cell::new(east.1[0], east.1[1], LEVEL)),
        ])
        .expect("valid two-floor fixture");

    // Calculate from authored cells and physical dimensions. Do not read the
    // layout, compiled block list, route builder, or returned pose as an oracle.
    let width = i64::from(C);
    let y = (i64::from(LEVEL) * i64::from(Q)) as f64;
    let block = |[x, z]: [i32; 2]| {
        let x = i64::from(x) * width;
        let z = i64::from(z) * width;
        Block {
            min: [x as f64, y, z as f64],
            max: [(x + width) as f64, y, (z + width) as f64],
        }
    };
    let feet = |[x, z]: [i32; 2]| {
        let middle = |coord| ((2 * i64::from(coord) + 1) * width) as f64 / 2.0;
        [middle(x), y, middle(z)]
    };
    let (compiled, trace) = observe(|| map.compile());

    // Establish the normal public behavior before looking at the private
    // receipt, so a mutation can't mistake refusal to move for loss of support.
    for (from, to) in [(west, east), (east, west)] {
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

    assert!(
        trace.query.is_none(),
        "collision query tag was not restored"
    );
    assert_eq!(
        trace.slabs.len(),
        2,
        "raw emission must contain only two slabs"
    );
    for (id, cell) in [west, east] {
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
        (west, west, Query::Standing),
        (east, east, Query::Standing),
        (west, east, Query::Sweep),
        (east, west, Query::Sweep),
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
