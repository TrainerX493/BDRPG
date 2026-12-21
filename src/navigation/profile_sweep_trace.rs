//! Observe the actual profiled sweeps for one directed link during compilation.
use super::exact::{Fraction, Point};
use super::{CompiledMap, Link, LinkId, Obstruction, Travel, Traversal};
use crate::dungeon::{Dungeon, Edit, NodeId};
use crate::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use crate::metrics::Dimensions;
use crate::spatial::{Cell, Elevation};
use std::cell::RefCell;
use std::cmp::Ordering;

struct Sweep {
    link: Link,
    a: Point,
    b: Point,
    den: i128,
    clip: [Fraction; 2],
    obstruction: Option<Obstruction>,
}

struct Capture {
    target: LinkId,
    active: Option<Link>,
    sweeps: Vec<Sweep>,
}

thread_local! {
    static CAPTURE: RefCell<Option<Capture>> = const { RefCell::new(None) };
}

pub(super) struct WalkScope;

pub(super) fn walk(id: LinkId, link: Link) -> Option<WalkScope> {
    CAPTURE.with(|slot| {
        let mut slot = slot.borrow_mut();
        let capture = slot.as_mut().filter(|capture| capture.target == id)?;
        assert!(capture.active.replace(link).is_none());
        Some(WalkScope)
    })
}

impl Drop for WalkScope {
    fn drop(&mut self) {
        CAPTURE.with(|slot| {
            if let Some(capture) = slot.borrow_mut().as_mut() {
                capture.active = None;
            }
        });
    }
}

pub(super) fn clipped_segment(
    a: Point,
    b: Point,
    den: i128,
    clip: [Fraction; 2],
    obstruction: Option<Obstruction>,
) {
    CAPTURE.with(|slot| {
        if let Some(capture) = slot.borrow_mut().as_mut() {
            if let Some(link) = capture.active {
                capture.sweeps.push(Sweep {
                    link,
                    a,
                    b,
                    den,
                    clip,
                    obstruction,
                });
            }
        }
    });
}

fn compile_observed(dungeon: &Dungeon, target: LinkId) -> (CompiledMap, Vec<Sweep>) {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            CAPTURE.with(|slot| {
                let _ = slot.take();
            });
        }
    }

    CAPTURE.with(|slot| {
        let mut slot = slot.borrow_mut();
        assert!(slot.is_none(), "profile sweep observer already active");
        *slot = Some(Capture {
            target,
            active: None,
            sweeps: Vec::new(),
        });
    });
    let _reset = Reset;
    let compiled = dungeon.compile();
    let capture = CAPTURE.with(|slot| slot.take().expect("active profile sweep observer"));
    assert!(capture.active.is_none(), "directed sweep context leaked");
    (compiled, capture.sweeps)
}

const TOE: NodeId = NodeId(11);
const TURN: NodeId = NodeId(27);
const CREST: NodeId = NodeId(43);
const LANDING: NodeId = NodeId(61);
const TARGET: LinkId = LinkId::Neighbor(TURN, LANDING);
const SOUTH_WALK: Link = Link {
    from: TURN,
    to: LANDING,
    travel: Travel::Walk,
};
const SUBDIVISIONS: u16 = 4;

fn cell(x: i32, z: i32, ticks: i32) -> Cell {
    Cell {
        x,
        z,
        level: Elevation::from_tenths(ticks).unwrap(),
    }
}

fn two_pitch_side_landing() -> Dungeon {
    // Match the four authored rows of tests/graded_pitch_landing.rs, but
    // observe only the side departure through the actual compiler.
    Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                elevation_mm: 250,
                body_width_mm: 500,
                body_height_mm: 1_800,
                step_mm: 250,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(false),
            Edit::Layout(LayoutEdit::SetSubdivisions(SUBDIVISIONS)),
            Edit::Paint(TOE, cell(0, 0, 0)),
            Edit::Paint(TURN, cell(1, 0, 6)),
            Edit::Paint(CREST, cell(2, 0, 10)),
            Edit::Paint(LANDING, cell(1, 1, 6)),
            Edit::SetSmoothUphill(TOE, true),
            Edit::SetSmoothUphill(TURN, true),
        ])
        .expect("valid two-pitch side landing")
}

/// A position expressed in exact tenths of a millimetre, not public metres.
#[derive(Clone, Copy, Debug)]
struct Position {
    numerator: Point,
    denominator: i128,
}

impl Position {
    fn mm10(numerator: Point) -> Self {
        Self {
            numerator,
            denominator: 1,
        }
    }

    fn cmp_axis(&self, other: &Self, axis: usize) -> Ordering {
        (self.numerator[axis] * other.denominator).cmp(&(other.numerator[axis] * self.denominator))
    }
}

impl PartialEq for Position {
    fn eq(&self, other: &Self) -> bool {
        (0..3).all(|axis| self.cmp_axis(other, axis) == Ordering::Equal)
    }
}

impl Sweep {
    fn clipped_ends(&self) -> [Position; 2] {
        let [lo, hi] = self.clip;
        assert!(lo.1 > 0 && hi.1 > 0 && lo <= hi && hi <= Fraction::ONE);
        assert!(self.den > 0);
        let density = i128::from(SUBDIVISIONS);
        // x/z are in mm * density; y is in tenths of a mm * den.
        // Interpolate the raw endpoints at each actual clip parameter.
        self.clip.map(|Fraction(n, d)| {
            let n = i128::try_from(n).unwrap();
            let d = i128::try_from(d).unwrap();
            let [x, y, z] = std::array::from_fn(|i| self.a[i] * (d - n) + self.b[i] * n);
            Position {
                numerator: [x * 10 * self.den, y * density, z * 10 * self.den],
                denominator: d * self.den * density,
            }
        })
    }
}

#[test]
fn compiled_profile_sweep_clears_the_exact_side_landing_transfer() {
    let (compiled, sweeps) = compile_observed(&two_pitch_side_landing(), TARGET);
    assert_eq!(compiled.links().get(&TARGET), Some(&SOUTH_WALK));
    assert_eq!(compiled.traversal(TARGET), Some(&Traversal::Walk));

    let mut path = Vec::new();
    let mut previous_heading = None;
    for sweep in sweeps {
        assert_eq!(sweep.link, SOUTH_WALK);
        assert_eq!(sweep.obstruction, None, "a target sweep did not clear");
        let [a, b] = sweep.clipped_ends();
        if let Some(last) = path.last() {
            assert_eq!(*last, a, "gap between successive swept legs");
        } else {
            path.push(a);
        }
        let heading: [_; 3] = std::array::from_fn(|axis| b.cmp_axis(&a, axis));
        match heading
            .iter()
            .filter(|&&step| step != Ordering::Equal)
            .count()
        {
            0 => continue,
            1 => {}
            _ => panic!("expected cardinal motion or a vertical transfer: {a:?} to {b:?}"),
        }
        // A straight leg can split when lower support enters the footprint
        // at z=1750 mm. Only keep semantic turns, never bucket/leg counts.
        if previous_heading == Some(heading) {
            *path.last_mut().unwrap() = b;
        } else {
            path.push(b);
            previous_heading = Some(heading);
        }
    }

    // At x=3000 the east edge of the 500 mm body stands 12.5 mm above
    // TURN's 150 mm floor: 250 mm * (250 - 150) / 2000. That high support
    // ends when the trailing edge clears z=2000, at center z=2250.
    // Clip fractions only choose geometric endpoints, not support open/closed flags.
    let expected = [
        [30_000, 1_625, 10_000],
        [30_000, 1_625, 22_500],
        [30_000, 1_500, 22_500],
        [30_000, 1_500, 30_000],
    ]
    .map(Position::mm10);
    assert_eq!(path.as_slice(), expected.as_slice());

    let mut preview = compiled.try_preview_at(TURN).expect("standable origin");
    assert!(preview.follow(TARGET));
    assert_eq!(preview.current(), LANDING);
    assert!(compiled.try_preview_at(LANDING).is_ok());
}

#[test]
fn side_landing_roof_blocks_the_high_sweep_without_blocking_standing() {
    const ROOF: SurfaceId = SurfaceId(1);
    let with_roof = two_pitch_side_landing()
        .edited(&[Edit::Layout(LayoutEdit::AddSurface(
            ROOF,
            Surface {
                // 500 mm per subgrid unit: x=2500..3500, z=1500..2000.
                min: [5, 3],
                max: [7, 4],
                level: Elevation::from_tenths(10).unwrap(),
            },
        ))])
        .expect("valid isolated roof");
    let (compiled, sweeps) = compile_observed(&with_roof, TARGET);
    let roof = Obstruction::Surface(SurfaceRef::Custom(ROOF));
    assert_eq!(compiled.links().get(&TARGET), Some(&SOUTH_WALK));
    assert_eq!(compiled.traversal(TARGET), Some(&Traversal::Blocked(roof)));

    let first_blocked = sweeps
        .into_iter()
        .find(|sweep| sweep.obstruction.is_some())
        .expect("roof must obstruct an actual clipped target sweep");
    assert_eq!(first_blocked.link, SOUTH_WALK);
    assert_eq!(first_blocked.obstruction, Some(roof));

    // The high route reaches the roof when its leading edge passes z=1500
    // (center z=1250); at either standing pose the roof is outside the body.
    // The query returns only the identity, not an observed contact fraction.
    let entry = Position::mm10([30_000, 1_625, 12_500]);
    let [a, b] = first_blocked.clipped_ends();
    for axis in [0, 1] {
        assert_eq!(a.cmp_axis(&entry, axis), Ordering::Equal);
        assert_eq!(b.cmp_axis(&entry, axis), Ordering::Equal);
    }
    assert_ne!(a.cmp_axis(&entry, 2), Ordering::Greater);
    assert_eq!(b.cmp_axis(&entry, 2), Ordering::Greater);

    let mut preview = compiled.try_preview_at(TURN).expect("standable origin");
    assert!(compiled.try_preview_at(LANDING).is_ok());
    assert!(!preview.follow(TARGET));
    assert_eq!(preview.current(), TURN);
}
