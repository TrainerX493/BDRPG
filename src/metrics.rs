//! Authored structural and traversal dimensions in integer millimeters.
use crate::spatial::{Cell, Elevation};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(target_family = "wasm"),
    derive(serde::Serialize, serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Dimensions {
    pub cell_mm: u32,
    pub wall_height_mm: u32,
    pub wall_thickness_mm: u32,
    pub elevation_mm: u32,
    pub door_width_mm: u32,
    pub door_height_mm: u32,
    /// Physical profile-transfer and legacy flight riser allowance, in mm.
    pub step_mm: u32,
    pub eye_mm: u32,
    pub body_height_mm: u32,
    pub body_width_mm: u32,
    pub tread_min_mm: u32,
}

/// Upper bound for every authored length (100 m).
pub const MAX_DIMENSION_MM: u32 = 100_000;

impl Default for Dimensions {
    fn default() -> Self {
        Self {
            cell_mm: 2000,
            wall_height_mm: 3000,
            wall_thickness_mm: 200,
            elevation_mm: 250,
            door_width_mm: 1200,
            door_height_mm: 2200,
            step_mm: 250,
            eye_mm: 1650,
            body_height_mm: 1800,
            body_width_mm: 500,
            tread_min_mm: 150,
        }
    }
}

impl Dimensions {
    pub fn validate(self) -> Result<(), &'static str> {
        // Keeps half-millimeter offsets representable even at the extremes of the i32 grid.
        if !(1..=MAX_DIMENSION_MM).contains(&self.cell_mm) {
            return Err("cell width must be 1..=100000 mm");
        }
        // Bound every authored length so derived geometry stays finite and small.
        let lengths = [
            self.wall_height_mm,
            self.wall_thickness_mm,
            self.elevation_mm,
            self.door_width_mm,
            self.door_height_mm,
            self.step_mm,
            self.eye_mm,
            self.body_height_mm,
            self.body_width_mm,
            self.tread_min_mm,
        ];
        if lengths.iter().any(|&mm| mm > MAX_DIMENSION_MM) {
            return Err("every dimension must be at most 100000 mm");
        }
        if self.step_mm == 0 {
            return Err("step allowance must be positive");
        }
        if self.wall_height_mm == 0
            || self.wall_thickness_mm == 0
            || self.wall_thickness_mm > self.cell_mm
        {
            return Err(
                "wall height and thickness must be positive and thickness must fit the cell",
            );
        }
        if self.door_width_mm == 0
            || self.door_width_mm >= self.cell_mm
            || self.door_height_mm == 0
            || self.door_height_mm >= self.wall_height_mm
        {
            return Err("doorway must leave positive jambs and a lintel");
        }
        if self.elevation_mm == 0 || self.tread_min_mm == 0 {
            return Err("elevation increment and minimum tread depth must be positive");
        }
        if self.body_width_mm == 0
            || self.body_width_mm >= self.cell_mm
            || self.eye_mm == 0
            || self.eye_mm > self.body_height_mm
        {
            return Err("body must fit the cell and contain the eye");
        }
        Ok(())
    }

    pub fn cell_meters(self) -> f64 {
        f64::from(self.cell_mm) / 1000.0
    }

    /// Physical height in tenths of a millimeter. Combine offsets before dividing.
    pub(crate) fn height_mm10(self, level: Elevation) -> i64 {
        i64::from(level.tenths()) * i64::from(self.elevation_mm)
    }

    pub(crate) fn step_mm10(self) -> i64 {
        i64::from(self.step_mm) * 10
    }

    /// The physical step/riser allowance, not the ordinary neighbor graph limit.
    pub fn allows_step(self, a: Elevation, b: Elevation) -> bool {
        self.height_mm10(a).abs_diff(self.height_mm10(b)) <= self.step_mm10() as u64
    }

    pub fn height(self, level: Elevation) -> f64 {
        self.height_mm10(level) as f64 / 10_000.0
    }

    pub(crate) fn center_mm(self, cell: Cell) -> [f64; 3] {
        [
            (f64::from(cell.x) + 0.5) * f64::from(self.cell_mm),
            self.height_mm10(cell.level) as f64 / 10.0,
            (f64::from(cell.z) + 0.5) * f64::from(self.cell_mm),
        ]
    }

    pub fn center(self, cell: Cell) -> [f64; 3] {
        let [x, _, z] = self.center_mm(cell);
        [x / 1000.0, self.height(cell.level), z / 1000.0]
    }
}
