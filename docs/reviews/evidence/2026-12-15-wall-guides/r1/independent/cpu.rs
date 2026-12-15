use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::CompiledMap;
use bdrpg::spatial::{Cell, Elevation, Side};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

mod old;
mod new;

fn point(z: i32, ticks: i32) -> Cell {
    Cell { x: 0, z, level: Elevation::from_tenths(ticks).unwrap() }
}
fn map(edits: &[Edit]) -> CompiledMap {
    Dungeon::default().edited(edits).unwrap().compile()
}
fn main() {
    let dims = Dimensions { elevation_mm: 253, ..Default::default() };
    let mut count = 0;
    let mut min_contrast = 255;
    let mut probe = |m: &CompiledMap, eye: [f64;3], yaw: f64, columns: &[(usize,f64)], span: std::ops::RangeInclusive<i32>| {
        let pic = new::render(m, eye, yaw, [768,432]);
        for &(c,d) in columns {
            for i in span.clone() {
                let red = |tick: f64| {
                    let h = tick * 253. / 10000.;
                    let row = (216. + (eye[1]-h)*384. / (d*40_f64.to_radians().tan())).floor() as usize;
                    pic[(c,row)].r() as i32
                };
                let contrast = red(i as f64 + 0.5) - red(i as f64);
                assert!(contrast >= 6,"yaw={yaw} col={c} tick={i} contrast={contrast}");
                min_contrast = min_contrast.min(contrast);
                count += 1;
            }
        }
    };
    let north = |kind| Edit::SetBoundary(NodeId(1), Side::North, Boundary { id: BoundaryId(1),kind });
    let corner = map(&[
        Edit::SetDimensions(dims),Edit::Paint(NodeId(1),point(0,-53)),
        Edit::SetExteriorWalls(true), north(BoundaryKind::Wall)
    ]);
    let mut cols = Vec::new();
    for col in [45,123,290,383,384,477,644,722] {
        // Inside a right angle. Each wall lies 0.9 m from the eye in plan.
        let off = ((col as f64 + 0.5 - 384.)*40_f64.to_radians().tan()/384.).abs();
        cols.push((col,0.9*2_f64.sqrt()/(1.+off)));
    }
    let grade = map(&[
        Edit::SetDimensions(dims),Edit::SetExteriorWalls(true),
        Edit::Paint(NodeId(1),point(0,-53)),Edit::Paint(NodeId(2),point(-1,-46)),
        Edit::Paint(NodeId(3),point(-2,-39)),Edit::SetSmoothUphill(NodeId(1),true),
        Edit::SetSmoothUphill(NodeId(2),true)
    ]);
    assert_eq!(grade.smooth_runs().len(),1);
    for n in 0..9 {
        let shift = n as f64 * 0.0027;
        probe(&corner,[1.,-0.201+shift,1.],-FRAC_PI_4,&cols,-18..=0);
        // At z=-0.05 the grade is -49.325 ticks. Marks -49..-47 are below
        // the physical wall bottom (-46); marks -45..-40 are above it.
        for yaw in [-FRAC_PI_2,FRAC_PI_2] {
            probe(&grade,[1.,-1.121+shift,-0.05],yaw,&[(383,0.9),(384,0.9)],-49..=-40);
        }
    }
    println!("253 mm/level (25.3 mm/tenth), 9 camera phases; signed right-angle + both generated contacts: {count} line/gap checks, minimum red contrast {min_contrast}");
    let door = map(&[Edit::Paint(NodeId(1),point(0,0)), north(BoundaryKind::Door)]);
    let opening = map(&[Edit::Paint(NodeId(1),point(0,0)), north(BoundaryKind::Opening)]);
    let step = map(&[Edit::Paint(NodeId(1),point(0,0)), Edit::Paint(NodeId(2),point(-1,7))]);
    let run = map(&[Edit::Paint(NodeId(1),point(0,0)), Edit::Paint(NodeId(2),point(-1,7)),Edit::SetSmoothUphill(NodeId(1),true)]);
    let flight = map(&[Edit::Paint(NodeId(1),point(0,0)), Edit::Paint(NodeId(2),point(-2,40)),
        Edit::AddTransition(Transition { id: TransitionId(1),from: NodeId(1),to: NodeId(2),kind: TransitionKind::Stair }),
        Edit::SetStairRun(TransitionId(1), true)]);
    let mut total=0;
    for sample in [&door,&opening,&step,&run,&flight] {
        for i in 0..9 {
            let eye = [1.,i as f64 * 0.31 + 0.021,1.9];
            let yaw = (i as f64-4.)*0.08;
            let a = old::render(sample, eye, yaw, [513,288]);
            let b = new::render(sample, eye, yaw, [513,288]);
            assert_eq!(a.pixels,b.pixels);
            total += a.pixels.len();
        }
    }
    println!("45 frames with door/opening, ordinary step, smooth or flight and no wall: {total} pixels identical");
}
