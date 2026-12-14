// Append after the helper functions of examples/history_cost.rs (not its main).
use bdrpg::{
    chunked::{Bucketed, Chunked},
    project::{MapId, Project},
    spatial::Edge,
};
use editor_model::{BrushShape, BrushSize, Point, Session, Tool};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Bound::*,
    path::Path,
};

fn oracle<K: std::fmt::Debug + Bucketed + Copy>(keys: impl Iterator<Item = K>, name: &str) {
    let mut bt = BTreeMap::new();
    let mut m = Chunked::default();
    for (i, k) in keys.enumerate() {
        assert_eq!(bt.insert(k, i), m.insert(k, i));
    }
    assert!(m.iter().eq(bt.iter()) && m.iter().rev().eq(bt.iter().rev()));
    let rev: Chunked<_, _> = bt.iter().rev().map(|(&k, &v)| (k, v)).collect();
    assert_eq!(m, rev);
    let keys: Vec<_> = bt.keys().copied().collect();
    for pair in keys.windows(2) {
        assert!(pair[0].bucket() <= pair[1].bucket());
    }
    let mut ranges = 0;
    for i in 0..keys.len() {
        let j = (i + 1 + i % 53).min(keys.len() - 1);
        let lo = keys[i];
        let hi = keys[j];
        let a = if i % 257 == 0 {
            Unbounded
        } else if i % 2 == 0 {
            Included(lo)
        } else {
            Excluded(lo)
        };
        let b = if i % 259 == 0 {
            Unbounded
        } else if i == j || i % 4 < 2 {
            Included(hi)
        } else {
            Excluded(hi)
        };
        assert!(m.range((a, b)).eq(bt.range((a, b))));
        ranges += 1;
    }
    for k in keys.iter().step_by(17) {
        assert_eq!(m.remove(k), bt.remove(k));
        assert_eq!(m.remove(k), None);
    }
    assert_ne!(m, rev);
    assert!(m.iter().eq(bt.iter()));
    for k in keys.iter().step_by(17) {
        assert_eq!(m.insert(*k, rev[k]), None);
    }
    assert_eq!(m, rev);
    println!(
        "oracle={name} keys={} ranges={ranges} fwd+rev eq remove reinsert ok",
        m.len()
    );
}
fn semantics() {
    let xyz = [
        i32::MIN,
        i32::MIN + 1,
        -65,
        -64,
        -17,
        -16,
        -9,
        -8,
        -7,
        -5,
        -4,
        -3,
        -1,
        0,
        1,
        3,
        4,
        5,
        7,
        8,
        9,
        15,
        16,
        17,
        63,
        64,
        i32::MAX - 1,
        i32::MAX,
    ];
    let cells: Vec<_> = xyz
        .into_iter()
        .rev()
        .flat_map(|x| {
            xyz.into_iter()
                .flat_map(move |z| [i16::MAX, 0, i16::MIN, -1, 1].map(|l| Cell::new(x, z, l)))
        })
        .collect();
    oracle(cells.iter().copied(), "Cell");
    oracle(
        cells
            .iter()
            .flat_map(|&cell| Side::ALL.map(|s| cell.edge(s))),
        "Edge",
    );
    let ids = [u64::MAX, u64::MAX - 1, 1u64 << 63, 256, 255, 128, 127, 1, 0];
    oracle(ids.into_iter().map(NodeId), "NodeId");
    oracle(ids.into_iter().map(BoundaryId), "BoundaryId");
    let c = Cell::new(i32::MAX - 1, -8, i16::MAX);
    let d = Cell::new(i32::MAX, -8, i16::MAX);
    let a = NodeId(127);
    let b = NodeId(128);
    let old = Boundary {
        id: BoundaryId(127),
        kind: BoundaryKind::Wall,
    };
    let edge = d.edge(Side::West);
    assert_eq!(edge, c.edge(Side::East));
    let map = Dungeon::default()
        .edited(&[
            Edit::Paint(a, c),
            Edit::Paint(b, d),
            Edit::SetBoundary(a, Side::East, old),
        ])
        .unwrap();
    let mut h = History::new(map.clone());
    h.commit(&[Edit::Open(b, Side::West)]).unwrap();
    assert_eq!(h.map().boundaries()[&edge].id, old.id);
    h.commit(&[Edit::ClearBoundary(a, Side::East)]).unwrap();
    h.commit(&[Edit::Open(a, Side::East)]).unwrap();
    assert_eq!(h.map().boundaries()[&edge].id, BoundaryId(128));
    assert!(h.undo());
    let saved = h.map().clone();
    assert!(h
        .commit(&[
            Edit::Open(a, Side::East),
            Edit::Open(NodeId(42), Side::East)
        ])
        .is_err());
    assert_eq!(h.map(), &saved);
    assert!(h.redo());
    assert!(h.undo());
    assert!(h.commit(&[Edit::SetBoundary(b, Side::West, old)]).is_err());
    h.commit(&[Edit::Open(b, Side::West)]).unwrap();
    assert_eq!(h.map().boundaries()[&edge].id, BoundaryId(129));
    assert!(!h.redo());
    assert_eq!(Dungeon::from_records(&h.map().records()).unwrap(), *h.map());
    assert_eq!(map.boundaries()[&edge], old);
    println!("opposite-face high-water marks, rollback, redo, branch, reload ok");
}

fn sample(
    s: &mut Session,
    shape: BrushShape,
    size: BrushSize,
    points: &[Point],
    tool: Tool,
) -> Vec<Edge> {
    s.tool = tool;
    s.brush_shape = shape;
    s.brush_size = size;
    s.begin_stroke(points[0]);
    for &p in &points[1..] {
        s.extend_stroke(p);
    }
    let e = s.stroke().unwrap().edges().to_vec();
    assert_eq!(e.iter().collect::<BTreeSet<_>>().len(), e.len());
    assert!(
        !e.is_empty()
            && e.iter()
                .all(|edge| s.map().dungeon().boundaries().contains_key(edge))
    );
    assert!(s.finish_stroke().unwrap());
    e
}

fn release(p: &mut Project, id: MapId) -> usize {
    let m = p.remove_map(id).unwrap();
    let a = live();
    let keep = m.dungeon().clone();
    let b = live();
    drop(m);
    let c = live();
    // The clone pins the current buckets. Subtract its indexes, identical to the
    // map's indexes. The remainder is history + name/metadata, measured on a blank log too.
    let freed = b - c;
    let indices = b - a;
    drop(keep);
    freed - indices
}
fn commands(edges: &[Edge], open: bool) -> Vec<Edit> {
    edges
        .iter()
        .map(|&e| {
            let [[x, z], [end, _]] = e.endpoints();
            let node = grid_node(128, x as usize, z as usize);
            let side = if x == end { Side::West } else { Side::North };
            assert_eq!(Cell::new(x as i32, z as i32, 0).edge(side), e);
            if open {
                Edit::Open(node, side)
            } else {
                Edit::SetBoundary(
                    node,
                    side,
                    Boundary {
                        id: BoundaryId(node.0 * 2 - u64::from(side == Side::North)),
                        kind: BoundaryKind::Wall,
                    },
                )
            }
        })
        .collect()
}

fn check(
    name: &str,
    mut session: Session,
    size: BrushSize,
    shape: BrushShape,
    points: &[Point],
    n: u64,
) {
    let mut records = session.map().dungeon().records();
    let edges = sample(&mut session, shape, size, points, Tool::Opening);
    let buckets = edges
        .iter()
        .map(|e| e.bucket())
        .collect::<BTreeSet<_>>()
        .len();
    assert!(session.unsaved());
    assert_eq!(edges, sample(&mut session, shape, size, points, Tool::Wall));
    assert!(!session.unsaved());
    assert!(session.undo());
    assert!(session.unsaved());
    assert!(session.redo());
    assert!(!session.unsaved());
    let open = commands(&edges, true);
    let wall = commands(&edges, false);
    drop(session);
    let outside = live();
    let mut p = Project::default();
    p.add_map("A".into(), Dungeon::from_records(&records).unwrap())
        .unwrap();
    let fixed = release(&mut p, MapId(1));
    drop(p);
    assert_eq!(outside, live());
    let mut p = Project::default();
    for id in 1..=n {
        records.start = Some(NodeId(id));
        assert_eq!(
            p.add_map("A".into(), Dungeon::from_records(&records).unwrap())
                .unwrap(),
            MapId(id)
        );
    }
    let base = live();
    let mut stages = [0; 3];
    for (phase, out) in stages.iter_mut().enumerate() {
        for i in 1..=n {
            let id = MapId(i);
            for j in 0..50 {
                let on = j % 2 == 0;
                match phase {
                    0 if name == "ordinary" => {
                        let edits: Vec<_> = (32..96)
                            .map(|x| Edit::Open(grid_node(128, x, 8 * i as usize + j), Side::North))
                            .collect();
                        p.edit_map(id, &edits).unwrap();
                    }
                    0 => p.edit_map(id, if on { &open } else { &wall }).unwrap(),
                    1 => assert!(p.undo_map(id)),
                    _ => assert!(p.redo_map(id)),
                }
                let map = p.maps()[&id].dungeon();
                assert_eq!(map.next_boundary_id(), Some(BoundaryId(32769)));
                assert_eq!(map.start(), Some(NodeId(i)));
                if name != "ordinary" {
                    for (e, cmd) in edges.iter().zip(&wall) {
                        let Edit::SetBoundary(_, _, expected) = cmd else {
                            unreachable!()
                        };
                        let v = map.boundaries()[e];
                        assert_eq!(v.id, expected.id);
                        assert_eq!(
                            v.kind,
                            if on {
                                BoundaryKind::Opening
                            } else {
                                BoundaryKind::Wall
                            }
                        );
                    }
                }
            }
            if name == "ordinary" {
                let d = p.maps()[&id].dungeon();
                for (&edge, b) in d.boundaries().iter() {
                    let k = b.id.0 - 1;
                    let z = k / 256;
                    let x = k / 2 % 128;
                    let side = if k % 2 == 0 { Side::North } else { Side::West };
                    assert_eq!(edge, Cell::new(x as i32, z as i32, 0).edge(side));
                    let is_open = phase != 1
                        && side == Side::North
                        && (32..96).contains(&x)
                        && (8 * i..8 * i + 50).contains(&z);
                    assert_eq!(
                        b.kind,
                        if is_open {
                            BoundaryKind::Opening
                        } else {
                            BoundaryKind::Wall
                        }
                    );
                }
            }
            if phase == 1 {
                assert!(!p.undo_map(id));
            } else {
                assert!(!p.redo_map(id));
            }
            if phase == 0 && (i == 1 || i == 4 || i == 8) {
                println!("case={name} edited_maps={i} live_gain_B={}", live() - base);
            }
        }
        *out = live() - base;
    }
    assert_eq!(stages[1], stages[2]);
    let rss_redone = rss_kib();
    let mut total = 0;
    for i in (1..=n).rev() {
        let freed = release(&mut p, MapId(i)) - fixed;
        assert_eq!(freed * n as usize, stages[2]);
        total += freed;
    }
    assert_eq!(total, stages[2]);
    drop(p);
    assert_eq!(outside, live());
    println!("case={name} maps={n} sides={} buckets={buckets} edited_B={} undo_B={} redo_B={} log_drop_B={total} within={} rss_redone_KiB={:?} rss_after_drop_KiB={:?}",edges.len(),stages[0],stages[1],stages[2],total<=256*1024*1024,rss_redone,rss_kib());
}

fn main() {
    use BrushShape::*;
    use BrushSize::*;
    semantics();
    let dir = Path::new("fixture");
    std::fs::create_dir(dir).unwrap();
    let mut p = Project::default();
    p.add_map("A".into(), initial_map(128, true)).unwrap();
    p.save(dir).unwrap();
    drop(p);
    let open = || Session::open(dir, None).unwrap();
    let row = [(32.2, 8.1), (95.8, 8.1)];
    let wide = [(0.2, 63.1), (126.8, 63.1)];
    let rect = [(0.2, 0.2), (126.2, 126.2)];
    let u = [(0.1, 7.0), (80., 7.), (80., 23.), (0., 23.)];
    let l = [(1.1, 7.), (126., 7.), (126., 126.)];
    let mut zig = vec![(0.1, 8.)];
    for i in 0..8 {
        let x = if i % 2 == 0 { 127. } else { 0. };
        let z = 8. + 16. * i as f32;
        if i > 0 {
            zig.push((127. - x, z));
        }
        zig.push((x, z));
    }
    check("ordinary", open(), One, Line, &row, 8);
    check("bands", open(), Two, Line, &wide, 8);
    check("perimeter1", open(), One, Rectangle, &rect, 8);
    check("perimeter2", open(), Two, Rectangle, &rect, 8);
    check("U", open(), Two, Freehand, &u, 8);
    check("L", open(), Three, Freehand, &l, 8);
    check("zigzag", open(), One, Freehand, &zig, 1);

}
