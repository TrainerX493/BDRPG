//! Unify ordinary clearance where an exact walk reaches the legacy solver.
use super::{exact, grade, profile, Link, LinkId, Obstruction};
use crate::dungeon::{Dungeon, NodeId, TransitionId};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Seam {
    walks: BTreeSet<LinkId>,
    blocked_landings: BTreeMap<NodeId, Obstruction>,
}

fn pair(a: NodeId, b: NodeId) -> LinkId {
    LinkId::Neighbor(a.min(b), a.max(b))
}

impl Seam {
    pub(super) fn close(
        dungeon: &Dungeon,
        links: &BTreeMap<LinkId, Link>,
        profiles: &profile::Profiles,
        (grid, scene, changes): &(exact::Grid, exact::Scene, exact::Scene),
        occupancy: &mut BTreeMap<NodeId, Obstruction>,
    ) -> Self {
        let mut seam = Self::default();
        let profiled = |id| profiles.flats(id).is_some();
        let mut seen = BTreeSet::new();
        let mut pending = Vec::new();
        let mut queue = |id, pending: &mut Vec<_>| {
            if !profiled(id) && seen.insert(id) {
                pending.push(id);
            }
        };
        for (&id, &Link { from, to, .. }) in links.range(..LinkId::Transition(TransitionId(0))) {
            if from >= to {
                continue;
            }
            if profiled(from) || profiled(to) {
                queue(from, &mut pending);
                queue(to, &mut pending);
                continue;
            }
            let path = grid.walk(dungeon.floors()[&from], dungeon.floors()[&to]);
            if changes.sweep(path.points(), 1).is_none() {
                continue;
            }
            seam.walks.insert(id);
            queue(from, &mut pending);
            queue(to, &mut pending);
        }

        // At an agreeing standing point either solver can hand off safely.
        while let Some(at) = pending.pop() {
            let point = grid.center(dungeon.floors()[&at]);
            let old = occupancy.get(&at).copied();
            let exact = scene.segment(point, point, 1);
            if old == exact {
                continue;
            }
            if let Some(cause) = exact {
                occupancy.insert(at, cause);
                if old.is_none() {
                    seam.blocked_landings.insert(at, cause);
                }
            } else {
                occupancy.remove(&at);
            }
            for to in grade::outgoing(links, at) {
                if seam.walks.insert(pair(at, to)) {
                    queue(to, &mut pending);
                }
            }
        }
        seam
    }

    pub(super) fn walk(&self, from: NodeId, to: NodeId) -> bool {
        self.walks.contains(&pair(from, to))
    }

    pub(super) fn blocked_landing(&self, id: NodeId) -> Option<Obstruction> {
        self.blocked_landings.get(&id).copied()
    }
}
