// R1b reviewer probe for PR #88. Copied into tests/ temporarily; never committed by the reviewer.
#[allow(dead_code)]
#[path = "../examples/reachability.rs"]
mod reachability;

use bdrpg::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, NodeId, Transition, TransitionId,
    TransitionKind,
};
use bdrpg::navigation::{CompiledMap, FollowError, Traversal};
use bdrpg::spatial::{Cell, Side};
use reachability::{analyze, render};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

/// xorshift64*, a different generator from R1's LCG.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Oracle: the set of spaces each space can reach, by depth-first search from every space
/// over links whose compiled traversal is Walk, Stair or Portal. A space has a way back iff
/// Start is in its closure.
fn closure(map: &CompiledMap) -> BTreeMap<NodeId, BTreeSet<NodeId>> {
    let mut out: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
    for (&id, link) in map.links() {
        match map.traversal(id) {
            Some(Traversal::Walk | Traversal::Stair | Traversal::Portal) => {
                out.entry(link.from).or_default().push(link.to)
            }
            _ => {}
        }
    }
    let mut all = BTreeMap::new();
    for &n in map.floors().keys() {
        let mut seen = BTreeSet::from([n]);
        let mut stack = vec![n];
        while let Some(x) = stack.pop() {
            for &y in out.get(&x).into_iter().flatten() {
                if seen.insert(y) {
                    stack.push(y);
                }
            }
        }
        all.insert(n, seen);
    }
    all
}

#[test]
fn r1b_random_maps_match_closure_oracle() {
    sweep(0x5eed_88b1, 5, &[0, 0, 0, 0, 1, 3, 4, 6, 7, 8, 12, 16]);
    sweep(0x5eed_88b2, 3, &[0, 0, 0, 0, 0, 0, 0, 4, 8]);
}

fn sweep(seed: u64, grid: u64, levels: &[i16]) {
    let mut rng = Rng(seed);
    let kinds = [BoundaryKind::Wall, BoundaryKind::Door, BoundaryKind::Opening];
    let (mut maps, mut nwb, mut unreach, mut errs, mut big, mut runs, mut missing) = (0, 0, 0, 0, 0, 0, 0);
    for _ in 0..5000 {
        let mut d = Dungeon::default();
        let mut nodes = Vec::new();
        let n = 1 + rng.below(16);
        for i in 1..=n {
            let cell = Cell::new(
                rng.below(grid) as i32 - 2,
                rng.below(grid) as i32 - 2,
                levels[rng.below(levels.len() as u64) as usize],
            );
            if let Ok(next) = d.edited(&[Edit::Paint(NodeId(i * 3), cell)]) {
                d = next;
                nodes.push(NodeId(i * 3));
            }
        }
        if nodes.is_empty() {
            continue;
        }
        let pick = |rng: &mut Rng| nodes[rng.below(nodes.len() as u64) as usize];
        for b in 1..=rng.below(7) {
            let e = Edit::SetBoundary(
                pick(&mut rng),
                Side::ALL[rng.below(4) as usize],
                Boundary { id: BoundaryId(b), kind: kinds[rng.below(3) as usize] },
            );
            if let Ok(next) = d.edited(&[e]) {
                d = next;
            }
        }
        for t in 1..=rng.below(7) {
            let (from, to) = (pick(&mut rng), pick(&mut rng));
            let kind = [TransitionKind::Portal, TransitionKind::Stair][rng.below(2) as usize];
            let add = Edit::AddTransition(Transition { id: TransitionId(t), from, to, kind });
            if let Ok(next) = d.edited(&[add]) {
                d = next;
                if kind == TransitionKind::Stair && rng.below(3) != 0 {
                    if let Ok(next) = d.edited(&[Edit::SetStairRun(TransitionId(t), true)]) {
                        d = next;
                        runs += 1;
                    }
                }
            }
        }
        let start = if rng.below(20) == 0 { None } else { Some(pick(&mut rng)) };
        d = d.edited(&[Edit::SetStart(start)]).unwrap();
        let map = d.compile();
        maps += 1;
        let result = analyze(&map);
        let Some(start) = start else {
            assert_eq!(result, Err(FollowError::MissingStart));
            missing += 1;
            continue;
        };
        if let Some(&cause) = map.obstructed_floors().get(&start) {
            assert_eq!(result, Err(FollowError::Blocked(cause)), "{d:?}");
            errs += 1;
            continue;
        }
        let r = result.expect("unobstructed start analyses");
        let c = closure(&map);
        let reach = &c[&start];
        let floors: BTreeSet<NodeId> = map.floors().keys().copied().collect();
        assert_eq!(&r.reachable, reach, "{d:?}");
        assert_eq!(r.unreachable, floors.difference(reach).copied().collect(), "{d:?}");
        let back: BTreeSet<NodeId> =
            reach.iter().copied().filter(|n| !c[n].contains(&start)).collect();
        assert_eq!(r.no_way_back, back, "{d:?}");
        // The rendered text lists exactly the two sets, in order, one line each.
        let text = render(&map, &r);
        let lines = text.lines().filter(|l| l.starts_with("  ")).count();
        assert_eq!(lines, r.unreachable.len() + r.no_way_back.len());
        if !r.no_way_back.is_empty() { nwb += 1; }
        if !r.unreachable.is_empty() { unreach += 1; }
        if r.reachable.len() >= 6 { big += 1; }
    }
    println!("R1B grid={grid} maps={maps} with_no_way_back={nwb} with_unreachable={unreach} missing_start={missing} obstructed_start={errs} reachable>=6={big} stair_runs={runs}");
}

/// A one-wide square spiral inward from the corner: every route is as long as the map.
fn spiral(side: i32) -> Dungeon {
    let mut cells = Vec::new();
    // Walls of the spiral are the odd rings; paint the path cells only.
    let (mut x0, mut z0, mut x1, mut z1) = (0, 0, side - 1, side - 1);
    while x0 <= x1 && z0 <= z1 {
        for x in x0..=x1 { cells.push((x, z0)); }
        for z in z0 + 1..=z1 { cells.push((x1, z)); }
        if z1 > z0 { for x in (x0..x1).rev() { cells.push((x, z1)); } }
        if x1 > x0 { for z in (z0 + 2..z1).rev() { cells.push((x0, z)); } }
        // Step two rings in, leaving a one-cell gap ring, and join with one cell.
        if z0 + 2 <= z1 - 2 { cells.push((x0 + 1, z0 + 2)); }
        x0 += 2; z0 += 2; x1 -= 2; z1 -= 2;
    }
    let mut seen = BTreeSet::new();
    let mut edits = Vec::new();
    for (i, &(x, z)) in cells.iter().enumerate() {
        if seen.insert((x, z)) {
            edits.push(Edit::Paint(NodeId(i as u64 + 1), Cell::new(x, z, 0)));
        }
    }
    edits.push(Edit::SetStart(Some(NodeId(1))));
    Dungeon::default().edited(&edits).unwrap()
}

#[test]
#[ignore]
fn r1b_timing() {
    for side in [64, 128, 182] {
        let d = spiral(side);
        let map = d.compile();
        let mut samples = Vec::new();
        let mut depth = 0;
        for _ in 0..3 {
            let t = Instant::now();
            let r = analyze(&map).unwrap();
            samples.push(t.elapsed().as_secs_f64());
            assert!(r.unreachable.is_empty() && r.no_way_back.is_empty(), "spiral {side} is connected");
            depth = r.reachable.len();
        }
        println!("R1B spiral side={side} spaces={} reachable={depth} links={} analyze_s={samples:.3?}", map.floors().len(), map.links().len());
    }
}
