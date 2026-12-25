use bdrpg::dungeon::{Dungeon, Edit, Finish, NodeId};
use bdrpg::spatial::Cell;
use std::time::Instant;
fn main() {
    for n in [32, 64, 128] {
        let base: Vec<_> = (0..n * n)
            .map(|k| {
                Edit::Paint(
                    NodeId(k + 1),
                    Cell::new((k % n) as i32, (k / n) as i32, ((k % n + k / n) % 2) as i16),
                )
            })
            .collect();
        let d = Dungeon::default().edited(&base).unwrap();
        for f in [None, Some(Finish::Step), Some(Finish::Ramp)] {
            let paint: Vec<Edit> = f
                .map(|f| {
                    (0..n * n)
                        .map(|k| Edit::PaintFinish(NodeId(k + 1), f))
                        .collect()
                })
                .unwrap_or_default();
            let m = d.edited(&paint).unwrap();
            let start = Instant::now();
            let c = m.compile();
            println!(
                "{n}x{n} {f:?} {:?} {} links {} facets",
                start.elapsed(),
                c.links().len(),
                c.floor_facets().len()
            );
        }
    }
}
