// Seeded random deletion cases, shared by the kernel test and examples/bend_parity.rs.
use bdrpg::dungeon::{Dungeon, Edit, EditError, NodeId, Transition, TransitionId, TransitionKind};
use bdrpg::spatial::Cell;
use std::collections::BTreeSet;

pub const SEED: u64 = 26;

/// Node IDs and directed links `(src, dst)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Graph {
    pub nodes: Vec<u64>,
    pub links: Vec<(u64, u64)>,
}

#[derive(Clone, Debug)]
pub struct Case {
    pub graph: Graph,
    pub erase: u64,
}

/// SplitMix64, so the cases depend only on the seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn pick(&mut self, xs: &[u64]) -> u64 {
        xs[self.below(xs.len() as u64) as usize]
    }
}

/// Up to 6 distinct nodes with IDs below 4, 64 or 5000, and up to 8 links among
/// them, some of them self-links or repeats. Most cases erase a node of the
/// graph; the rest erase any ID in range, which may be absent.
pub fn cases(seed: u64, count: usize) -> Vec<Case> {
    let mut rng = Rng(seed);
    (0..count)
        .map(|_| {
            let span = [4, 64, 5000][rng.below(3) as usize];
            let mut nodes = Vec::new();
            for _ in 0..rng.below(7) {
                let id = rng.below(span);
                if !nodes.contains(&id) {
                    nodes.push(id);
                }
            }
            let mut links: Vec<(u64, u64)> = Vec::new();
            if !nodes.is_empty() {
                for _ in 0..rng.below(9) {
                    let link = match rng.below(6) {
                        0 => {
                            let n = rng.pick(&nodes);
                            (n, n)
                        }
                        1 if !links.is_empty() => links[rng.below(links.len() as u64) as usize],
                        _ => (rng.pick(&nodes), rng.pick(&nodes)),
                    };
                    links.push(link);
                }
            }
            let erase = if !nodes.is_empty() && rng.below(4) != 0 {
                rng.pick(&nodes)
            } else {
                rng.below(span)
            };
            Case {
                graph: Graph { nodes, links },
                erase,
            }
        })
        .collect()
}

/// How many cases erase an absent ID, hold a self-link, and repeat a link.
pub fn coverage(cases: &[Case]) -> [usize; 3] {
    let mut n = [0; 3];
    for c in cases {
        let distinct: BTreeSet<_> = c.graph.links.iter().collect();
        n[0] += usize::from(!c.graph.nodes.contains(&c.erase));
        n[1] += usize::from(c.graph.links.iter().any(|(s, d)| s == d));
        n[2] += usize::from(distinct.len() < c.graph.links.len());
    }
    n
}

impl Case {
    /// Builds the graph with real Paint and AddTransition commands and applies
    /// a real Erase. Floors sit apart, so transitions are the map's only links,
    /// before and after erasing, in both the authored map and its compiled revision.
    /// Erasing an absent node fails with MissingNode and leaves the map as it was.
    pub fn erase_in_kernel(&self) -> Result<Graph, String> {
        let paint = self
            .graph
            .nodes
            .iter()
            .zip(0..)
            .map(|(&n, i)| Edit::Paint(NodeId(n), Cell::new(3 * i, 0, 0)));
        let link = self.graph.links.iter().zip(1..).map(|(&(from, to), id)| {
            Edit::AddTransition(Transition {
                id: TransitionId(id),
                from: NodeId(from),
                to: NodeId(to),
                kind: TransitionKind::Portal,
            })
        });
        let edits: Vec<_> = paint.chain(link).collect();
        let map = Dungeon::default()
            .edited(&edits)
            .map_err(|e| format!("building {self:?}: {e:?}"))?;
        let built = graph_of(&map).map_err(|e| format!("{self:?} before erasing: {e}"))?;
        if built != self.graph.sorted() {
            return Err(format!("{self:?}: the built map holds {built:?}"));
        }
        let after = match map.edited(&[Edit::Erase(NodeId(self.erase))]) {
            Ok(after) => after,
            Err(EditError::MissingNode(NodeId(id)))
                if id == self.erase && !self.graph.nodes.contains(&id) =>
            {
                map
            }
            Err(e) => return Err(format!("erasing in {self:?}: {e:?}")),
        };
        graph_of(&after).map_err(|e| format!("{self:?} after erasing: {e}"))
    }
}

impl Graph {
    /// Nodes and links each sorted, so two graphs compare as multisets.
    pub fn sorted(&self) -> Graph {
        let mut g = self.clone();
        g.nodes.sort_unstable();
        g.links.sort_unstable();
        g
    }
}

/// The authored floors and transitions, after checking that every transition's
/// ends are floors and that the compiled revision holds the same floors and
/// exactly those links.
fn graph_of(map: &Dungeon) -> Result<Graph, String> {
    let authored = Graph {
        nodes: map.floors().keys().map(|n| n.0).collect(),
        links: map
            .transitions()
            .values()
            .map(|t| (t.from.0, t.to.0))
            .collect(),
    }
    .sorted();
    if let Some(t) = map
        .transitions()
        .values()
        .find(|t| !map.floors().contains_key(&t.from) || !map.floors().contains_key(&t.to))
    {
        return Err(format!("dangling transition {t:?}"));
    }
    let revision = map.compile();
    let compiled = Graph {
        nodes: revision.floors().keys().map(|n| n.0).collect(),
        links: revision
            .links()
            .values()
            .map(|l| (l.from.0, l.to.0))
            .collect(),
    }
    .sorted();
    if compiled == authored {
        Ok(authored)
    } else {
        Err(format!("authored {authored:?} but compiled {compiled:?}"))
    }
}
