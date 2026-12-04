//! Derived structures for one revision. Preview movement consumes an immutable compiled map.
use crate::dungeon::{
    Boundary, BoundaryId, BoundaryKind, Dungeon, NodeId, TransitionId, TransitionKind,
};
use crate::spatial::{Cell, Edge, Side};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum LinkId {
    Neighbor(NodeId, NodeId),
    Transition(TransitionId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Travel {
    Walk,
    Door(BoundaryId),
    Transition(TransitionKind),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Link {
    pub from: NodeId,
    pub to: NodeId,
    pub travel: Travel,
}

/// Axis-aligned metric geometry suitable for instancing in the native viewport.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlanBoundary {
    pub edge: Edge,
    pub boundary: Boundary,
    pub blocks: Vec<Block>,
}

impl PlanBoundary {
    fn build(edge: Edge, boundary: Boundary) -> Self {
        let [[x, z], [end_x, _]] = edge.endpoints();
        let along_x = x != end_x;
        let (x, y, z) = (2.0 * x as f64, edge.level().meters(), 2.0 * z as f64);
        let section = |from: f64, to: f64, low: f64, high: f64| {
            if along_x {
                Block {
                    min: [x + from, y + low, z - 0.06],
                    max: [x + to, y + high, z + 0.06],
                }
            } else {
                Block {
                    min: [x - 0.06, y + low, z + from],
                    max: [x + 0.06, y + high, z + to],
                }
            }
        };
        let blocks = match boundary.kind {
            BoundaryKind::Wall => vec![section(0.0, 2.0, 0.0, 3.0)],
            BoundaryKind::Door => vec![
                section(0.0, 0.4, 0.0, 3.0),
                section(1.6, 2.0, 0.0, 3.0),
                section(0.4, 1.6, 2.2, 3.0),
            ],
        };
        Self {
            edge,
            boundary,
            blocks,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CompiledMap {
    floors: BTreeMap<NodeId, Cell>,
    boundaries: Vec<PlanBoundary>,
    links: BTreeMap<LinkId, Link>,
    start: Option<NodeId>,
}

impl Dungeon {
    pub fn compile(&self) -> CompiledMap {
        let mut links = BTreeMap::new();
        for (&from, &cell) in self.floors() {
            for side in Side::ALL {
                let Some(to) = cell.neighbor(side).and_then(|n| self.at(n)) else {
                    continue;
                };
                let travel = match self.boundaries().get(&cell.edge(side)) {
                    None => Travel::Walk,
                    Some(b) if b.kind == BoundaryKind::Door => Travel::Door(b.id),
                    Some(_) => continue,
                };
                links.insert(LinkId::Neighbor(from, to), Link { from, to, travel });
            }
        }
        for t in self.transitions().values() {
            links.insert(
                LinkId::Transition(t.id),
                Link {
                    from: t.from,
                    to: t.to,
                    travel: Travel::Transition(t.kind),
                },
            );
        }
        CompiledMap {
            floors: self.floors().clone(),
            boundaries: self
                .boundaries()
                .iter()
                .map(|(&e, &b)| PlanBoundary::build(e, b))
                .collect(),
            links,
            start: self.start(),
        }
    }
}

impl CompiledMap {
    pub fn floors(&self) -> &BTreeMap<NodeId, Cell> {
        &self.floors
    }

    pub fn boundaries(&self) -> &[PlanBoundary] {
        &self.boundaries
    }

    pub fn links(&self) -> &BTreeMap<LinkId, Link> {
        &self.links
    }

    pub fn preview(&self) -> Option<Preview<'_>> {
        Some(Preview {
            revision: self,
            current: self.start?,
        })
    }
}

pub struct Preview<'a> {
    revision: &'a CompiledMap,
    current: NodeId,
}

impl Preview<'_> {
    pub fn current(&self) -> NodeId {
        self.current
    }

    pub fn follow(&mut self, id: LinkId) -> bool {
        if let Some(link) = self.revision.links.get(&id) {
            if link.from == self.current {
                self.current = link.to;
                return true;
            }
        }
        false
    }
}
