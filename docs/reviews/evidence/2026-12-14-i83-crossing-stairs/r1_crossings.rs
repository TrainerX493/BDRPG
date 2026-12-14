// In a disposable copy: cargo test --locked --offline -p bdrpg --test r1_crossings -- --nocapture
use bdrpg::dungeon::{Dungeon, Edit, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{FollowError, LinkId, Obstruction, Traversal};
use bdrpg::spatial::Cell;

fn run(id: u64, a: u64, b: u64) -> [Edit; 2] {
    let id = TransitionId(id);
    [
        Edit::AddTransition(Transition {
            id,
            from: NodeId(a),
            to: NodeId(b),
            kind: TransitionKind::Stair,
        }),
        Edit::SetStairRun(id, true),
    ]
}

#[test]
fn rational_oracle() {
    let lower = LinkId::Transition(TransitionId(1));
    let upper = LinkId::Transition(TransitionId(2));
    let roof = Obstruction::StairTread(TransitionId(2));
    let mut totals = [0; 3];
    println!("elevation_mm,step_mm,lower_risers,upper_risers,tread,shortfall_numerator_at_nominal_height,denominator,cases");
    // 2 m cells, 1 m body width, length = 3*(n-1)+1 cells: every interior
    // stride is 3 cells. Cross 1 cell into tread k, away from the risers.
    for (e, s, l, u, k, gap) in [
        (101_i64, 250, 7, 14, 1, 18),
        (251, 211, 5, 10, 3, 8),
        (99991, 85000, 5, 10, 4, 1),
        (99991, 99900, 1022, 1022, 511, 1),
        (99991, 99900, 1023, 1023, 511, 1),
        (1, 2, 2045, 2047, 1, 1800),
        (1, 2, 2047, 2045, 1, 1800),
    ] {
        let (n, m) = ((e * l + s - 1) / s, (e * u + s - 1) / s);
        assert!(k < n && k < m);
        let shortfall = e * k * (l * m - u * n);
        let q = n * m;
        let offset = (3 * k - 2) as i32;
        let mut cases = 0;
        for base in [i16::MIN as i64, i16::MAX as i64 - gap - u] {
            for dir in 0..4 {
                let (a, b) = if dir % 2 == 0 { (1, 2) } else { (2, 1) };
                let (c, d) = if dir < 2 { (3, 4) } else { (4, 3) };
                let point = |x: i32, z: i32, level: i64| {
                    let (x, z) = match dir {
                        0 => (x, z),
                        1 => (-z, x),
                        2 => (-x, -z),
                        _ => (z, -x),
                    };
                    Cell::new(
                        i32::MAX - 10000 + x,
                        i32::MIN + 10000 + z,
                        (base + level).try_into().unwrap(),
                    )
                };
                let mut edits = vec![
                    Edit::Paint(NodeId(1), point(0, 0, 0)),
                    Edit::Paint(NodeId(2), point((3 * n - 2) as i32, 0, l)),
                    Edit::Paint(NodeId(3), point(offset, -offset, gap)),
                    Edit::Paint(
                        NodeId(4),
                        point(offset, (3 * m - 2) as i32 - offset, gap + u),
                    ),
                    Edit::SetStart(Some(NodeId(a))),
                ];
                edits.extend(run(1, a, b));
                edits.extend(run(2, c, d));
                let source = Dungeon::default().edited(&edits).unwrap();
                for delta in [-1, 0, 1] {
                    let dims = Dimensions {
                        elevation_mm: e as u32,
                        step_mm: s as u32,
                        body_width_mm: 1000,
                        body_height_mm: (gap * e + delta) as u32,
                        ..Dimensions::default()
                    };
                    let dungeon = source.edited(&[Edit::SetDimensions(dims)]).unwrap();
                    let records = dungeon.records();
                    let restored = Dungeon::from_records(&records).unwrap();
                    let map = restored.compile();
                    assert_eq!(map.links().len(), 2);
                    assert_eq!(map.traversal(upper), Some(&Traversal::Stair));
                    for (id, count) in [(1, n), (2, m)] {
                        assert_eq!(
                            map.stair_flight(TransitionId(id)).unwrap().treads.len(),
                            count as usize
                        );
                    }
                    let miss = shortfall + delta * q;
                    let mut actor = map.try_preview().unwrap();
                    assert_eq!(
                        actor.try_follow(upper, |_| unreachable!()),
                        Err(FollowError::WrongOrigin)
                    );
                    if miss > 0 {
                        assert_eq!(map.traversal(lower), Some(&Traversal::Blocked(roof)));
                        assert_eq!(
                            actor.try_follow(lower, |_| unreachable!()),
                            Err(FollowError::Blocked(roof))
                        );
                        assert_eq!(actor.current(), NodeId(a));
                        totals[2] += 1;
                    } else {
                        assert_eq!(
                            map.traversal(lower),
                            Some(&Traversal::Stair),
                            "base={base}, e={e}, m={m}, n={n}, k={k}, dir={dir}, miss={miss}/{q}"
                        );
                        assert_eq!(actor.try_follow(lower, |_| false), Err(FollowError::Denied));
                        assert_eq!(actor.current(), NodeId(a));
                        assert!(actor.follow(lower));
                        assert_eq!(actor.current(), NodeId(b));
                        totals[usize::from(miss == 0)] += 1;
                    }
                    assert_eq!(records, restored.records());
                    cases += 1;
                }
            }
        }
        println!("{e},{s},{n},{m},{k},{shortfall},{q},{cases}");
    }
    println!("below,exact,above = {totals:?}");
    assert_eq!(totals, [64, 40, 64]);
}

#[test]
fn surface_precedes_tied_tread() {
    // The floor and, when present, the first upper tread are both 1750 mm above the lower tread.
    let lower = LinkId::Transition(TransitionId(1));
    let floor = Obstruction::Surface(SurfaceRef::Floor(NodeId(5)));
    for add_upper in [false, true] {
        for (a, b) in [(1, 2), (2, 1)] {
            for h in [1749, 1750, 1751] {
                let mut edits = vec![
                    Edit::Paint(NodeId(1), Cell::new(0, 0, -1)),
                    Edit::Paint(NodeId(2), Cell::new(10, 0, 3)),
                    Edit::Paint(NodeId(5), Cell::new(1, 0, 7)),
                    Edit::SetDimensions(Dimensions {
                        body_width_mm: 1000,
                        body_height_mm: h,
                        ..Dimensions::default()
                    }),
                ];
                edits.extend(run(1, a, b));
                if add_upper {
                    edits.extend([
                        Edit::Paint(NodeId(3), Cell::new(1, -1, 6)),
                        Edit::Paint(NodeId(4), Cell::new(1, 9, 10)),
                    ]);
                    edits.extend(run(2, 3, 4));
                }
                let map = Dungeon::default().edited(&edits).unwrap().compile();
                let expected = if h <= 1750 {
                    Traversal::Stair
                } else {
                    Traversal::Blocked(floor)
                };
                assert_eq!(map.traversal(lower), Some(&expected));
            }
        }
    }
}
