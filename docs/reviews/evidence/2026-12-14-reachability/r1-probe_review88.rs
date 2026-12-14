// Reviewer probe for PR #88 (not part of the PR). Copied into tests/ temporarily.
#[allow(dead_code)]
#[path = "../examples/reachability.rs"]
mod reachability;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::navigation::{CompiledMap, Traversal};
use bdrpg::spatial::{Cell, Side};
use reachability::analyze;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::time::Instant;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Oracle independent of Preview: a link is followable iff its compiled traversal is
/// Walk, Stair or Portal. Reachability forward from start, return set by reverse BFS
/// over the whole followable graph.
fn oracle(map: &CompiledMap, start: NodeId) -> (BTreeSet<NodeId>, BTreeSet<NodeId>, BTreeSet<NodeId>) {
    let mut fwd: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    let mut rev: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    for (&id, link) in map.links() {
        let ok = matches!(
            map.traversal(id),
            Some(Traversal::Walk | Traversal::Stair | Traversal::Portal)
        );
        if ok {
            fwd.entry(link.from).or_default().push(link.to);
            rev.entry(link.to).or_default().push(link.from);
        }
    }
    let bfs = |g: &BTreeMap<NodeId, Vec<NodeId>>| {
        let mut seen = BTreeSet::from([start]);
        let mut q = VecDeque::from([start]);
        while let Some(n) = q.pop_front() {
            for &m in g.get(&n).into_iter().flatten() {
                if seen.insert(m) {
                    q.push_back(m);
                }
            }
        }
        seen
    };
    let reach = bfs(&fwd);
    let back = bfs(&rev);
    let unreachable = map.floors().keys().copied().filter(|n| !reach.contains(n)).collect();
    let nwb = reach.difference(&back).copied().collect();
    (reach, unreachable, nwb)
}

#[test]
fn probe_random_maps_match_oracle() {
    let mut rng = Lcg(0x88);
    let levels = [0i16, 0, 0, 1, 2, 4, 7, 12];
    let sides = [Side::North, Side::East, Side::South, Side::West];
    let kinds = [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening];
    let (mut maps, mut nontrivial, mut with_nwb, mut with_unreach, mut errs) = (0, 0, 0, 0, 0);
    for _ in 0..3000 {
        let mut d = Dungeon::default();
        let n = 2 + rng.below(9);
        let mut nodes = Vec::new();
        for i in 1..=n {
            let cell = Cell::new(rng.below(4) as i32, rng.below(4) as i32, levels[rng.below(8) as usize]);
            if let Ok(next) = d.edited(&[Edit::Paint(NodeId(i), cell)]) {
                d = next;
                nodes.push(NodeId(i));
            }
        }
        if nodes.is_empty() {
            continue;
        }
        let mut bid = 1;
        for _ in 0..rng.below(5) {
            let node = nodes[rng.below(nodes.len() as u64) as usize];
            let e = Edit::SetBoundary(node, sides[rng.below(4) as usize], Boundary { id: BoundaryId(bid), kind: kinds[rng.below(3) as usize] });
            bid += 1;
            if let Ok(next) = d.edited(&[e]) { d = next; }
        }
        for t in 1..=rng.below(5) {
            let from = nodes[rng.below(nodes.len() as u64) as usize];
            let to = nodes[rng.below(nodes.len() as u64) as usize];
            let kind = if rng.below(2) == 0 { TransitionKind::Portal } else { TransitionKind::Stair };
            if let Ok(next) = d.edited(&[Edit::AddTransition(Transition { id: TransitionId(t), from, to, kind })]) {
                d = next;
                if kind == TransitionKind::Stair && rng.below(2) == 0 {
                    if let Ok(next) = d.edited(&[Edit::SetStairRun(TransitionId(t), true)]) { d = next; }
                }
            }
        }
        let start = nodes[rng.below(nodes.len() as u64) as usize];
        d = d.edited(&[Edit::SetStart(Some(start))]).unwrap();
        let map = d.compile();
        maps += 1;
        match analyze(&map) {
            Err(_) => {
                errs += 1;
                assert!(map.obstructed_floors().contains_key(&start));
            }
            Ok(r) => {
                let (reach, unreach, nwb) = oracle(&map, start);
                assert_eq!(r.reachable, reach, "{d:?}");
                assert_eq!(r.unreachable, unreach, "{d:?}");
                assert_eq!(r.no_way_back, nwb, "{d:?}");
                assert_eq!(r.start, start);
                // Partition: reachable ∪ unreachable = floors, disjoint; nwb ⊆ reachable.
                assert_eq!(r.reachable.len() + r.unreachable.len(), map.floors().len());
                assert!(r.no_way_back.is_subset(&r.reachable));
                if r.reachable.len() > 1 { nontrivial += 1; }
                if !r.no_way_back.is_empty() { with_nwb += 1; }
                if !r.unreachable.is_empty() { with_unreach += 1; }
            }
        }
    }
    println!("PROBE maps={maps} nontrivial={nontrivial} with_no_way_back={with_nwb} with_unreachable={with_unreach} start_errors={errs}");
}

fn timed(label: &str, d: &Dungeon) {
    let map = d.compile();
    let mut samples = Vec::new();
    for _ in 0..3 {
        let t = Instant::now();
        let r = analyze(&map).unwrap();
        samples.push(t.elapsed().as_secs_f64());
        assert!(r.unreachable.is_empty() && r.no_way_back.is_empty());
    }
    println!("PROBE {label} spaces={} analyze_s={:.3?}", map.floors().len(), samples);
}

/// A one-wide serpentine corridor: worst case for replaying the route from Start.
fn snake(n: u64) -> Dungeon {
    let width = 128i64;
    let mut edits = Vec::new();
    for i in 0..n as i64 {
        let row = i / width;
        let col = if row % 2 == 0 { i % width } else { width - 1 - i % width };
        // Rows two apart so neighbouring rows don't touch; a connector cell joins them.
        edits.push(Edit::Paint(NodeId(i as u64 + 1), Cell::new(col as i32, (row * 2) as i32, 0)));
    }
    let mut next = n + 1;
    let rows = (n as i64 + width - 1) / width;
    for row in 0..rows - 1 {
        let col = if row % 2 == 0 { width - 1 } else { 0 };
        edits.push(Edit::Paint(NodeId(next), Cell::new(col as i32, (row * 2 + 1) as i32, 0)));
        next += 1;
    }
    edits.push(Edit::SetStart(Some(NodeId(1))));
    Dungeon::default().edited(&edits).unwrap()
}

fn square(side: i32) -> Dungeon {
    let mut edits = Vec::new();
    let mut id = 1;
    for x in 0..side {
        for z in 0..side {
            edits.push(Edit::Paint(NodeId(id), Cell::new(x, z, 0)));
            id += 1;
        }
    }
    edits.push(Edit::SetStart(Some(NodeId(1))));
    Dungeon::default().edited(&edits).unwrap()
}

#[test]
#[ignore]
fn probe_timing() {
    for side in [64, 128] {
        timed(&format!("square{side}"), &square(side));
    }
    for n in [4096, 8192, 16384] {
        timed(&format!("snake{n}"), &snake(n));
    }
}
