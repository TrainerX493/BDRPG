//! Logical coordinates for new maps. The workshop uses a separate vector ABI.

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
    derive(serde::Serialize, serde::Deserialize),
    serde(try_from = "i32", into = "i32")
)]
pub struct Elevation(i32);

impl Elevation {
    pub const MIN_TENTHS: i32 = i16::MIN as i32 * 10;
    pub const MAX_TENTHS: i32 = i16::MAX as i32 * 10;

    pub const fn from_level(level: i16) -> Self {
        Self(level as i32 * 10)
    }

    pub const fn from_tenths(tenths: i32) -> Option<Self> {
        if tenths < Self::MIN_TENTHS || tenths > Self::MAX_TENTHS {
            None
        } else {
            Some(Self(tenths))
        }
    }

    pub const fn tenths(self) -> i32 {
        self.0
    }

    pub const fn whole_level(self) -> Option<i16> {
        if self.0 % 10 == 0 {
            Some((self.0 / 10) as i16)
        } else {
            None
        }
    }

    /// View and color bands only. Halfway between levels, round away from zero.
    pub const fn rounded_level(self) -> i16 {
        (self.0.signum() * ((self.0.abs() + 5) / 10)) as i16
    }

    pub fn meters(self) -> f64 {
        crate::metrics::Dimensions::default().height(self)
    }
}

impl From<i16> for Elevation {
    fn from(level: i16) -> Self {
        Self::from_level(level)
    }
}

impl TryFrom<i32> for Elevation {
    type Error = &'static str;

    fn try_from(tenths: i32) -> Result<Self, Self::Error> {
        Self::from_tenths(tenths).ok_or("tenths outside the elevation range")
    }
}

impl From<Elevation> for i32 {
    fn from(elevation: Elevation) -> Self {
        elevation.tenths()
    }
}

impl std::fmt::Display for Elevation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(level) = self.whole_level() {
            return write!(f, "{level}");
        }
        let magnitude = self.0.abs();
        let sign = if self.0 < 0 { "-" } else { "" };
        write!(f, "{sign}{}.{}", magnitude / 10, magnitude % 10)
    }
}

impl std::str::FromStr for Elevation {
    type Err = &'static str;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        const INVALID: &str = "expected an elevation with at most one decimal place";
        let (sign, digits) = if let Some(rest) = input.strip_prefix('-') {
            (-1, rest)
        } else {
            (1, input.strip_prefix('+').unwrap_or(input))
        };
        let (whole, tenth) = match digits.split_once('.') {
            None => (digits, 0),
            Some((whole, tenth)) => match tenth.as_bytes() {
                [digit @ b'0'..=b'9'] => (whole, i32::from(*digit - b'0')),
                _ => return Err(INVALID),
            },
        };
        if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) {
            return Err(INVALID);
        }
        let whole = whole.parse::<i32>().map_err(|_| INVALID)?;
        let magnitude = whole
            .checked_mul(10)
            .and_then(|n| n.checked_add(tenth))
            .ok_or(INVALID)?;
        Self::from_tenths(sign * magnitude).ok_or(INVALID)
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
    #[cfg_attr(not(target_family = "wasm"), serde(rename = "level_tenths"))]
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
            level: Elevation::from_level(level),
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
        crate::metrics::Dimensions::default().center(self)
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
