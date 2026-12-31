//! Which cells and sides a stroke covers, from where the pointer went, the brush and Ctrl. It restates
//! docs/UI.md, and asks neither the map nor the editor.
use super::steps::brushes;
use super::*;
use editor_model::BrushSize;

/// Where the pointer went with the button down, in cells, and with which brush.
#[derive(Clone, Debug)]
pub struct Stroke {
    pub tool: Tool,
    pub finish_only: bool,
    pub shape: BrushShape,
    pub size: BrushSize,
    pub level: i32,
    pub finish: Finish,
    /// Ctrl was down at the press.
    pub ctrl: bool,
    pub points: Vec<(f32, f32)>,
}

type Corner = (i32, i32);

/// From one cell or corner to another, one step after the other: each step where the straight way
/// between them crosses the next line of the grid. When it crosses two at once, first the one from
/// north to south, but a Line that goes west takes it the other way round, so that it's the same from
/// both ends.
fn way(from: Corner, to: Corner, shape: BrushShape) -> Vec<Corner> {
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let (nx, nz) = (dx.abs(), dz.abs());
    let x_first = shape == BrushShape::Line && dx < 0;
    let along_x = (0..nx).map(|i| ((2 * i + 1) * nz, !x_first, (dx.signum(), 0)));
    let along_z = (0..nz).map(|i| ((2 * i + 1) * nx, x_first, (0, dz.signum())));
    let mut steps: Vec<_> = along_x.chain(along_z).collect();
    steps.sort_by_key(|&(when, second, _)| (when, second));
    let mut at = from;
    let mut all = vec![at];
    for (_, _, (x, z)) in steps {
        at = (at.0 + x, at.1 + z);
        all.push(at);
    }
    all
}

impl Stroke {
    fn paints_sides(&self) -> bool {
        self.finish_only || self.tool.paints_boundaries()
    }

    fn cell((x, z): (f32, f32)) -> Corner {
        (x.floor() as i32, z.floor() as i32)
    }

    fn corner((x, z): (f32, f32)) -> Corner {
        (x.round() as i32, z.round() as i32)
    }

    /// Ctrl keeps a drag on the axis on which it went farther, from a quarter of a cell away on: the
    /// first point that counts, and whether it's the axis from west to east.
    fn axis(&self) -> Option<(usize, bool)> {
        let from = self.points[0];
        let away = |p: &(f32, f32)| ((p.0 - from.0).abs(), (p.1 - from.1).abs());
        let mut away = self.points.iter().map(away);
        let first = away.position(|(x, z)| self.ctrl && x.max(z) >= 0.25)?;
        let (x, z) = self.points[first];
        Some((first, (x - from.0).abs() >= (z - from.1).abs()))
    }

    /// Where it was pressed, and the points that count after that.
    fn counted(&self) -> Vec<(f32, f32)> {
        let from = self.points[0];
        if !self.ctrl {
            return self.points.clone();
        }
        let Some((first, along_x)) = self.axis() else {
            return vec![from];
        };
        let on_axis = |p: &(f32, f32)| {
            if along_x {
                (p.0, from.1)
            } else {
                (from.0, p.1)
            }
        };
        let after = self.points[first..].iter().map(on_axis);
        [from].into_iter().chain(after).collect()
    }

    /// The brush goes one to the west and north when it's three wide, and to the east and south.
    fn wide(&self) -> impl Iterator<Item = Corner> {
        let to = match self.size {
            BrushSize::One => 0..=0,
            BrushSize::Two => 0..=1,
            BrushSize::Three => -1..=1,
        };
        to.clone()
            .flat_map(move |z| to.clone().map(move |x| (x, z)))
    }

    pub fn cells(&self) -> BTreeSet<Corner> {
        let counted: Vec<_> = self.counted().into_iter().map(Self::cell).collect();
        let (from, to) = (counted[0], counted[counted.len() - 1]);
        let middle = match self.shape {
            BrushShape::Rectangle => return rectangle(from, to).collect(),
            BrushShape::Line => way(from, to, self.shape),
            BrushShape::Freehand => {
                let ways = counted.windows(2);
                let ways = ways.flat_map(|part| way(part[0], part[1], self.shape));
                [from].into_iter().chain(ways).collect()
            }
        };
        let wide = |(x, z): Corner| self.wide().map(move |(dx, dz)| (x + dx, z + dz));
        middle.into_iter().flat_map(wide).collect()
    }

    /// The side of its cell that a point is nearest to.
    fn nearest(&self) -> Line {
        let (x, z) = self.points[0];
        let (west, north) = (x - x.floor(), z - z.floor());
        let sides = [
            (north, Side::North),
            (1.0 - west, Side::East),
            (1.0 - north, Side::South),
            (west, Side::West),
        ];
        let (cx, cz) = Self::cell((x, z));
        let nearest = sides.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        Line::beside((cx, cz, self.level), nearest.1)
    }

    /// Freehand goes from corner to corner, along the axis on which the pointer is farther away, as
    /// long as that brings it a quarter of a cell nearer.
    fn corners(&self) -> Vec<Corner> {
        let counted = self.counted();
        let mut at = Self::corner(counted[0]);
        let mut all = vec![at];
        for &(x, z) in &counted[1..] {
            let (mut x, mut z) = (f64::from(x), f64::from(z));
            // On the grid line of the corner that it began at.
            match self.axis() {
                Some((_, true)) => z = f64::from(all[0].1),
                Some((_, false)) => x = f64::from(all[0].0),
                None => {}
            }
            let far = |at: Corner| (x - f64::from(at.0)).hypot(z - f64::from(at.1));
            loop {
                let (dx, dz) = (x - f64::from(at.0), z - f64::from(at.1));
                let next = if dx.abs() >= dz.abs() {
                    (at.0 + dx.signum() as i32, at.1)
                } else {
                    (at.0, at.1 + dz.signum() as i32)
                };
                if far(at) - far(next) < 0.25 {
                    break;
                }
                at = next;
                all.push(at);
            }
        }
        all
    }

    pub fn lines(&self) -> BTreeSet<Line> {
        let level = self.level;
        if self.tool == Tool::Door {
            // One side, whatever the brush, and dragging changes nothing.
            return [self.nearest()].into();
        }
        let counted = self.counted();
        let (from, to) = (counted[0], counted[counted.len() - 1]);
        let corners = match self.shape {
            BrushShape::Rectangle => {
                let inside: BTreeSet<_> = rectangle(Self::cell(from), Self::cell(to)).collect();
                let around = inside.iter().flat_map(|&(x, z)| {
                    let inside = &inside;
                    let out = move |side: &Side| {
                        let (x, z, _) = step((x, z, level), *side);
                        !inside.contains(&(x, z))
                    };
                    let sides = Side::ALL.into_iter().filter(out);
                    sides.map(move |side| Line::beside((x, z, level), side))
                });
                return around.collect();
            }
            BrushShape::Line => way(Self::corner(from), Self::corner(to), self.shape),
            BrushShape::Freehand => self.corners(),
        };
        let mut lines: Vec<_> = corners
            .windows(2)
            .map(|ends| Line::between([ends[0], ends[1]], level))
            .collect();
        if lines.is_empty() {
            lines.push(self.nearest());
        }
        let wide = |line: Line| {
            self.wide().map(move |(x, z)| Line {
                x: line.x + x,
                z: line.z + z,
                ..line
            })
        };
        lines.into_iter().flat_map(wide).collect()
    }

    /// For the list of what has to come up.
    pub fn brush(&self) -> String {
        if self.tool == Tool::Door {
            return "one side".into();
        }
        let ctrl = if self.ctrl { ", Ctrl" } else { "" };
        match self.shape {
            BrushShape::Rectangle => format!("rectangle{ctrl}"),
            BrushShape::Line => format!("line {}{ctrl}", self.size.width()),
            BrushShape::Freehand => format!("freehand {}{ctrl}", self.size.width()),
        }
    }

    pub fn name(&self) -> String {
        if self.finish_only {
            "Finish only".into()
        } else {
            format!("{:?}", self.tool)
        }
    }

    /// A rectangle from one cell to another. For a side, the west one of a single cell.
    pub fn over(tool: Tool, from: Place, to: Corner, finish: Finish) -> Self {
        let point = |(x, z): Corner| (x as f32 + 0.1, z as f32 + 0.45);
        let one = tool.paints_boundaries() && (from.0, from.1) == to;
        Self {
            tool,
            finish_only: false,
            shape: [BrushShape::Rectangle, BrushShape::Freehand][usize::from(one)],
            size: BrushSize::One,
            level: from.2,
            finish,
            ctrl: false,
            points: vec![point((from.0, from.1)), point(to)],
        }
    }

    /// Somewhere on a map with floors at these places, and not always where one is.
    pub fn random(random: &mut Random, floors: &[Place]) -> Self {
        let tool = random.pick(&[
            Tool::Floor,
            Tool::Floor,
            Tool::Floor,
            Tool::Floor,
            Tool::Erase,
            Tool::Wall,
            Tool::Wall,
            Tool::Door,
            Tool::Opening,
            Tool::Clear,
        ]);
        let shapes = [
            BrushShape::Freehand,
            BrushShape::Line,
            BrushShape::Rectangle,
        ];
        let sizes = [
            BrushSize::One,
            BrushSize::One,
            BrushSize::Two,
            BrushSize::Three,
        ];
        let mut stroke = Self {
            tool,
            finish_only: tool == Tool::Floor && random.one_in(3),
            shape: random.pick(&shapes),
            size: random.pick(&sizes),
            level: random.pick(&brushes()),
            finish: random.pick(&FINISHES),
            ctrl: random.one_in(5),
            points: Vec::new(),
        };
        let mut at = random.cell();
        if !floors.is_empty() && random.below(3) != 0 {
            let place = random.pick(floors);
            at = (place.0, place.1);
            // What isn't Floor hardly does anything at another height than the floor's.
            if tool != Tool::Floor || stroke.finish_only || random.one_in(4) {
                stroke.level = place.2;
            }
        }
        // Near a corner for sides, and near a side otherwise. Never so that it's a close call.
        let corners = stroke.paints_sides() && stroke.shape != BrushShape::Rectangle;
        let inside = if corners && random.below(4) != 0 {
            random.pick(&[(0.02, 0.05), (0.05, 0.02), (0.1, 0.2)])
        } else {
            random.pick(&[(0.1, 0.45), (0.9, 0.45), (0.45, 0.1), (0.45, 0.9)])
        };
        let point = |at: Corner| (at.0 as f32 + inside.0, at.1 as f32 + inside.1);
        stroke.points.push(point(at));
        for _ in 0..random.below(4) {
            let mut far = || random.below(6) as i32 - 3;
            at = match far().rem_euclid(3) {
                0 => (at.0 + far(), at.1),
                1 => (at.0, at.1 + far()),
                _ => (at.0 + far(), at.1 + far()),
            };
            stroke.points.push(point(at));
        }
        stroke
    }
}

pub fn rectangle(a: Corner, b: Corner) -> impl Iterator<Item = Corner> {
    let (xs, zs) = (a.0.min(b.0)..=a.0.max(b.0), a.1.min(b.1)..=a.1.max(b.1));
    zs.flat_map(move |z| xs.clone().map(move |x| (x, z)))
}
