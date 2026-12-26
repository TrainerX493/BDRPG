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
// X and Z are half millimeters relative to the west floor center. Y is ticks times 4000.
fn gap(ys: [i32; 6], w: i32) -> i32 {
    let mut lowest = i32::MAX;
    for (left, right, feet) in [(-w, 2000, -120), (2000 - 2 * w, 4000 + w, -100)] {
        for i in 0..2 {
            let center = 4000 * i as i32;
            let lo = (left - center).max(-2000);
            let hi = (right - center).min(2000);
            let y = ys[i + 2];
            // Each roof patch is affine. Sample the rectangle vertices, the fan axes and the diagonals.
            for dx in [lo, hi, 0, w, -w]
                .into_iter()
                .filter(|x| lo <= *x && *x <= hi)
            {
                for dz in [0, w, -w, dx, -dx].into_iter().filter(|z| z.abs() <= w) {
                    let row = if dz > 0 { 4 } else { 0 };
                    let near = ys[row + i];
                    let inside = (dx > 0 && i == 0) || (dx < 0 && i == 1);
                    let other = if inside { ys[3 - i] } else { y };
                    let diag = if inside { ys[row + 1 - i] } else { near };
                    let c =
                        y.max(near).max(other).max(diag) + y.min(near).min(other).min(diag) - 2 * y;
                    let u = dx.abs();
                    let v = dz.abs();
                    let patch = (y - feet) * 4000
                        + c * u.min(v)
                        + (other - y) * (u - v).max(0)
                        + (near - y) * (v - u).max(0);
                    lowest = lowest.min(patch);
                }
            }
        }
    }
    lowest * 25
}
fn main() {
    let (mut grazes, mut checks, mut middle) = (0, 0, 0);
    let mut seed = 326u32;
    for i in 0..600 {
        let width = [100, 400, 500, 1000, 1700, 1999][i % 6];
        let mut e = vec![floor(1, 0, 0, -120), floor(2, 1, 0, -100)];
        let mut ys = [0; 6];
        for k in 0..6 {
            loop {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                ys[k] = ((seed >> 16) % 59) as i32 - 28;
                if !ys[..k].contains(&ys[k]) {
                    break;
                }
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
        let span = gap(ys, width);
        let safe = (span / 4000) as u32;
        if span % 4000 == 0 {
            grazes += 1;
        }
        for h in [safe, safe + 1] {
            let c = map
                .edited(&[Edit::SetDimensions(Dimensions {
                    body_height_mm: h,
                    body_width_mm: width as u32,
                    ..Default::default()
                })])
                .unwrap()
                .compile();
            assert_eq!(c.ramps().len(), 7);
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
                    "{ys:?} {edge:?} width={width} gap={span}/4000 body={h} {verdict:?}"
                );
                checks += 1;
            }
        }
    }
    println!("600 authored roofs: {checks} directed results, {grazes} exact head contacts, {middle} mid-route blocks with both ends clear");
    assert!(grazes > 0 && middle > 0);
}
