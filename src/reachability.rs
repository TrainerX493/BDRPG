//! Report which Tile Spaces can't be reached from Start, and which can be reached but have
//! no way back to Start, on a compiled snapshot.
//!
//! Every move is decided by `Preview::try_follow`, the rule `walk` uses, with runtime
//! permission granted: a link counts only if it starts where the player stands and its
//! traversal is not blocked. Links are directed, so a portal adds a way out without a way back.
//!
//! The search keys on the Tile Space alone. That is exact only while a move's verdict depends
//! on where the player stands and nothing else, as it does today. Once links depend on state
//! (keys, flags, facing), reachability needs explicit state assumptions
//! (docs/FORMAL-VERIFICATION.md) and this report no longer applies.
//!
//! Each candidate move replays a route from Start, so every verdict is the one a walk from
//! Start reaches. This chooses replay over starting a preview at each origin, which
//! `try_preview_at` (#89) allows but which is not shown to give the same verdicts. The search
//! keeps one link back per space and rebuilds a route only while its space is explored, so
//! its own storage is O(spaces + links). Time grows with links times route length: a filled
//! 128² map takes under a second, but a one-wide winding corridor with about as many spaces
//! takes about half a minute.

use crate::dungeon::NodeId;
use crate::navigation::{CompiledMap, FollowError, LinkId};
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Debug, Eq, PartialEq)]
pub struct Report {
    pub start: NodeId,
    /// Every Tile Space the player can reach from Start, including Start.
    pub reachable: BTreeSet<NodeId>,
    /// Tile Spaces the player can never reach from Start.
    pub unreachable: BTreeSet<NodeId>,
    /// Reachable Tile Spaces from which no route leads back to Start.
    pub no_way_back: BTreeSet<NodeId>,
}

/// Explore from Start. Each candidate move replays a route to its origin first, then asks
/// the preview whether the move succeeds.
pub fn analyze(map: &CompiledMap) -> Result<Report, FollowError> {
    analyze_cancellable(map, || false).map(|report| report.expect("analysis never cancelled"))
}

/// Analyze the same routes, stopping without returning a partial report if cancellation is
/// requested. The caller owns the cancellation state and must also discard an obsolete result
/// if its snapshot changes after the final check.
pub fn analyze_cancellable(
    map: &CompiledMap,
    mut cancelled: impl FnMut() -> bool,
) -> Result<Option<Report>, FollowError> {
    if cancelled() {
        return Ok(None);
    }
    let start = map.try_preview()?.current();
    let mut exits: BTreeMap<NodeId, Vec<LinkId>> = BTreeMap::new();
    for (&id, link) in map.links() {
        if cancelled() {
            return Ok(None);
        }
        exits.entry(link.from).or_default().push(id);
    }
    // The move that first reached each space, so a route to it can be rebuilt on demand.
    let mut parents: BTreeMap<NodeId, Option<(NodeId, LinkId)>> = BTreeMap::from([(start, None)]);
    let mut arrivals: BTreeMap<NodeId, BTreeSet<NodeId>> = BTreeMap::new();
    let mut queue = VecDeque::from([start]);
    while let Some(origin) = queue.pop_front() {
        if cancelled() {
            return Ok(None);
        }
        let Some(route) = route_to(&parents, origin, &mut cancelled) else {
            return Ok(None);
        };
        for &id in exits.get(&origin).into_iter().flatten() {
            if cancelled() {
                return Ok(None);
            }
            let mut player = map.try_preview()?;
            for &step in &route {
                if cancelled() {
                    return Ok(None);
                }
                assert!(player.follow(step), "a recorded route replays");
            }
            if player.try_follow(id, |_| true).is_err() {
                continue;
            }
            let to = player.current();
            arrivals.entry(to).or_default().insert(origin);
            if let Entry::Vacant(slot) = parents.entry(to) {
                slot.insert(Some((origin, id)));
                queue.push_back(to);
            }
        }
    }
    // Every move out of a reachable space was tried above, so walking those moves
    // backwards from Start finds exactly the reachable spaces with a route back.
    let mut returning = BTreeSet::from([start]);
    let mut queue = VecDeque::from([start]);
    while let Some(to) = queue.pop_front() {
        if cancelled() {
            return Ok(None);
        }
        for &from in arrivals.get(&to).into_iter().flatten() {
            if cancelled() {
                return Ok(None);
            }
            if returning.insert(from) {
                queue.push_back(from);
            }
        }
    }
    let reachable: BTreeSet<NodeId> = parents.into_keys().collect();
    let mut unreachable = BTreeSet::new();
    for &id in map.floors().keys() {
        if cancelled() {
            return Ok(None);
        }
        if !reachable.contains(&id) {
            unreachable.insert(id);
        }
    }
    let mut no_way_back = BTreeSet::new();
    for &id in reachable.difference(&returning) {
        if cancelled() {
            return Ok(None);
        }
        no_way_back.insert(id);
    }
    if cancelled() {
        return Ok(None);
    }
    Ok(Some(Report {
        start,
        unreachable,
        no_way_back,
        reachable,
    }))
}

/// The links from Start to `node`, following the move that first reached each space.
fn route_to(
    parents: &BTreeMap<NodeId, Option<(NodeId, LinkId)>>,
    mut node: NodeId,
    cancelled: &mut impl FnMut() -> bool,
) -> Option<Vec<LinkId>> {
    let mut route = Vec::new();
    while let Some((previous, link)) = parents[&node] {
        if cancelled() {
            return None;
        }
        route.push(link);
        node = previous;
    }
    route.reverse();
    Some(route)
}
