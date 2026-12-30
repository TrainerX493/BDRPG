//! What the histories do: chance picks each step, mostly something that the open map can act on.
use super::*;

/// Where the floors of a new project are. From 0 up to the third is just near enough, and to the
/// fourth just too far. The last two can't be edited. They are so far off that no stroke is near
/// one: the model would move them, and [`a_floor_that_cant_be_edited_stays`] has that case.
pub fn levels() -> [i32; 6] {
    let (low, high) = ends();
    let beyond = reach() + 1;
    [0, 5, reach(), beyond, high + beyond, low - beyond]
}

/// Where the tools are used.
pub fn brushes() -> [i32; 12] {
    let [zero, some, near, far, above, _] = levels();
    let (low, high) = ends();
    [
        zero, zero, zero, some, some, near, near, far, far, high, low, above,
    ]
}

/// More on a map of a new project than the generator puts there: where the Start faces, sizes, and
/// anchors with other offsets.
pub fn furnish(project: &mut Project, id: MapId, random: &mut Random) {
    let map = project.maps()[&id].dungeon();
    let sizes = Dimensions {
        wall_height_mm: random.pick(&[2_500, 3_000, 3_500]),
        door_width_mm: random.pick(&[1_100, 1_200]),
        eye_mm: random.pick(&[1_600, 1_700]),
        ..map.dimensions()
    };
    let mut edits = vec![
        Edit::SetDimensions(sizes),
        Edit::SetExteriorWalls(random.one_in(2)),
        Edit::SetStartFacing(map.start().unwrap(), random.pick(&Side::ALL)),
    ];
    let next = map.layout().next_anchor_id().unwrap().0;
    let floors: Vec<_> = map.floors().keys().copied().collect();
    for n in 0..4 {
        let owner = SurfaceRef::Floor(random.pick(&floors));
        let offset = [random.below(4) as i64, random.below(4) as i64];
        let anchor = Anchor { owner, offset };
        edits.push(Edit::Layout(LayoutEdit::AddAnchor(
            AnchorId(next + n),
            anchor,
        )));
    }
    project.edit_map(id, &edits).unwrap();
}

impl Tie {
    /// A few steps after each other that chance alone would hardly bring up.
    pub fn scene(&self, random: &mut Random) -> Vec<Do> {
        let map = self.story().map();
        let finish = random.pick(&FINISHES);
        let draw = |tool, from, to| Do::Draw(Stroke::over(tool, from, to, finish));
        let whole = Picked {
            area: EVERYWHERE,
            levels: Some((0, ends().1)),
            floors: true,
            sides: true,
        };
        let beside = (SPAN * (1 + random.below(3) as i32), random.below(3) as i32);
        let copy = [
            Do::Copy(whole, 0),
            Do::Turn {
                mirror: random.one_in(2),
            },
            Do::Paste(beside, 0),
            Do::Undo,
            Do::Redo,
            Do::Paste(beside, 0),
        ];
        let sides = map.sides.iter().filter(|side| can_change(side.0.level));
        let sides: Vec<_> = sides.collect();
        match random.below(3) {
            0 => copy.into(),
            // A copy of sides back where they are: first the same ones, and then another sort there.
            1 if !sides.is_empty() => {
                let (line, (_, sort)) = random.pick(&sides);
                let [(x, z, level), _] = line.places();
                let picked = Picked {
                    area: Area {
                        min: (x, z),
                        max: (x, z),
                    },
                    levels: None,
                    floors: false,
                    sides: true,
                };
                let found = map.found(picked, level);
                let (clip, _) = copied(&map, &found).unwrap();
                let walls = *sort == Kind::Wall;
                let other = [Tool::Wall, Tool::Opening][usize::from(walls)];
                let paste = Do::Paste(clip.from, level);
                let around = Stroke {
                    shape: BrushShape::Rectangle,
                    ..Stroke::over(other, (x, z, level), (x, z), finish)
                };
                let clear = Stroke::over(Tool::Clear, (x, z, level), (x, z), finish);
                vec![
                    Do::Copy(picked, level),
                    paste.clone(),
                    Do::Draw(clear),
                    paste.clone(),
                    Do::Draw(around),
                    paste,
                ]
            }
            // A room with a hole, which a fill closes. All of it comes up with its sides, and goes.
            _ => {
                let (x, z) = (-8, random.below(4) as i32);
                let level = random.pick(&[0, 5]);
                let at = |dx, dz| (x + dx, z + dz, level);
                let far = (x + 2, z + 2);
                let hole = draw(Tool::Erase, at(1, 1), (x + 1, z + 1));
                let side = |tool, dx, dz| draw(tool, at(dx, dz), (x + dx, z + dz));
                vec![
                    draw(Tool::Floor, at(0, 0), far),
                    hole,
                    Do::Fill(at(1, 1), FillMode::Contiguous, random.pick(&FINISHES)),
                    Do::Undo,
                    Do::Redo,
                    side(Tool::Wall, 1, 0),
                    side(Tool::Door, 2, 1),
                    side(Tool::Opening, 1, 2),
                    Do::Draw(Stroke::over(
                        Tool::Floor,
                        (x, z, level + 5),
                        far,
                        random.pick(&FINISHES),
                    )),
                    Do::Undo,
                    Do::Redo,
                    Do::Fill((x, z, level + 5), FillMode::Contiguous, finish),
                ]
            }
        }
    }

    /// Mostly something that the open map can act on, sometimes something that the game has to refuse.
    pub fn next(&self, random: &mut Random) -> Vec<Do> {
        let story = self.story();
        let map = story.map();
        let maps: Vec<_> = self.maps.keys().copied().collect();
        let places: Vec<_> = map.floors.keys().copied().collect();
        let place = |random: &mut Random| {
            if places.is_empty() || random.one_in(4) {
                let (x, z) = random.cell();
                (x, z, random.pick(&brushes()))
            } else {
                random.pick(&places)
            }
        };
        let floor = |random: &mut Random| {
            let at = place(random);
            let there = map.floors.get(&at).filter(|_| !random.one_in(15));
            there.map_or(story.last('F') + 1, |floor| floor.0)
        };
        let picked = |random: &mut Random, (x, z, _): Place| {
            let what = random.below(6);
            let size = random.pick(&[1, 2, 2, 3]);
            let mut end = |from: i32| from + random.below(size) as i32;
            let (min, max) = ((x, z), (end(x), end(z)));
            Picked {
                area: if random.one_in(5) {
                    EVERYWHERE
                } else {
                    Area { min, max }
                },
                levels: match random.below(6) {
                    0..=3 => None,
                    4 => Some((ends().1, 0)),
                    _ => Some((random.pick(&levels()), random.pick(&levels()))),
                },
                floors: what != 0,
                sides: what != 1,
            }
        };
        let finish = random.pick(&FINISHES);
        let one = match random.below(100) {
            0..=37 => Do::Draw(Stroke::random(random, &places)),
            38..=39 => {
                let mut stroke = Stroke::random(random, &places);
                if !can_change(stroke.level) {
                    // No stroke begins there, so Undo would be an ordinary one.
                    stroke.level = 0;
                }
                Do::LetGo(stroke, random.pick(&['E', 'U', 'R']))
            }
            40..=44 => {
                let modes = [
                    FillMode::Contiguous,
                    FillMode::BoundaryAware,
                    FillMode::AllMatching,
                ];
                // Half of the time in a pocket, if a few tries find one.
                let mut tries = (0..if random.one_in(2) { 20 } else { 0 }).map(|_| {
                    let (x, z) = random.cell();
                    (x, z, random.pick(&levels()[..4]))
                });
                let pocket = tries.find(|&at| {
                    let mut filled = map.clone();
                    let some = filled.fill(at, modes[0], finish).is_some();
                    some && filled.floors.len() > map.floors.len()
                });
                let at = pocket.unwrap_or_else(|| place(random));
                Do::Fill(at, random.pick(&modes), finish)
            }
            45..=52 => {
                let at = place(random);
                Do::Delete {
                    picked: picked(random, at),
                    level: at.2,
                    cut: random.one_in(2),
                }
            }
            53..=56 => {
                let at = place(random);
                Do::Copy(picked(random, at), at.2)
            }
            57..=58 => Do::Turn {
                mirror: random.one_in(2),
            },
            59..=65 if self.clip.is_none() && !random.one_in(5) => {
                let at = place(random);
                Do::Copy(picked(random, at), at.2)
            }
            59..=65 => {
                let (x, z) = random.cell();
                // Mostly beside the rest, where there is room, and now and then where it was. Sides
                // alone fit there.
                let beside = SPAN * random.below(3) as i32;
                let back = self.clip.as_ref().filter(|(clip, _)| {
                    let sides = clip.floors.is_empty();
                    random.one_in(if sides { 2 } else { 5 })
                });
                match back {
                    Some((clip, level)) => Do::Paste(clip.from, *level),
                    None => Do::Paste((x + beside, z), random.pick(&brushes())),
                }
            }
            66..=68 => Do::Start(floor(random)),
            69..=70 => {
                let start = map.start.map(|start| start.0);
                let start = start.filter(|_| !random.one_in(5));
                let start = start.unwrap_or_else(|| floor(random));
                Do::Facing(start, random.pick(&Side::ALL))
            }
            71..=74 => {
                // Mostly a floor with a side that goes up.
                let up = places.iter().filter(|&&at| can_change(at.2));
                let up = up.filter(|&&at| map.neighbors(at).any(|to| to.2 > at.2));
                let up: Vec<_> = up.copied().collect();
                let any = up.is_empty() || random.one_in(4);
                let at = if any { place(random) } else { random.pick(&up) };
                let level = if random.one_in(8) { levels()[4] } else { 0 };
                let floor = map.floors.get(&at).map_or(story.last('F') + 1, |f| f.0);
                Do::Uphill(floor, level, finish)
            }
            75 => Do::WallHeight(random.pick(&[TOO_LOW, 2_500, 3_000, 3_500])),
            76 => Do::AutoWall(random.one_in(2)),
            77..=84 => Do::Undo,
            85..=90 => Do::Redo,
            91..=94 => Do::Open(random.pick(&maps)),
            95 if maps.len() < 5 => Do::AddMap,
            95 => Do::DeleteMap(random.pick(&maps)),
            96..=97 => Do::Save,
            _ => Do::Reopen {
                save: random.one_in(2),
            },
        };
        match one {
            // What a change took away or made comes back, and goes again.
            Do::Draw(_) | Do::Fill(..) | Do::Delete { .. } | Do::Paste(..) if random.one_in(6) => {
                vec![one, Do::Undo, Do::Redo]
            }
            one => vec![one],
        }
    }
}

/// Many small changes, and Undo until the editor has nothing left. Then one more, and a few Redos.
pub fn many_changes(tie: &mut Tie, model: Option<&BTreeMap<&str, Said>>) {
    for n in 0..UNDO_LIMIT + 10 {
        let mm = [2_500, 3_000, 3_500][n % 3];
        tie.act(&Do::WallHeight(mm), model);
    }
    while tie.session.can_undo() {
        tie.act(&Do::Undo, model);
    }
    tie.act(&Do::Undo, model);
    for _ in 0..5 {
        tie.act(&Do::Redo, model);
    }
}
