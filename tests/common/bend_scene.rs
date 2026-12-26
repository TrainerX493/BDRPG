//! Scenes for the signed First Contact model and its answers (#97), shared by
//! tests/bend_models.rs and the kernel's own test in src/navigation/collision/bend_model.rs.
//! The Bend program beside the answers explains the text: verification/production-97/contact.bend.

pub type Place = [i128; 3];

/// SplitMix64.
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    pub fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize]
    }
}

/// An unexpanded box and what it belongs to. Several boxes can share a tag.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub tag: usize,
    pub low: Place,
    pub high: Place,
}

/// A body, ordered solids and questions about them, in any whole units: one for
/// both horizontal axes and one for heights.
#[derive(Clone, Debug)]
pub struct Scene {
    pub half_width: i128,
    pub height: i128,
    pub solids: Vec<Solid>,
    pub queries: Vec<Query>,
}

/// Foot positions. Each leg of a route changes at most one coordinate.
#[derive(Clone, Debug)]
pub enum Query {
    Stand(Place),
    Route(Vec<Place>),
}

/// The model's four fields for the first contact.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Contact {
    pub leg: usize,
    pub distance: i128,
    pub rank: usize,
    pub tag: usize,
}

impl Query {
    fn places(&self) -> &[Place] {
        match self {
            Query::Stand(at) => std::slice::from_ref(at),
            Query::Route(route) => route,
        }
    }
}

impl Scene {
    /// The scene as Bend reads it. The model has no negative positions, so everything
    /// moves by the same amount. That moves no contact and no distance.
    pub fn text(&self) -> String {
        let places = || {
            let corners = self.solids.iter().map(|s| s.low);
            corners.chain(self.queries.iter().flat_map(|q| q.places()).copied())
        };
        let base: Place = std::array::from_fn(|i| places().map(|p| p[i]).min().unwrap_or(0));
        let at = |p: Place| {
            let [x, y, z]: Place = std::array::from_fn(|i| p[i] - base[i]);
            format!("{x}:{y}:{z}")
        };
        let solids = self.solids.iter().map(|s| {
            let [dx, dy, dz]: Place = std::array::from_fn(|i| s.high[i] - s.low[i]);
            assert!(dx > 0 && dy >= 0 && dz > 0, "{s:?}");
            format!("{}:{}:{dx}:{dy}:{dz}", s.tag, at(s.low))
        });
        let queries = self.queries.iter().map(|query| match query {
            Query::Stand(p) => format!("S:{}", at(*p)),
            Query::Route(route) if route.is_empty() => "E".into(),
            Query::Route(route) => {
                let legs = route.windows(2).map(|leg| {
                    let mut moved = (0..3).filter(|&i| leg[0][i] != leg[1][i]);
                    let axis = moved.next().unwrap_or(0);
                    assert_eq!(moved.next(), None, "diagonal {leg:?}");
                    format!(":{}{}", ["X", "Y", "Z"][axis], leg[1][axis] - base[axis])
                });
                format!("R:{}{}", at(route[0]), legs.collect::<String>())
            }
        });
        format!(
            "{} {} {} {}",
            self.half_width,
            self.height,
            list(solids),
            list(queries)
        )
    }
}

/// How the Bend programs write a list.
pub fn list(items: impl Iterator<Item = String>) -> String {
    let items: Vec<_> = items.collect();
    if items.is_empty() {
        "-".into()
    } else {
        items.join(",")
    }
}

/// 64-bit FNV-1a. A pinned answer names its question by this, so the questions
/// themselves needn't be kept: the tests make them again.
pub fn label(question: &str) -> String {
    let hash = question.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// The pinned answers to one scene's queries, None where nothing is in the way.
pub fn contacts(scene: &Scene, line: &str) -> Vec<Option<Contact>> {
    let (name, answers) = line.split_once(' ').unwrap();
    assert_eq!(name, label(&scene.text()), "the answers are out of date");
    let answers: Vec<_> = answers.split(',').map(contact).collect();
    assert_eq!(answers.len(), scene.queries.len());
    answers
}

fn contact(answer: &str) -> Option<Contact> {
    let fields = answer.split(':').collect::<Vec<_>>();
    match fields[..] {
        ["-"] => None,
        [leg, distance, rank, tag] => Some(Contact {
            leg: leg.parse().unwrap(),
            distance: distance.parse().unwrap(),
            rank: rank.parse().unwrap(),
            tag: tag.parse().unwrap(),
        }),
        _ => panic!("{answer}"),
    }
}
