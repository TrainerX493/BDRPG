mod pose;
mod scene;
use bdrpg::{
    dungeon::{Dungeon, Edit, Finish::Ramp, NodeId as N},
    metrics::Dimensions,
    spatial::{Cell, Side},
};
fn main() {
    for (cell_mm, x) in [
        (2000, 1),
        (2001, 1),
        (2029, 8),
        (2100, 5),
        (2001, 2147483640),
    ] {
        let d = Dimensions {
            cell_mm,
            ..Default::default()
        };
        let c = Cell::new(x, 0, 0);
        let mut e = vec![Edit::SetDimensions(d), Edit::Paint(N(1), c)];
        for (i, side) in Side::ALL.into_iter().enumerate() {
            let a = c.neighbor(side).unwrap();
            e.push(Edit::Paint(
                N(2 + i as u64),
                Cell::new(a.x, a.z, [3, 6, 1, 2][i]),
            ));
        }
        e.push(Edit::PaintFinish(N(1), Ramp));
        let m = Dungeon::default().edited(&e).unwrap().compile();
        let run = m
            .smooth_runs()
            .iter()
            .find(|r| r.ascent == Side::East)
            .unwrap();
        let end = m
            .floor_facets()
            .iter()
            .filter(|t| t.floor == N(1))
            .flat_map(|t| t.points.map(|pt| pt[0]))
            .max_by(f64::total_cmp)
            .unwrap();
        println!(
            "cell_mm={cell_mm} x={x} junction_max={end:?} run_min={:?} gap={:?} m",
            run.bounds.min[0],
            run.bounds.min[0] - end
        );
        let pose = |t| {
            pose::Pose::between(
                &m,
                N(1),
                N(3),
                Some(bdrpg::navigation::LinkId::Neighbor(N(1), N(3))),
                0,
                0,
                t,
            )
            .unwrap()
        };
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..64 {
            let mid = (lo + hi) * 0.5;
            if pose(mid).eye[0] < end {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let at = pose(hi);
        println!(
            "  strafe t={hi:?} eye={:?} on edge={}",
            at.eye,
            at.eye[0] == end
        );
        for (name, along) in [
            ("edge", at.eye[0]),
            ("ahead", end + 0.0001),
            ("behind", end - 0.0001),
        ] {
            let pic = scene::render_look(
                &m,
                [along, at.eye[1], at.eye[2]],
                at.yaw,
                -60f64.to_radians(),
                [393, 221],
                [197, 111],
            );
            let void = bevy_egui::egui::Color32::from_rgb(28, 33, 43);
            let gaps: Vec<_> = pic
                .pixels
                .chunks(393)
                .enumerate()
                .filter(|(_, r)| r[196] == void && r[195] != void && r[197] != void)
                .map(|(y, _)| y)
                .collect();
            println!(
                "  {name} void between filled neighbors: {} rows {:?}..{:?}",
                gaps.len(),
                gaps.first(),
                gaps.last()
            );
            if x == 1 && name == "edge" {
                let mut ppm = b"P6\n393 221\n255\n".to_vec();
                for p in pic.pixels {
                    ppm.extend_from_slice(&p.to_array()[..3]);
                }
                std::fs::write(format!("{cell_mm}.ppm"), ppm).unwrap();
            }
        }
    }
}
