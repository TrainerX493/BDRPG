use bdrpg::dungeon::{Dungeon, Edit, NodeId};
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, FollowError, Link, LinkId, Travel, Traversal};
use bdrpg::spatial::Cell;
use std::collections::BTreeMap;

// Row order by z and then x. IDs are not position indices; the two outside
// IDs on the center row would even coincide if rounded to binary64.
const BOARD: [(NodeId, [i32; 2]); 9] = [
    (NodeId(13), [-1, -1]),
    (NodeId(26), [0, -1]),
    (NodeId(89), [1, -1]),
    (NodeId((1_u64 << 53) + 3), [-1, 0]),
    (NodeId(61), [0, 0]),
    (NodeId((1_u64 << 53) + 4), [1, 0]),
    (NodeId(37), [-1, 1]),
    (NodeId(11), [0, 1]),
    (NodeId(7), [1, 1]),
];

type MinMoves = [Option<usize>; BOARD.len()];

fn authored_minimum_moves(occupied: &[usize]) -> [MinMoves; BOARD.len()] {
    let mut moves = [[None; BOARD.len()]; BOARD.len()];
    for &from in occupied {
        moves[from][from] = Some(0);
        let [x, z] = BOARD[from].1;
        for &to in occupied {
            let [tx, tz] = BOARD[to].1;
            if x.abs_diff(tx) + z.abs_diff(tz) == 1 {
                moves[from][to] = Some(1);
            }
        }
    }

    // All-pairs distance relaxation on authored coordinates only. Each
    // iteration admits one more occupied tile as an intermediate stop.
    for &via in occupied {
        for &from in occupied {
            for &to in occupied {
                if let (Some(a), Some(b)) = (moves[from][via], moves[via][to]) {
                    let candidate = a + b;
                    if moves[from][to].is_none_or(|best| candidate < best) {
                        moves[from][to] = Some(candidate);
                    }
                }
            }
        }
    }
    moves
}

fn observed_minimum_moves(
    map: &CompiledMap,
    mask: u16,
    occupied: &[usize],
    start: usize,
) -> MinMoves {
    let tile = |slot: usize| BOARD[slot].0;
    let mut minimum = [None; BOARD.len()];
    minimum[start] = Some(0);
    let mut layer = vec![vec![start]];
    let mut depth = 0;
    while !layer.is_empty() {
        assert!(
            depth < occupied.len(),
            "too many layers for mask {mask:09b}"
        );
        let mut next = Vec::new();
        for path in layer {
            let from = tile(*path.last().unwrap());
            for &target in occupied {
                // Replay a committed path from the real Start. Ask every
                // authored destination, not just already compiled links.
                let mut preview = map.try_preview().expect("plain floor Start");
                assert_eq!(preview.current(), tile(start), "mask {mask:09b}");
                for leg in path.windows(2) {
                    let step = LinkId::Neighbor(tile(leg[0]), tile(leg[1]));
                    assert!(preview.follow(step), "mask {mask:09b}: replay {step:?}");
                    assert_eq!(preview.current(), tile(leg[1]), "replay {step:?}");
                }
                assert_eq!(preview.current(), from);

                let to = tile(target);
                let step = LinkId::Neighbor(from, to);
                match preview.try_follow(step, |_| true) {
                    Ok(()) => {
                        assert_eq!(preview.current(), to, "mask {mask:09b}: {step:?}");
                        assert_eq!(map.traversal(step), Some(&Traversal::Walk), "{step:?}");
                        // Tile identity suffices here: one immutable map and
                        // no movement state other than the current tile.
                        if minimum[target].is_none() {
                            minimum[target] = Some(depth + 1);
                            let mut path = path.clone();
                            path.push(target);
                            next.push(path);
                        }
                    }
                    Err(error) => {
                        assert_eq!(error, FollowError::MissingLink(step), "mask {mask:09b}");
                        assert_eq!(preview.current(), from, "refused {step:?} moved");
                    }
                }
            }
        }
        layer = next;
        depth += 1;
    }
    minimum
}

#[test]
fn ordinary_four_way_preview_matches_authored_minimum_moves() {
    // These witnesses are part of the exhaustive board, not special modes.
    let mask_of = |slots: &[usize]| slots.iter().fold(0u16, |mask, &slot| mask | (1u16 << slot));
    let fork = mask_of(&[1, 4, 6, 7, 8]);
    let gap = mask_of(&[3, 5, 8]);
    let (mut masks, mut starts, mut witnesses) = (0, 0, 0);

    for mask in 1u16..(1u16 << BOARD.len()) {
        masks += 1;
        let occupied: Vec<_> = (0..BOARD.len())
            .filter(|&slot| mask & (1u16 << slot) != 0)
            .collect();
        let expected = authored_minimum_moves(&occupied);
        let mut links = BTreeMap::new();
        let mut edits = vec![
            Edit::SetExteriorWalls(false),
            Edit::SetDimensions(Dimensions {
                cell_mm: 2_000,
                body_width_mm: 500,
                ..Dimensions::default()
            }),
        ];
        for &i in &occupied {
            let (from, [x, z]) = BOARD[i];
            edits.push(Edit::Paint(from, Cell::new(x, z, 0)));
            for &j in &occupied {
                if expected[i][j] == Some(1) {
                    let to = BOARD[j].0;
                    links.insert(
                        LinkId::Neighbor(from, to),
                        Link {
                            from,
                            to,
                            travel: Travel::Walk,
                        },
                    );
                }
            }
        }
        let authored = Dungeon::default()
            .edited(&edits)
            .expect("plain authored floors");

        for &start in &occupied {
            starts += 1;
            let id = BOARD[start].0;
            let map = authored
                .edited(&[Edit::SetStart(Some(id))])
                .expect("authored Start")
                .compile();
            // Exact keys and link payloads also catch extra destinations that
            // are not among the valid authored IDs requested by Preview.
            assert_eq!(map.links(), &links, "mask {mask:09b}, Start {id:?}");

            let actual = observed_minimum_moves(&map, mask, &occupied, start);
            // Minimum move counts determine the set reached at every prefix
            // length, and None means an absent or unreachable tile.
            assert_eq!(actual, expected[start], "mask {mask:09b}, Start {id:?}");

            if mask == fork && start == 6 {
                // (-1,1) reaches (0,1) in one and (0,0) in two, not via
                // the corner touch; the two arms extend to (1,1)/(0,-1).
                assert_eq!(
                    actual,
                    [
                        None,
                        Some(3),
                        None,
                        None,
                        Some(2),
                        None,
                        Some(0),
                        Some(1),
                        Some(2)
                    ]
                );
                witnesses += 1;
            }
            if mask == gap && start == 3 {
                // Empty (0,0) leaves the whole wing unreachable from (-1,0).
                assert_eq!((actual[5], actual[8]), (None, None));
                witnesses += 1;
            }
            if mask == gap && start == 5 {
                // From (1,0) the wing still has a real open move to (1,1).
                assert_eq!((actual[3], actual[8]), (None, Some(1)));
                witnesses += 1;
            }
        }
    }
    assert_eq!((masks, starts, witnesses), (511, 2_304, 3));
}

#[test]
fn ordinary_four_way_sparse_extrema_match_authored_links_and_preview_steps() {
    // Opposite ends of each axis have the same other coordinate, so a
    // wrapping neighbor would add a false link. All IDs share their low 32 bits.
    let (min, max) = (i32::MIN, i32::MAX);
    let sites = [
        (NodeId(0x8000_0000_0000_0041), [max, -37]),
        (NodeId(0xffff_ffff_0000_0041), [max - 1, -37]),
        (NodeId(0x0000_0001_0000_0041), [max, -36]),
        (NodeId(0x0040_0000_0000_0041), [min, -37]),
        (NodeId(0x4000_0001_0000_0041), [min + 1, -37]),
        (NodeId(0x8000_0001_0000_0041), [112, max]),
        (NodeId(0x4000_0000_0000_0041), [112, max - 1]),
        (NodeId(0x0000_0010_0000_0041), [112, min]),
        (NodeId(0x0400_0010_0000_0041), [112, min + 1]),
    ];

    // R3 compares authored differences in exact arithmetic, not offered neighbors.
    let mut expected = BTreeMap::new();
    for (from, [x, z]) in sites {
        for (to, [tx, tz]) in sites {
            let dx = (i64::from(x) - i64::from(tx)).abs();
            let dz = (i64::from(z) - i64::from(tz)).abs();
            if dx + dz == 1 {
                expected.insert(
                    LinkId::Neighbor(from, to),
                    Link {
                        from,
                        to,
                        travel: Travel::Walk,
                    },
                );
            }
        }
    }
    assert_eq!(expected.len(), 10);

    let mut edits = vec![Edit::SetExteriorWalls(false)];
    edits.extend(sites.map(|(id, [x, z])| Edit::Paint(id, Cell::new(x, z, 0))));
    let map = Dungeon::default()
        .edited(&edits)
        .expect("ordinary authored floors at cell limits")
        .compile();
    assert_eq!(map.links(), &expected);

    for (&request, &Link { from, to, .. }) in &expected {
        assert_eq!(
            map.traversal(request),
            Some(&Traversal::Walk),
            "{request:?}"
        );
        let mut preview = map.try_preview_at(from).expect("authored origin");
        let before = preview.current();
        assert_eq!(before, from, "{request:?}");
        assert!(preview.follow(request), "{request:?}");
        let after = preview.current();
        assert_eq!(after, to, "{request:?}");
        eprintln!("{request:?}: {before:?} -> {after:?}");
    }
}
