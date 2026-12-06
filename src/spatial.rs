//! Logical coordinates for new maps. The workshop's legacy vector ABI stays in lib.rs.

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Heading(u8);

impl Heading {
    /// Clockwise from north in 1/32 turns. Accept signed rotations at the tool boundary.
    pub fn normalized(ticks: i32) -> Self {
        Self(ticks.rem_euclid(32) as u8)
    }

    /// The workshop indexes 16 directions counterclockwise from east.
    pub fn from_workshop(index: u8) -> Option<Self> {
        (index < 16).then(|| Self::normalized(8 - 2 * i32::from(index)))
    }

    pub fn from_index(index: u8) -> Option<Self> {
        (index < 32).then_some(Self(index))
    }

    pub fn index(self) -> u8 {
        self.0
    }

    pub fn opposite(self) -> Self {
        Self((self.0 + 16) % 32)
    }

    pub fn on_brush(self, diagonal: bool) -> bool {
        self.0 % 8 == if diagonal { 4 } else { 0 }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize)
)]
pub struct Elevation(pub i16);

impl Elevation {
    pub fn meters(self) -> f64 {
        f64::from(self.0) * 0.25
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Cell {
    pub x: i32,
    pub z: i32,
    pub level: Elevation,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "snake_case")
)]
pub enum Side {
    North,
    East,
    South,
    West,
}

impl Side {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub fn heading(self) -> Heading {
        Heading(match self {
            Self::North => 0,
            Self::East => 8,
            Self::South => 16,
            Self::West => 24,
        })
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
        }
    }
}

impl Cell {
    pub fn new(x: i32, z: i32, level: i16) -> Self {
        Self {
            x,
            z,
            level: Elevation(level),
        }
    }

    pub fn neighbor(self, side: Side) -> Option<Self> {
        let (dx, dz) = match side {
            Side::North => (0, -1),
            Side::East => (1, 0),
            Side::South => (0, 1),
            Side::West => (-1, 0),
        };
        Some(Self {
            x: self.x.checked_add(dx)?,
            z: self.z.checked_add(dz)?,
            ..self
        })
    }

    pub fn center_meters(self) -> [f64; 3] {
        [
            2.0 * f64::from(self.x) + 1.0,
            self.level.meters(),
            2.0 * f64::from(self.z) + 1.0,
        ]
    }

    /// Endpoints ordered west-to-east or north-to-south, even at i32::MAX.
    pub fn edge(self, side: Side) -> Edge {
        let x = i64::from(self.x);
        let z = i64::from(self.z);
        let (start, end) = match side {
            Side::North => ([x, z], [x + 1, z]),
            Side::East => ([x + 1, z], [x + 1, z + 1]),
            Side::South => ([x, z + 1], [x + 1, z + 1]),
            Side::West => ([x, z], [x, z + 1]),
        };
        Edge {
            start,
            end,
            level: self.level,
        }
    }
}

/// A structural location. The boundary object at this location has its own persistent ID.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Edge {
    start: [i64; 2],
    end: [i64; 2],
    level: Elevation,
}

impl Edge {
    pub fn endpoints(self) -> [[i64; 2]; 2] {
        [self.start, self.end]
    }

    pub fn level(self) -> Elevation {
        self.level
    }
}
