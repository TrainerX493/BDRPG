//! #95: Identical physical entries have one deterministic first obstruction.
//! Exercise the kernel only. No production helpers supply the expected answer.
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Cell, Elevation, Side};
use std::process::ExitCode;

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const L: NodeId = NodeId(3);
const C: u32 = 2880;

fn probe(s: u16, thickness: u32, d: i64, a: i32, z: bool) -> (bool, bool) {
    let at = |x, k| {
        if z {
            Cell::new(0, x, k)
        } else {
            Cell::new(x, 0, k)
        }
    };
    let corner = |x| if z { [0, x] } else { [x, 0] };
    let side = if z { Side::South } else { Side::East };
    let low = at(a, 0);
    let grid = i64::from(s);
    let m = (2 * grid / 3) + d;
    let coord = i64::from(a) * grid + m;
    let end = (i64::from(a) + 1) * grid;
    let ceiling = Surface {
        min: corner(coord),
        max: if z { [grid, end] } else { [end, grid] },
        level: Elevation(5),
    };

    // Compare the faces in 1/(2s) mm in A's local frame before expanding either
    // by the same body half width. The lower wall is inserted before any slab.
    let wall_x = (i64::from(2 * C) - i64::from(thickness)) * grid;
    let slab_x = 2 * i64::from(C) * m;
    assert!(wall_x.min(slab_x) > i64::from(C + 500) * grid);
    assert!(i64::from(thickness) < i64::from(C - 500));
    let wall = Obstruction::AuthoredBoundary(low.edge(side), BoundaryId(1));
    let slab = Obstruction::Surface(SurfaceRef::Custom(SurfaceId(1)));
    let want = if wall_x <= slab_x { wall } else { slab };
    let dims = Dimensions {
        cell_mm: C,
        wall_thickness_mm: thickness,
        ..Default::default()
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(dims),
            Edit::Layout(LayoutEdit::SetSubdivisions(s)),
            Edit::Paint(A, at(a, 4)),
            Edit::Paint(B, at(a + 1, 4)),
            Edit::Paint(L, low),
            Edit::SetBoundary(
                L,
                side,
                Boundary {
                    id: BoundaryId(1),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), ceiling)),
            Edit::SetStart(Some(A)),
        ])
        .unwrap()
        .compile();
    let mut actor = map.try_preview().unwrap();
    assert_eq!(map.try_preview_at(B).unwrap().current(), B);
    let forward = LinkId::Neighbor(A, B);
    let got = match map.traversal(forward).copied().unwrap() {
        Traversal::Blocked(hit) if hit == slab || hit == wall => hit,
        other => panic!("unexpected result {other:?}"),
    };
    assert_eq!(
        actor.try_follow(forward, |_| panic!("permission before clearance")),
        Err(FollowError::Blocked(got))
    );
    assert_eq!(actor.current(), A);
    // The thick wall extends farther toward B than the entire slab.
    assert_eq!(
        map.traversal(LinkId::Neighbor(B, A)),
        Some(&Traversal::Blocked(wall))
    );
    if a == 0 && !z && thickness == 1920 && (s == 6 || s == 66) || want != got {
        let word = |hit| if hit == wall { "wall" } else { "slab" };
        let axis = if z { "z" } else { "x" };
        println!(
            "{axis} {a} {s} {m} {thickness} {} {} {}",
            (wall_x - slab_x).signum(),
            word(want),
            word(got)
        );
    }
    (wall_x == slab_x, want != got)
}

fn main() -> ExitCode {
    println!("axis A S m thickness wall_minus_slab_sign want got");
    let mut counts = [0; 2];
    let mut failures = [0; 2];
    for s in [6, 66, 132, 65532] {
        let deltas: &[i64] = if s == 6 { &[0] } else { &[-1, 0, 1] };
        for &d in deltas {
            for thickness in [1919, 1920, 1921] {
                for a in [0, -2, 2, -1, 1, i32::MIN, i32::MAX - 1] {
                    for z in [false, true] {
                        let (tied, wrong) = probe(s, thickness, d, a, z);
                        counts[usize::from(tied)] += 1;
                        failures[usize::from(tied)] += usize::from(wrong);
                    }
                }
            }
        }
    }
    println!(
        "wrong ordered: {}/{}; ties: {}/{}",
        failures[0], counts[0], failures[1], counts[1]
    );
    if failures == [0, 0] {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(3)
    }
}
