//! Culvert Crossing: walk under a bridge, climb the stairs and cross back over the same column.
#![cfg(not(target_family = "wasm"))]
#[path = "../fixtures/bridge.rs"]
mod bridge;
mod common;

use bdrpg::dungeon::{Dungeon, Edit, NodeId, TransitionKind};
use bdrpg::layout::SurfaceRef;
use bdrpg::metrics::Dimensions;
use bdrpg::navigation::{CompiledMap, FollowError, LinkId, Obstruction, Travel, Traversal};
use bdrpg::project::{MapId, Project};
use bdrpg::spatial::{Cell, Side};
use common::TestDir;
use serde::Deserialize;
use std::fs;

const TOUR: &str = include_str!("../fixtures/bridge-tour.json");

/// The editor's `--tour` script: a label seed, destination Tile Space IDs and camera turns.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Tour {
    #[allow(dead_code)]
    seed: u64,
    steps: Vec<Step>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Step {
    Destination(u64),
    Turn(Turn),
}

/// Turns face the camera along each leg and never move the walker.
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Turn {
    Left,
    Right,
}

/// The tour's destinations, in order.
fn steps() -> Vec<NodeId> {
    assert!(TOUR.len() <= 4096, "the editor reads at most 4096 bytes");
    let tour: Tour = serde_json::from_str(TOUR).unwrap();
    assert!((1..=32).contains(&tour.steps.len()));
    let mut heading = 0;
    let mut destinations = Vec::new();
    for step in tour.steps {
        match step {
            Step::Destination(id) => destinations.push(NodeId(id)),
            Step::Turn(Turn::Right) => heading += 1,
            Step::Turn(Turn::Left) => heading -= 1,
        }
    }
    // East, north, west, then south across the bridge.
    assert_eq!(heading, -2);
    destinations
}

fn under() -> NodeId {
    bridge::node(false, 4, 3)
}

fn over() -> NodeId {
    bridge::node(true, 4, 3)
}

/// The tour's walk as (from, to, travel). Every step is the only link to its destination,
/// is physically clear and asks for runtime permission exactly once.
fn walk(map: &CompiledMap, steps: &[NodeId]) -> Vec<(u64, u64, Travel)> {
    let mut player = map.try_preview().unwrap();
    let mut trace = Vec::new();
    for &to in steps {
        let from = player.current();
        let links: Vec<_> = map
            .links()
            .iter()
            .filter(|(_, link)| link.from == from && link.to == to)
            .collect();
        assert_eq!(links.len(), 1, "one link from {} to {}", from.0, to.0);
        let (&id, link) = links[0];
        let mut asked = 0;
        player
            .try_follow(id, |_| {
                asked += 1;
                true
            })
            .unwrap_or_else(|e| panic!("{} -> {}: {e:?}", from.0, to.0));
        assert_eq!(asked, 1);
        assert_eq!(player.current(), to);
        trace.push((from.0, to.0, link.travel));
    }
    trace
}

fn expected_trace() -> Vec<(u64, u64, Travel)> {
    let walk = |from, to| (from, to, Travel::Walk);
    let mut trace: Vec<_> = (31..39).map(|n| walk(n, n + 1)).collect();
    trace.push((39, 119, Travel::Transition(TransitionKind::Stair)));
    trace.extend((116..=119).rev().map(|n| walk(n, n - 1)));
    trace.extend([
        walk(115, 125),
        walk(125, 135),
        walk(135, 145),
        walk(145, 155),
    ]);
    trace
}

#[test]
fn the_tour_walks_under_the_bridge_climbs_and_crosses_over_the_same_cell() {
    let map = bridge::map();
    assert_eq!(map.start(), Some(bridge::START));
    // One column, two Tile Spaces: the culvert floor and the deck one wall height above it.
    assert_eq!(map.at(Cell::new(4, 3, 0)), Some(under()));
    assert_eq!(map.at(Cell::new(4, 3, bridge::DECK_LEVEL)), Some(over()));
    assert_ne!(under(), over());

    let compiled = map.compile();
    assert!(compiled.obstructed_floors().is_empty());
    let trace = walk(&compiled, &steps());
    assert_eq!(trace, expected_trace());
    let visited: Vec<_> = trace.iter().map(|&(_, to, _)| NodeId(to)).collect();
    let below = visited.iter().position(|&n| n == under()).unwrap();
    let above = visited.iter().position(|&n| n == over()).unwrap();
    assert!(below < above, "under the bridge first, then over it");
    assert_eq!(trace[below - 1].2, Travel::Walk);

    // The column itself is no shortcut: nothing links the two floors directly.
    assert!(compiled.links().values().all(|link| {
        let ends = [link.from, link.to];
        !(ends.contains(&under()) && ends.contains(&over()))
    }));
    // The stair climbs both ways, so the walk can return under the bridge.
    for id in [bridge::UP, bridge::DOWN] {
        assert_eq!(
            compiled.traversal(LinkId::Transition(id)),
            Some(&Traversal::Stair)
        );
    }
    let head = compiled.links()[&LinkId::Transition(bridge::DOWN)];
    assert_eq!(
        (head.from, head.to),
        (bridge::STAIR_HEAD, bridge::STAIR_FOOT)
    );
}

#[test]
fn both_tile_spaces_keep_their_ids_through_save_and_reload() {
    let dir = TestDir::new();
    let map = bridge::map();
    let mut project = Project::default();
    let id = project
        .add_map("Culvert Crossing".into(), map.clone())
        .unwrap();
    assert_eq!(id, MapId(1));
    project.save(&dir.0).unwrap();
    let path = dir.0.join("project.json");
    let bytes = fs::read(&path).unwrap();

    let reopened = Project::open(&dir.0).unwrap();
    let saved = &reopened.maps()[&MapId(1)];
    assert_eq!(saved.name, "Culvert Crossing");
    let dungeon = saved.dungeon();
    assert_eq!(dungeon.records(), map.records());
    assert_eq!(dungeon.at(Cell::new(4, 3, 0)), Some(under()));
    assert_eq!(
        dungeon.at(Cell::new(4, 3, bridge::DECK_LEVEL)),
        Some(over())
    );
    let compiled = dungeon.compile();
    assert_eq!(compiled, map.compile());
    assert_eq!(walk(&compiled, &steps()), expected_trace());

    reopened.save(&dir.0).unwrap();
    assert_eq!(bytes, fs::read(path).unwrap());
}

/// Walk the tour as far as the floor before the bridge, then try to step under it.
fn step_under(map: &Dungeon) -> (CompiledMap, Result<(), FollowError>) {
    step_under_compiled(map.compile())
}

fn step_under_compiled(compiled: CompiledMap) -> (CompiledMap, Result<(), FollowError>) {
    let before = bridge::node(false, 3, 3);
    let approach: Vec<_> = steps().into_iter().take_while(|&n| n != under()).collect();
    assert_eq!(approach.last(), Some(&before));
    let mut player = compiled.try_preview().unwrap();
    for &to in &approach {
        assert!(player.follow(LinkId::Neighbor(player.current(), to)));
    }
    let mut asked = 0;
    let result = player.try_follow(LinkId::Neighbor(before, under()), |_| {
        asked += 1;
        true
    });
    // A blocked step stops before runtime permission and leaves the walker where it was.
    assert_eq!(asked, usize::from(result.is_ok()));
    let after = player.current();
    assert_eq!(after, if result.is_ok() { under() } else { before });
    (compiled, result)
}

#[test]
fn a_bridge_lower_than_the_walker_blocks_the_culvert_before_permission() {
    let low = |level| {
        bridge::map()
            .edited(&[Edit::Move(over(), Cell::new(4, 3, level))])
            .unwrap()
    };
    // Under the original narrow admission limit, the lowered deck keeps its generated
    // side walls. Its west wall is what the walker meets first when entering from the west,
    // and its east wall from the east. The slab itself also leaves no room to stand under it.
    let parapet = |level, side| Obstruction::GeneratedWall(Cell::new(4, 3, level).edge(side));
    let slab = Obstruction::Surface(SurfaceRef::Floor(over()));
    // 250 mm steps and an 1800 mm walker: 1750 mm of headroom is too low, 2000 mm is enough.
    let (compiled, result) = step_under_compiled(low(7).compile_with_ordinary_step_mm(250));
    assert_eq!(result, Err(FollowError::Blocked(parapet(7, Side::West))));
    assert_eq!(compiled.obstructed_floors().get(&under()), Some(&slab));
    for (x, side) in [(3, Side::West), (5, Side::East)] {
        assert_eq!(
            compiled.traversal(LinkId::Neighbor(bridge::node(false, x, 3), under())),
            Some(&Traversal::Blocked(parapet(7, side)))
        );
    }
    let (compiled, result) = step_under(&low(8));
    assert_eq!(result, Ok(()));
    assert!(compiled.obstructed_floors().is_empty());

    // The demo deck sits exactly 3000 mm up. A walker that tall fits; one millimetre more doesn't.
    let tall = |body_height_mm| {
        bridge::map()
            .edited(&[Edit::SetDimensions(Dimensions {
                body_height_mm,
                ..Dimensions::default()
            })])
            .unwrap()
    };
    let (compiled, result) = step_under(&tall(3000));
    assert_eq!(result, Ok(()));
    assert!(compiled.obstructed_floors().is_empty());
    let (compiled, result) = step_under(&tall(3001));
    let level = bridge::DECK_LEVEL;
    assert_eq!(
        result,
        Err(FollowError::Blocked(parapet(level, Side::West)))
    );
    assert_eq!(compiled.obstructed_floors().get(&under()), Some(&slab));
}

#[test]
fn ordinary_admission_opens_eligible_deck_faces_but_does_not_clear_the_culvert() {
    let slab = Obstruction::Surface(SurfaceRef::Floor(over()));
    for level in [7, 8] {
        let deck = Cell::new(4, 3, level);
        let lowered = bridge::map().edited(&[Edit::Move(over(), deck)]).unwrap();
        let (compiled, result) = step_under(&lowered);
        let admitted = level == 7;
        assert_eq!(
            result,
            if admitted {
                Err(FollowError::Blocked(slab))
            } else {
                Ok(())
            }
        );
        assert_eq!(
            compiled.obstructed_floors().get(&under()),
            admitted.then_some(&slab)
        );
        for (x, side) in [(3, Side::West), (5, Side::East)] {
            let neighbor = bridge::node(false, x, 3);
            assert_eq!(
                compiled.generated_walls().contains_key(&deck.edge(side)),
                !admitted
            );
            for link in [
                LinkId::Neighbor(neighbor, over()),
                LinkId::Neighbor(over(), neighbor),
            ] {
                // Nominal deck links are not a claim of physical traversal.
                assert_eq!(compiled.links().contains_key(&link), admitted);
            }
            assert_eq!(
                compiled.traversal(LinkId::Neighbor(neighbor, under())),
                Some(&if admitted {
                    Traversal::Blocked(slab)
                } else {
                    Traversal::Walk
                })
            );
        }
    }
}

#[test]
fn without_side_walls_the_deck_slab_alone_blocks_a_walker_too_tall_for_it() {
    // With generated walls off, nothing but the slab is overhead, so the verdict names it.
    let open = |edit| {
        bridge::map()
            .edited(&[Edit::SetExteriorWalls(false), edit])
            .unwrap()
    };
    let lowered = |level| Edit::Move(over(), Cell::new(4, 3, level));
    let slab = Obstruction::Surface(SurfaceRef::Floor(over()));
    let (compiled, result) = step_under(&open(lowered(7)));
    assert_eq!(result, Err(FollowError::Blocked(slab)));
    assert_eq!(compiled.obstructed_floors().get(&under()), Some(&slab));
    let (compiled, result) = step_under(&open(lowered(8)));
    assert_eq!(result, Ok(()));
    assert!(compiled.obstructed_floors().is_empty());

    let tall = |body_height_mm| {
        Edit::SetDimensions(Dimensions {
            body_height_mm,
            ..Dimensions::default()
        })
    };
    let (compiled, result) = step_under(&open(tall(3000)));
    assert_eq!(result, Ok(()));
    assert!(compiled.obstructed_floors().is_empty());
    let (compiled, result) = step_under(&open(tall(3001)));
    assert_eq!(result, Err(FollowError::Blocked(slab)));
    assert_eq!(compiled.obstructed_floors().get(&under()), Some(&slab));
}
