use bdrpg::{
    dungeon::{Dungeon, Edit, Finish, NodeId as N},
    metrics::Dimensions,
    navigation::{LinkId::Neighbor, Traversal},
    spatial::{Cell, Elevation},
};
fn floor(n: u64, x: i32, z: i32, y: i32) -> Edit {
    Edit::Paint(
        N(n),
        Cell {
            x,
            z,
            level: Elevation::from_tenths(y).unwrap(),
        },
    )
}
fn main() {
    let (mut grazes, mut checks, mut middle) = (0, 0, 0);
    // Walk from -3 m to -2.5 m under six painted upper floors.
    // Clip against the swept rectangle on either side of the lift.
    let mut seed = 326u32;
    for i in 0..300 {
        let width = [100, 400, 500, 1000, 1700, 1999][i % 6];
        let mut e = vec![floor(1, 0, 0, -120), floor(2, 1, 0, -100)];
        let mut ys = [0; 6];
        for k in 0..6 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            ys[k] = ((seed >> 16) % 59) as i32 - 28;
            if k % 2 == 1 && ys[k] == ys[k - 1] {
                ys[k] += 1;
            }
            e.push(floor(
                k as u64 + 3,
                (k % 2) as i32,
                (k / 2) as i32 - 1,
                ys[k],
            ));
        }
        for k in 3..=8 {
            e.push(Edit::PaintFinish(N(k), Finish::Ramp));
        }
        let map = Dungeon::default().edited(&e).unwrap();
        let m = map.compile();
        if [N(5), N(6)]
            .iter()
            .any(|id| m.floor_facets().iter().filter(|f| f.floor == *id).count() != 8)
        {
            continue;
        }
        let w = width as f64 / 2000.;
        let mut clear = f64::INFINITY;
        for (left, right, base) in [(1. - w, 2., -3.), (2. - 2. * w, 3. + w, -2.5)] {
            for f in m
                .floor_facets()
                .iter()
                .filter(|f| [N(5), N(6)].contains(&f.floor))
            {
                let mut polygon = f.points.to_vec();
                for (axis, limit, sgn) in [
                    (0, left, -1.),
                    (0, right, 1.),
                    (2, 1. - w, -1.),
                    (2, 1. + w, 1.),
                ] {
                    let mut out = Vec::new();
                    for (a, b) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
                        let s = (a[axis] - limit) * sgn;
                        let t = (b[axis] - limit) * sgn;
                        if s <= 0. {
                            out.push(*a);
                        }
                        if (s < 0. && t > 0.) || (t < 0. && s > 0.) {
                            out.push(std::array::from_fn(|k| a[k] + s / (s - t) * (b[k] - a[k])));
                        }
                    }
                    polygon = out;
                }
                for p in polygon {
                    clear = clear.min(p[1] - base);
                }
            }
        }
        let gap = clear * 1000.;
        let safe = (gap + 1e-7).floor() as u32;
        if (safe as f64 - gap).abs() < 1e-7 {
            grazes += 1;
        }
        for h in [safe, safe + 1] {
            let c = map
                .edited(&[Edit::SetDimensions(Dimensions {
                    body_height_mm: h,
                    body_width_mm: width,
                    ..Default::default()
                })])
                .unwrap()
                .compile();
            if h > safe
                && [N(1), N(2)]
                    .iter()
                    .all(|a| !c.obstructed_floors().contains_key(a))
            {
                middle += 1;
            }
            for edge in [Neighbor(N(1), N(2)), Neighbor(N(2), N(1))] {
                let verdict = c.traversal(edge).unwrap();
                assert_eq!(
                    verdict == &Traversal::Walk,
                    h == safe,
                    "{ys:?} {edge:?} width={width} gap={gap} body={h} {verdict:?}"
                );
                checks += 1;
            }
        }
    }
    println!("swept ceiling: {checks} directed results, {grazes} exact-height cases, {middle} mid-route blocks with both ends clear");
    assert!(grazes > 0 && middle > 0);
}
