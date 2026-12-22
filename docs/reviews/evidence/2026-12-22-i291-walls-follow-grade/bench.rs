
#[cfg(test)]
mod bench291 {
    use super::*;
    use bdrpg::dungeon::{Boundary, BoundaryId, Dungeon, Edit, NodeId};
    use bdrpg::spatial::{Cell, Elevation, Side};
    #[test]
    fn bench291() {
        let at = |x, z, t| Cell { x, z, level: Elevation::from_tenths(t).unwrap() };
        for (name, lanes, ramps, authored) in [("one lane", 1, true, true), ("60 lanes painted", 60, true, true), ("60 lanes auto", 60, true, false), ("60 lanes steps", 60, false, true)] {
            let mut e = vec![Edit::SetExteriorWalls(!authored)];
            let mut n = 0; let mut b = 0;
            for l in 0..lanes {
                for z in 0..60 {
                    n += 1;
                    let phase = z % 12;
                    let up = if phase < 6 { phase } else { 12 - phase };
                    e.push(Edit::Paint(NodeId(n), at(2 * l, -z, up * 20)));
                    if authored { for s in [Side::West, Side::East] { b += 1; e.push(Edit::SetBoundary(NodeId(n), s, Boundary { id: BoundaryId(b), kind: BoundaryKind::Wall })); } }
                    if ramps { e.push(Edit::SetSmoothUphill(NodeId(n), true)); }
                }
            }
            let map = Dungeon::default().edited(&e).unwrap().compile();
            let mut t: Vec<f64> = (0..60).map(|i| { let s = std::time::Instant::now(); let im = render_look(&map, [1., 1.65, 1. - 0.01 * i as f64], 0., 0.05, [786, 442], [786, 442]); std::hint::black_box(&im); s.elapsed().as_secs_f64() * 1e3 }).collect();
            t.sort_by(f64::total_cmp);
            println!("{name}: ramps {} median {:.3} ms  p95 {:.3}  min {:.3}", map.ramps().len(), t[30], t[57], t[0]);
        }
    }
}
