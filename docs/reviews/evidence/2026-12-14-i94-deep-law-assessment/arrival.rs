use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::{Cell, Elevation};
use std::process::ExitCode;

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const ROOF: Obstruction = Obstruction::Surface(SurfaceRef::Custom(SurfaceId(1)));

// Local coordinates: the swept body's farthest edge is (cell + width)/2 in B.
// The slab spans B's width on the other axis, 250 mm above the path.
fn probe(cell: i64, width: i64, s: i64, m: i64, b: i32, swap: bool) -> bool {
    let gap = 2 * m * cell - (cell + width) * s;
    let expect = gap >= 0;
    let coord = |x| if swap { [0, x] } else { [x, 0] };
    let tile = |x| {
        if swap {
            Cell::new(0, x, 0)
        } else {
            Cell::new(x, 0, 0)
        }
    };
    let offset = i64::from(b) * s;
    let slab = Surface {
        min: coord(offset + m),
        max: if swap {
            [s, offset + s]
        } else {
            [offset + s, s]
        },
        level: Elevation(1),
    };
    let dungeon = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: cell as u32,
                body_width_mm: width as u32,
                ..Default::default()
            }),
            Edit::Layout(LayoutEdit::SetSubdivisions(s as u16)),
            Edit::Paint(A, tile(b - 1)),
            Edit::Paint(B, tile(b)),
            Edit::SetStart(Some(A)),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), slab)),
        ])
        .unwrap();
    let map = dungeon.compile();
    let here = map.try_preview_at(B).map(|p| p.current());
    let start = dungeon
        .edited(&[Edit::SetStart(Some(B))])
        .unwrap()
        .compile()
        .try_preview()
        .map(|p| p.current());
    assert_eq!(start, here);
    let stand = here.is_ok();
    assert_eq!(
        here,
        if stand {
            Ok(B)
        } else {
            Err(FollowError::Blocked(ROOF))
        }
    );
    assert_eq!(
        map.obstructed_floors().get(&B).copied(),
        (!stand).then_some(ROOF)
    );

    let walk = |from, to| match map.traversal(LinkId::Neighbor(from, to)) {
        Some(Traversal::Walk) => true,
        Some(Traversal::Blocked(cause)) if *cause == ROOF => false,
        other => panic!("unexpected traversal: {other:?}"),
    };
    let go = walk(A, B);
    let back = walk(B, A);
    let mut actor = map.try_preview().unwrap();
    let mut calls = 0;
    let mut follow = |from, to, clear: bool| {
        let id = LinkId::Neighbor(from, to);
        assert_eq!(actor.current(), from);
        let attempt = actor.try_follow(id, |link| {
            assert_eq!((link.from, link.to), (from, to));
            calls += 1;
            true
        });
        assert_eq!(
            attempt,
            if clear {
                Ok(())
            } else {
                Err(FollowError::Blocked(ROOF))
            }
        );
        assert_eq!(actor.current(), if clear { to } else { from });
    };
    follow(A, B, go);
    if go {
        follow(B, A, back);
    }
    assert_eq!(calls, i32::from(go) + i32::from(go && back));

    let wrong = [go, stand, back].iter().any(|&clear| clear != expect);
    if wrong || (cell, width, s, b, swap) == (2880, 960, 66, 0, false) {
        let axis = if swap { "z" } else { "x" };
        let word = |clear| if clear { "clear" } else { "roof" };
        println!(
            "{cell} {width} {s} {axis} {b} {m} {gap}/{} {} {} {} {} {} {} {} {}",
            2 * s,
            word(expect),
            word(go),
            word(stand),
            word(start.is_ok()),
            word(back),
            if go { word(back) } else { "-" },
            calls,
            actor.current().0
        );
    }
    wrong
}

fn main() -> ExitCode {
    println!(
        "cell width S axis B min gap_mm expected go here start reverse return permit_calls final"
    );
    let (mut total, mut wrong) = (0, 0);
    for (cell, body, s) in [
        (2880, 960, 66),
        (2880, 960, 6),
        (2880, 960, 132),
        (2000, 500, 8),
    ] {
        let edge = (cell + body) * s / (2 * cell);
        assert_eq!(2 * edge * cell, (cell + body) * s);
        for b in [0, -3, -2, -1, 1, 2, 3] {
            for swap in [false, true] {
                for width in [body, body - 1, body + 1] {
                    for m in [edge - 1, edge, edge + 1] {
                        total += 1;
                        if probe(cell, width, s, m, b, swap) {
                            wrong += 1;
                        }
                    }
                }
            }
        }
    }
    println!("{wrong}/{total} maps disagree");
    if wrong == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(3)
    }
}
