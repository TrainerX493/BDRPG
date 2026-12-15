//! Paired CPU texture rendering; never opens a window or times input/presentation.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::spatial::{Cell, Elevation, Side};
use std::hint::black_box;
use std::time::Instant;

mod scene;

fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut edits = Vec::new();
    let (depth, yaw, samples) = match mode.as_str() {
        "close" => (2.525, 0.0, [768, 432]),
        "distant" => (16.0, 0.0, [768, 432]),
        "dock" => (3.900, 0.0, [393, 221]),
        "oblique" => (0.0, 0.16, [768, 432]),
        _ => panic!("unknown probe"),
    };
    if mode == "oblique" {
        edits.extend([
            Edit::SetDimensions(Dimensions {
                cell_mm: 750,
                door_width_mm: 600,
                ..Dimensions::default()
            }),
            Edit::SetExteriorWalls(true),
        ]);
        for (i, level) in [0, 0, 0, 0, 5, 10, 10, 10, 10, 10, 10]
            .into_iter()
            .enumerate()
        {
            edits.push(Edit::Paint(
                NodeId(i as u64 + 1),
                Cell {
                    x: 0,
                    z: -(i as i32),
                    level: Elevation::from_tenths(level).unwrap(),
                },
            ));
        }
        edits.push(Edit::SetSmoothUphill(NodeId(4), true));
        edits.push(Edit::SetSmoothUphill(NodeId(5), true));
    } else {
        for (i, x) in (-16..=16).enumerate() {
            let id = (i + 1) as u64;
            edits.extend([
                Edit::Paint(NodeId(id), Cell::new(x, 0, -2)),
                Edit::SetBoundary(
                    NodeId(id),
                    Side::North,
                    Boundary {
                        id: BoundaryId(id),
                        kind: BoundaryKind::Wall,
                    },
                ),
            ]);
        }
    }
    let map = Dungeon::default().edited(&edits).unwrap().compile();
    let eye = if mode == "oblique" {
        assert_eq!(map.smooth_runs().len(), 1);
        assert!(map.try_preview_at(NodeId(4)).is_ok());
        let mut eye = map.standing_center(NodeId(4)).unwrap();
        eye[1] += 1.65;
        eye
    } else {
        [1., 1.65, depth + 0.1]
    };
    let sample = |i: usize| {
        let mut eye = eye;
        eye[1] += i as f64 / 800.;
        #[cfg(physical_wall_sampling)]
        let image = scene::render_sampled(black_box(&map), eye, yaw, [768, 432], samples);
        #[cfg(not(physical_wall_sampling))]
        let image = scene::render(black_box(&map), eye, yaw, [768, 432]);
        black_box(image)
    };
    for i in 0..6 {
        assert!(sample(i)[(384, 216)].r() > 28);
    }
    let raw: Vec<_> = (0..21)
        .map(|i| {
            let start = Instant::now();
            black_box(sample(i));
            start.elapsed().as_micros()
        })
        .collect();
    let mut sorted = raw.clone();
    sorted.sort_unstable();
    println!(
        "{mode} depth_m={depth} yaw_rad={yaw} planned_display_px={}x{} raw_us={raw:?} median_us={} range_us={}..{}",
        samples[0],
        samples[1],
        sorted[sorted.len() / 2],
        sorted[0],
        sorted[sorted.len() - 1]
    );
}
