//! Both collision searches against the signed First Contact model (#95), on scenes full
//! of ties and grazes (#97). `scenes.txt` holds the model's own answers. How to make them
//! again: verification/production-97/README.md.
//!
//! The model knows nothing about buckets, wide solids, repeated solids or rounding.
use super::{contact as entry_fraction, Collision, Grid, Solids};
use crate::dungeon::BoundaryId;
use crate::metrics::Dimensions;
use crate::navigation::{exact, Block, Obstruction, Point};
use crate::spatial::{Cell, Side};
use scene::{contacts, label, Contact, Place, Query, Random, Scene, Solid};

#[path = "../../../tests/common/bend_scene.rs"]
mod scene;

const ANSWERS: &str = include_str!("../../../verification/production-97/scenes.txt");
/// Random ones. Two made by hand follow.
const SCENES: usize = 3_000;

/// A scene in half millimeters and tenths of a millimeter, and how the kernel holds it.
struct Case {
    scene: Scene,
    dimensions: Dimensions,
    /// Where the scene is. The model isn't told.
    away: Place,
    /// How finely the exact search divides a Tile Space.
    subdivisions: u16,
}

/// Positions are whole steps of a coarse lattice, so faces often meet exactly.
struct Lattice {
    steps: Place,
    count: u64,
}

impl Lattice {
    /// A corner, or a foot position, which can also be up to `margin` steps outside.
    fn place(&self, r: &mut Random, margin: u64) -> Place {
        let mut at = |axis: usize, count, margin| {
            (r.below(count + 2 * margin) as i128 - i128::from(margin)) * self.steps[axis]
        };
        [
            at(0, self.count, margin),
            at(1, 4, margin.min(1)),
            at(2, self.count, margin),
        ]
    }

    fn solid(&self, r: &mut Random, tag: usize) -> Solid {
        let low = self.place(r, 0);
        // Half are slabs without height.
        let steps = [1 + r.below(4), r.below(4).saturating_sub(1), 1 + r.below(4)];
        let high = std::array::from_fn(|i| low[i] + i128::from(steps[i]) * self.steps[i]);
        Solid { tag, low, high }
    }

    fn route(&self, r: &mut Random) -> Vec<Place> {
        let mut route = vec![self.place(r, 5)];
        for _ in 0..1 + r.below(4) {
            let mut next = *route.last().unwrap();
            let axis = r.pick(&[0, 0, 1, 2, 2]);
            next[axis] = self.place(r, 5)[axis];
            // Far enough to check every solid instead of the buckets.
            if axis != 1 && r.below(6) == 0 {
                next[axis] = r.pick(&[-1, 1]) * 5_000 * self.steps[axis];
            }
            route.push(next);
        }
        route
    }
}

fn case(r: &mut Random) -> Case {
    let across = r.pick(&[1, 2, 3, 250, 500]);
    let up = r.pick(&[10, 30, 100, 2_500]);
    // Half the body's width in half millimeters is its width in millimeters.
    let body_width_mm = (across * r.pick(&[1, 1, 2, 3])) as u32;
    let body_height_mm = (up * r.pick(&[1, 2, 3])) as u32 / 10;
    let dimensions = Dimensions {
        cell_mm: body_width_mm + r.pick(&[1, across as u32, 3 * across as u32]),
        wall_height_mm: r.pick(&[1, up as u32, 10 * up as u32]),
        body_height_mm,
        body_width_mm,
        ..Dimensions::default()
    };
    let lattice = Lattice {
        steps: [across, up, across],
        count: r.pick(&[3, 6]),
    };
    let mut solids: Vec<Solid> = Vec::new();
    for tag in 0..r.below(12) as usize {
        let mut solid = lattice.solid(r, tag);
        match r.below(8) {
            0 if tag > 0 => solid = solids[r.below(tag as u64) as usize],
            // Too wide for the buckets.
            1 => {
                solid.low[0] -= 100 * across;
                solid.high[0] += 100 * across;
                solid.low[2] -= 100 * across;
                solid.high[2] += 100 * across;
            }
            _ => {}
        }
        // A door's three blocks share one source.
        solid.tag = if r.below(4) == 0 { 7 } else { 99 - 9 * tag };
        solids.push(solid);
    }
    let mut queries = vec![Query::Stand(lattice.place(r, 2))];
    // No leg, so no contact, even inside a solid.
    if r.below(8) == 0 {
        queries.push(Query::Route(vec![]));
        queries.push(Query::Route(vec![lattice.place(r, 0)]));
    }
    queries.extend((0..6).map(|_| Query::Route(lattice.route(r))));
    // The ends of the largest map with the widest Tile Spaces, in half millimeters, and
    // the highest and lowest Elevation in tenths of a millimeter.
    const END: i128 = (1 << 31) * 200_000;
    // Where positions in the exact search outgrow 64 bits, at the finest subdivisions.
    const LONG: i128 = (1 << 63) / 32_767;
    let side = |r: &mut Random| r.pick(&[0, LONG, 7, -3_000, END, -END]);
    let height = r.pick(&[0, 0, -4, 32_767 * 1_000_000, -32_768 * 1_000_000]);
    Case {
        subdivisions: [2, 65_534][solids.len() % 2],
        scene: Scene {
            half_width: body_width_mm.into(),
            height: i128::from(body_height_mm) * 10,
            solids,
            queries,
        },
        dimensions,
        away: [side(r), height, side(r)],
    }
}

/// What the random scenes have too rarely, or not at all.
fn made() -> [Case; 2] {
    let dimensions = Dimensions::default();
    let half = i128::from(dimensions.body_width_mm);
    let height = i128::from(dimensions.body_height_mm) * 10;
    let case = |solids, queries| Case {
        scene: Scene {
            half_width: half,
            height,
            solids,
            queries,
        },
        dimensions,
        away: [0; 3],
        subdivisions: 2,
    };
    let first = Solid {
        tag: 0,
        low: [0; 3],
        high: [2_000, 5_000, 2_000],
    };

    // Later solids, each larger than the first on one side only. The body stops there,
    // where it touches the first and is inside the larger one.
    let (mut solids, mut queries) = (vec![first], Vec::new());
    for side in 0..6 {
        let axis = side % 3;
        let (mut solid, mut stop) = (first, [1_000; 3]);
        solid.tag = 1 + side;
        let away = if side < 3 {
            solid.low[axis] -= 3_000;
            stop[axis] = -[half, height, half][axis];
            -9_000
        } else {
            solid.high[axis] += 3_000;
            stop[axis] = first.high[axis] + [half, 0, half][axis];
            9_000
        };
        let mut start = stop;
        start[axis] += away;
        solids.push(solid);
        queries.extend([Query::Stand(stop), Query::Route(vec![start, stop])]);
    }

    // Contacts in the last billionth of a leg, and a leg that ends where the body touches.
    let far = 1_000_000_000_000;
    let route = |axis, start, end| {
        let mut route = vec![[0; 3]; 2];
        (route[0][axis], route[1][axis]) = (start, end);
        Query::Route(route)
    };
    let mut long = vec![
        route(0, -far, 4 - half),
        route(2, -far, 4 - half),
        route(0, -far, -half),
    ];
    // One that starts inside the second solid and meets the first in its first billionth.
    let mut second = first;
    second.tag = 1;
    second.low[0] += 2_500;
    second.high[0] += 2_500;
    long.push(route(0, first.high[0] + half + 4, -far));
    [case(solids, queries), case(vec![first, second], long)]
}

fn cases() -> impl Iterator<Item = Case> {
    let mut random = Random(97);
    std::iter::from_fn(move || Some(case(&mut random)))
        .take(SCENES)
        .chain(made())
}

impl Case {
    fn far(&self, place: Place) -> Place {
        std::array::from_fn(|axis| place[axis] + self.away[axis])
    }

    fn millimeters(&self, place: Place) -> Point {
        let [x, y, z] = self.far(place);
        [x as f64 / 2.0, y as f64 / 10.0, z as f64 / 2.0]
    }

    /// The solids by tag, or numbered so that each has its own name.
    fn named(&self, own: bool) -> impl Iterator<Item = (Obstruction, Solid)> + '_ {
        self.scene.solids.iter().enumerate().map(move |(rank, s)| {
            let name = if own { rank } else { s.tag };
            (source(name), *s)
        })
    }

    fn collision(&self, own: bool) -> Collision {
        let mut solids = Solids::new(self.dimensions);
        for (source, solid) in self.named(own) {
            solids.insert_flat(source, self.block(solid));
        }
        solids.index()
    }

    fn block(&self, solid: Solid) -> Block {
        Block {
            min: self.millimeters(solid.low),
            max: self.millimeters(solid.high),
        }
    }

    fn exact(&self, own: bool) -> exact::Scene {
        let grid = exact::Grid::new(self.dimensions, self.subdivisions);
        let solids = self.named(own).map(|(source, solid)| {
            let [low, high] = [solid.low, solid.high].map(|p| self.far(p)[1] as i64);
            (source, grid.block(self.block(solid), low, high))
        });
        exact::Scene::new(grid, solids.collect())
    }

    /// The exact solver's units: millimeters times the subdivisions, and tenths over `den`.
    fn exact_place(&self, place: Place, den: i128) -> exact::Point {
        let half = i128::from(self.subdivisions / 2);
        let [x, y, z] = self.far(place);
        [half * x, y * den, half * z]
    }
}

fn source(name: usize) -> Obstruction {
    Obstruction::AuthoredBoundary(Cell::new(0, 0, 0).edge(Side::East), BoundaryId(name as u64))
}

#[derive(Debug, Default)]
struct Seen {
    clear: usize,
    blocked: usize,
    later_legs: usize,
    /// Several solids that the body meets first at the same place, after moving.
    ties: usize,
    ties_at_start: usize,
    full_scans: usize,
    wide: usize,
}

#[test]
fn both_searches_match_the_first_contact_model() {
    let mut answers = ANSWERS.lines();
    let mut seen = Seen::default();
    for case in cases() {
        let expected = contacts(&case.scene, answers.next().unwrap());
        let [by_rank, by_tag] = [true, false].map(|own| case.collision(own));
        let [exact_rank, exact_tag] = [true, false].map(|own| case.exact(own));
        seen.wide += usize::from(!by_rank.wide.is_empty());
        for (query, contact) in case.scene.queries.iter().zip(expected) {
            let what = format!("{query:?} in {:?} at {:?}", case.scene, case.away);
            let rank = contact.map(|c| source(c.rank));
            let tag = contact.map(|c| source(c.tag));
            // Heights in the exact search are fractions with one denominator.
            for den in [1, 2, 2 * i128::from(case.dimensions.cell_mm)] {
                let [first, named] = [&exact_rank, &exact_tag].map(|scene| match query {
                    Query::Stand(at) => {
                        let at = case.exact_place(*at, den);
                        scene.segment(at, at, den)
                    }
                    Query::Route(route) => {
                        let route: Vec<_> =
                            route.iter().map(|&p| case.exact_place(p, den)).collect();
                        scene.sweep(&route, den)
                    }
                });
                assert_eq!([first, named], [rank, tag], "exact, {what}");
            }
            let ask = |collision: &Collision| match query {
                Query::Stand(at) => collision.at(case.millimeters(*at)),
                Query::Route(route) => {
                    let route: Vec<_> = route.iter().map(|&p| case.millimeters(p)).collect();
                    collision.sweep(&route)
                }
            };
            assert_eq!([ask(&by_rank), ask(&by_tag)], [rank, tag], "{what}");
            let Some(contact) = contact else {
                seen.clear += 1;
                continue;
            };
            seen.blocked += 1;
            if let Query::Route(route) = query {
                check_entry(
                    &case,
                    route,
                    contact,
                    &by_rank,
                    &exact_rank,
                    &mut seen,
                    &what,
                );
            }
        }
    }
    assert_eq!(answers.next(), None);
    println!("{seen:?}");
}

/// The leg, and how far along it the body meets the solid.
fn check_entry(
    case: &Case,
    route: &[Place],
    contact: Contact,
    collision: &Collision,
    exact: &exact::Scene,
    seen: &mut Seen,
    what: &str,
) {
    let (leg, first) = (contact.leg, Some(source(contact.rank)));
    let places: Vec<_> = route.iter().map(|&p| case.millimeters(p)).collect();
    assert_eq!(collision.sweep(&places[..=leg]), None, "{what}");
    assert_eq!(collision.sweep(&places[..leg + 2]), first, "{what}");
    seen.later_legs += usize::from(leg > 0);

    let [from, to] = [route[leg], route[leg + 1]];
    let axis = (0..3).find(|&axis| from[axis] != to[axis]);
    let length = axis.map_or(1, |axis| (to[axis] - from[axis]).abs());
    // Along x and z the fraction is one correctly rounded quotient of whole numbers.
    let fraction = contact.distance as f64 / length as f64;
    let [start, end] = [places[leg], places[leg + 1]];
    let entry = |i: usize| entry_fraction(collision.solids[i].1, start, end);
    let winner = collision.solids.iter().position(|s| Some(s.0) == first);
    let entered = entry(winner.expect(what)).expect(what);
    if axis == Some(1) {
        assert!(
            (entered - fraction).abs() < 1e-6,
            "{entered} {fraction} {what}"
        );
    } else {
        assert_eq!(entered, fraction, "{what}");
    }
    let equal = (0..collision.solids.len()).filter(|&i| entry(i) == Some(entered));
    let tied = equal.count() > 1;
    seen.ties += usize::from(tied && entered > 0.0);
    seen.ties_at_start += usize::from(tied && entered == 0.0);
    let spans = collision.grid.span(start, end);
    seen.full_scans += usize::from(Grid::count(&spans) > collision.buckets.len() as u128);

    // The exact search meets nothing before that leg, nothing before that distance, and
    // this solid right after it.
    let before: Vec<_> = route[..=leg]
        .iter()
        .map(|&p| case.exact_place(p, 1))
        .collect();
    assert_eq!(exact.sweep(&before, 1), None, "exact, {what}");
    let [start, end] = [from, to].map(|p| case.exact_place(p, 1));
    let part = |n: i128, d: i128| exact::Fraction(n as u128, d as u128);
    let until = |t| exact.clipped_segment(start, end, 1, [exact::Fraction::ZERO, t]);
    let [d, l] = [contact.distance, length];
    assert_eq!(until(part(d, l)), None, "exact, {what}");
    assert_eq!(
        until(part(1_000 * d + 1, 1_000 * l)),
        first,
        "exact, {what}"
    );
}

#[test]
#[ignore = "only for making scenes.txt again"]
fn write_scenes_for_the_bend_model() {
    // Unit tests have no CARGO_TARGET_TMPDIR.
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/target/tmp");
    std::fs::create_dir_all(folder).unwrap();
    let lines = cases().map(|case| {
        let question = case.scene.text();
        format!("{} {question}\n", label(&question))
    });
    std::fs::write(format!("{folder}/scenes.txt"), lines.collect::<String>()).unwrap();
}
