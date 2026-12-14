//! #95: public Rust observations on two-node maps at 66f379f.
//! See #94's 2026-12-14-i94-deep-law-assessment/arrival.rs for the full contact sweep.
//! Operational or coverage failures panic. Exit 3 reports a geometry disagreement.

use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::layout::{LayoutEdit, Surface, SurfaceId, SurfaceRef};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{
    CompiledMap, FollowError, Link, LinkId, Obstruction, Preview, Travel, Traversal,
};
use bdrpg::spatial::{Cell, Elevation};
use std::collections::BTreeMap;
use std::process::ExitCode;

const A: NodeId = NodeId(1);
const B: NodeId = NodeId(2);
const ROOF: Obstruction = ceiling(1);

const fn ceiling(id: u64) -> Obstruction {
    Obstruction::Surface(SurfaceRef::Custom(SurfaceId(id)))
}

// A compiled query does not require a player. Count observed rows, not actor launches.
fn directions(map: &CompiledMap) -> [Traversal; 2] {
    let mut rows = BTreeMap::new();
    for (&id, &link) in map.links() {
        assert_eq!(id, LinkId::Neighbor(link.from, link.to));
        assert_eq!(link.travel, Travel::Walk);
        rows.insert(id, *map.traversal(id).expect("missing physical verdict"));
    }
    assert_eq!(
        rows.len(),
        2,
        "both directions required, even from a blocked floor"
    );
    assert_eq!(&rows, map.traversals());
    [rows[&LinkId::Neighbor(A, B)], rows[&LinkId::Neighbor(B, A)]]
}

fn step(low: Cell, dx: i32, dz: i32, near: u64, far: u64) {
    let high = Cell::new(low.x + dx, low.z + dz, low.level.0 + 1);
    let slab = |id, start: i64, end: i64| {
        let span = |cell: i32, direction| {
            let base = 4 * i64::from(cell);
            match direction {
                1 => (base + start, base + end),
                -1 => (base + 4 - end, base + 4 - start),
                0 => (base, base + 4),
                _ => unreachable!(),
            }
        };
        let (x0, x1) = span(low.x, dx);
        let (z0, z1) = span(low.z, dz);
        Edit::Layout(LayoutEdit::AddSurface(
            SurfaceId(id),
            Surface {
                min: [x0, z0],
                max: [x1, z1],
                level: Elevation(low.level.0 + 8),
            },
        ))
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(A, low),
            Edit::Paint(B, high),
            Edit::SetStart(Some(A)),
            slab(near, 3, 4),
            slab(far, 6, 8),
        ])
        .unwrap()
        .compile();

    // #34: above A, the head rises from 1800 to 2050 mm through the 2000 mm near slab.
    // The reverse sweep starts inside the far slab, where launch is impossible.
    assert_eq!(
        directions(&map),
        [
            Traversal::Blocked(ceiling(near)),
            Traversal::Blocked(ceiling(far)),
        ],
        "low={low:?} high={high:?} near={near}"
    );
    assert_eq!(
        map.obstructed_floors(),
        &BTreeMap::from([(B, ceiling(far))])
    );
    assert_eq!(map.try_preview_at(A).unwrap().current(), A);
    assert_eq!(
        map.try_preview_at(B).err(),
        Some(FollowError::Blocked(ceiling(far)))
    );
}

fn attempts(actor: &mut Preview<'_>, from: NodeId, to: NodeId, clear: bool) -> String {
    let id = LinkId::Neighbor(from, to);
    [false, true]
        .map(|grant| {
            assert_eq!(actor.current(), from);
            let mut calls = 0;
            let result = actor.try_follow(id, |link| {
                calls += 1;
                assert_eq!(
                    *link,
                    Link {
                        from,
                        to,
                        travel: Travel::Walk
                    }
                );
                grant
            });
            let expected = match (clear, grant) {
                (false, _) => Err(FollowError::Blocked(ROOF)),
                (true, false) => Err(FollowError::Denied),
                (true, true) => Ok(()),
            };
            assert_eq!(
                calls,
                u8::from(clear),
                "permission on {id:?}, grant={grant}"
            );
            assert_eq!(result, expected, "{id:?}, grant={grant}");
            assert_eq!(actor.current(), if expected.is_ok() { to } else { from });
            let outcome = match result {
                Ok(()) => "ok",
                Err(FollowError::Denied) => "deny",
                Err(FollowError::Blocked(ROOF)) => "roof",
                _ => unreachable!(),
            };
            format!("{outcome}:{calls}@{}", actor.current().0)
        })
        .join(",")
}

fn arrival(s: u16, m: i64, width: u32, b: i32) -> bool {
    // Local gap in mm times 2S. Face contact is legal in either direction and at rest.
    let gap = 2 * m * 2880 - i64::from(s) * (2880 + i64::from(width));
    let exact = gap >= 0;
    let offset = i64::from(b) * i64::from(s);
    let slab = Surface {
        min: [offset + m, 0],
        max: [offset + i64::from(s), i64::from(s)],
        level: Elevation(1),
    };
    let map = Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                cell_mm: 2880,
                body_width_mm: width,
                ..Default::default()
            }),
            Edit::Layout(LayoutEdit::SetSubdivisions(s)),
            Edit::Paint(A, Cell::new(b - 1, 0, 0)),
            Edit::Paint(B, Cell::new(b, 0, 0)),
            Edit::SetStart(Some(A)),
            Edit::Layout(LayoutEdit::AddSurface(SurfaceId(1), slab)),
        ])
        .unwrap()
        .compile();

    let [go, back] = directions(&map).map(|row| match row {
        Traversal::Walk => true,
        Traversal::Blocked(ROOF) => false,
        other => panic!("unexpected physical verdict: {other:?}"),
    });
    let launch = match map.try_preview_at(B) {
        Ok(actor) => {
            assert_eq!(actor.current(), B);
            Some(actor)
        }
        Err(FollowError::Blocked(ROOF)) => None,
        Err(other) => panic!("unexpected B launch: {other:?}"),
    };
    let stand = launch.is_some();
    assert_eq!(
        map.obstructed_floors().get(&B).copied(),
        (!stand).then_some(ROOF)
    );

    // Check the actual gate, not the ideal one. At #99 only arrival supplies a player on B.
    let mut player = map.try_preview().unwrap();
    let forward = attempts(&mut player, A, B, go);
    let at_b = if go { Some(player) } else { launch };
    let reverse = at_b.map(|mut player| attempts(&mut player, B, A, back));
    assert_eq!(reverse.is_some(), go || stand, "missing reverse attempts");
    let reverse = reverse.as_deref().unwrap_or("-");
    let wrong = [go, stand, back] != [exact; 3];
    let status = if wrong { "DIFF" } else { "match" };
    let word = |clear| if clear { "clear" } else { "roof" };
    println!(
        "{s} {m} {width} {b} {gap}/{} {} {} {} {} {status} {forward} {reverse}",
        2 * s,
        word(exact),
        word(go),
        word(stand),
        word(back)
    );
    wrong
}

fn main() -> ExitCode {
    let mut maps = 0;
    for low in [Cell::new(0, 0, 0), Cell::new(-9, 7, -6)] {
        for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            for (near, far) in [(1, 2), (2, 1)] {
                step(low, dx, dz, near, far);
                maps += 1;
            }
        }
    }
    assert_eq!(maps, 16);
    println!(
        "#34: {maps} steps, 32 rows: rise ceiling uphill, landing ceiling downhill from blocked B"
    );
    println!("#99: deny,grant as result:calls@node (A=1 B=2); - means no actor on B");
    println!("S m width B_x gap_mm exact go stand back geometry A>B B>A");
    let cases = [
        (66, 43, 960, 0),
        (66, 44, 960, 0),
        (66, 45, 960, 0),
        (66, 44, 959, 0),
        (66, 44, 961, 0),
        (6, 4, 960, 0),
        (66, 44, 960, 2),
    ];
    let mut wrong = 0;
    for (s, m, width, b) in cases {
        wrong += usize::from(arrival(s, m, width, b));
    }
    println!(
        "Operational checks passed; geometry disagrees on {wrong}/{} maps",
        cases.len()
    );
    if wrong == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(3)
    }
}
