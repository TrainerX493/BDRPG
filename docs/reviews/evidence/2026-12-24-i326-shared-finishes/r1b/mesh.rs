use bdrpg::dungeon::{Dungeon, Edit, Finish, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, LinkId::Neighbor, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
type V = [f64; 3];
fn mesh(map: &CompiledMap) -> Vec<Vec<V>> {
    let mut out: Vec<Vec<V>> = map
        .floor_facets()
        .iter()
        .map(|f| f.points.to_vec())
        .collect();
    let mut quad = |a: V, b: V, axis: usize, positive: bool| {
        let h = |i, j| {
            if (if axis == 0 { i } else { j }) == positive {
                b[1]
            } else {
                a[1]
            }
        };
        out.push(vec![
            [a[0], h(false, false), a[2]],
            [b[0], h(true, false), a[2]],
            [b[0], h(true, true), b[2]],
            [a[0], h(false, true), b[2]],
        ]);
    };
    let d = map.dimensions();
    let l = d.cell_meters() / 2.0;
    for (&id, &cell) in map.floors().iter() {
        if let Some(flats) = map.graded_floor_flats(id) {
            for flat in flats {
                quad(flat.min, flat.max, 0, true)
            }
        } else {
            let [x, y, z] = d.center(cell);
            quad([x - l, y, z - l], [x + l, y, z + l], 0, true);
        }
    }
    for r in map.smooth_runs() {
        let axis = if matches!(r.ascent, Side::West | Side::East) {
            0
        } else {
            2
        };
        quad(
            r.bounds.min,
            r.bounds.max,
            axis,
            matches!(r.ascent, Side::East | Side::South),
        );
    }
    out
}
fn area(p: &[V]) -> f64 {
    p.iter()
        .zip(p.iter().cycle().skip(1))
        .map(|(a, b)| a[0] * b[2] - a[2] * b[0])
        .sum::<f64>()
        .abs()
        * 0.5
}
fn clip(poly: &[V], pt: V, h: f64) -> Vec<V> {
    let mut p = poly.to_vec();
    for axis in [0, 2] {
        for sign in [-1., 1.] {
            let mut next = Vec::new();
            for (a, b) in p.iter().zip(p.iter().cycle().skip(1)) {
                let da = sign * (a[axis] - pt[axis]) - h;
                let db = sign * (b[axis] - pt[axis]) - h;
                if da <= 0. {
                    next.push(*a)
                }
                if (da < 0.) != (db < 0.) {
                    next.push(std::array::from_fn(|i| {
                        a[i] + (b[i] - a[i]) * da / (da - db)
                    }))
                }
            }
            p = next;
            if p.is_empty() {
                return p;
            }
        }
    }
    p
}
fn main() {
    let mut count = 0;
    let mut links = 0;
    let mut seed = 326u64;
    let mut next = || {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        seed >> 32
    };
    for n in 0..480 {
        let d = Dimensions {
            body_width_mm: [1, 143, 500, 907, 1000, 1301, 1851, 1999][n % 8],
            wall_thickness_mm: 1,
            step_mm: 1,
            ..Default::default()
        };
        let mut edits = vec![Edit::SetDimensions(d), Edit::SetExteriorWalls(false)];
        for k in 0..9 {
            let ticks = match n % 5 {
                0 => [0, 70, 0, 70, 0, 70, 0, 70, 0][k],
                1 => [0, 0, -70, 70, 0, -35, 35, 70, 0][k],
                _ => next() as i32 % 71,
            };
            let c = Cell {
                x: k as i32 % 3 - 1,
                z: k as i32 / 3 - 1,
                level: Elevation::from_tenths(ticks).unwrap(),
            };
            edits.push(Edit::Paint(NodeId(1 + k as u64), c));
        }
        for k in 1..=9 {
            edits.push(Edit::PaintFinish(
                NodeId(k),
                if n % 3 == 0 || next() % 4 != 0 {
                    Finish::Ramp
                } else {
                    Finish::Step
                },
            ))
        }
        let dungeon = Dungeon::default().edited(&edits).unwrap();
        let map = dungeon.compile();
        assert!(
            map.obstructed_floors().is_empty(),
            "case {n} {:?}",
            map.obstructed_floors()
        );
        let pieces = mesh(&map);
        let total = pieces.iter().map(|p| area(p)).sum::<f64>();
        assert!((total - 36.).abs() < 1e-8);
        for (&key, &verdict) in map.traversals() {
            let Neighbor(a, b) = key else { panic!() };
            assert_eq!(verdict, Traversal::Walk, "{n} {key:?} {edits:?}");
            if a > b {
                continue;
            }
            links += 1;
            let route = map.walk_route(key).unwrap();
            let pts = route.points();
            assert_eq!(pts[0], map.standing_center(a).unwrap());
            assert_eq!(pts[pts.len() - 1], map.standing_center(b).unwrap());
            assert!(pts.iter().eq(map
                .walk_route(Neighbor(b, a))
                .unwrap()
                .points()
                .iter()
                .rev()));
            for seg in pts.windows(2) {
                if seg[0][0] == seg[1][0] && seg[0][2] == seg[1][2] {
                    continue;
                }
                for f in [0.0001, 0.1234, 0.4, 0.5, 0.892, 0.9999] {
                    let pt = std::array::from_fn(|i| seg[0][i] + f * (seg[1][i] - seg[0][i]));
                    let h = d.body_width_mm as f64 / 2000.;
                    let (mut sum, mut top) = (0., f64::NEG_INFINITY);
                    for piece in &pieces {
                        let clipped = clip(piece, pt, h);
                        if !clipped.is_empty() {
                            sum += area(&clipped);
                            for p in clipped {
                                top = top.max(p[1]);
                            }
                        }
                    }
                    assert!((sum - 4. * h * h).abs() < 1e-8, "area {sum} for {h}");
                    assert!(
                        (top - pt[1]).abs() < 1e-8,
                        "case {n} {key:?} {pt:?} vs {top} route {pts:?} edits {edits:?}"
                    );
                    count += 1;
                }
            }
        }
    }
    println!("480 meshes {links} pairs {count} clipped footprints agree");
}
