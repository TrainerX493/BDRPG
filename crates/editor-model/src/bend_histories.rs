//! The editor's histories against the owner-signed Bend models (#161).
//!
//! Each history is made here, within the rules of its law, and the signed models have already
//! said what happens in it. How to make the answers again: verification/production-161/README.md.
//! Agreement on these histories, not a proof.
use super::{Revisions, Session};
use bdrpg::dungeon::{Boundary, BoundaryId, BoundaryKind, Dungeon, Edit, EditError, NodeId};
use bdrpg::metrics::{Dimensions, MAX_DIMENSION_MM};
use bdrpg::project::{Binding, MapEditError, MapId, Project};
use bdrpg::records::{MapRecords, StartRecord};
use bdrpg::spatial::{Cell, Side};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What the models of #183, R2 and #196 answered to [`histories`].
const ANSWERS: [(Law, &str); 3] = [
    (
        Law::Heights,
        include_str!("../../../verification/production-161/heights.txt"),
    ),
    (
        Law::Sets,
        include_str!("../../../verification/production-161/sets.txt"),
    ),
    (
        Law::Starts,
        include_str!("../../../verification/production-161/starts.txt"),
    ),
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Law {
    /// #183: any maps and heights.
    Heights,
    /// R2: any maps, each with a fixed list of heights.
    Sets,
    /// #196: Start and its facing too, on two fixed projects.
    Starts,
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len())]
    }
}

/// Everything but the first acts on the open map.
#[derive(Clone, Copy, Debug)]
enum Input {
    Open(usize),
    Height(u32),
    Start(u64),
    Facing(u64, Side),
    Undo,
    Redo,
}

/// Steps in a long history. The first [`FILLING`] get one map past the 50 that Undo keeps.
const LONG: usize = 200;
const FILLING: usize = 120;

struct Map {
    id: MapId,
    /// The model's name for it.
    name: String,
    seed: Dungeon,
}

struct History {
    law: Law,
    maps: Vec<Map>,
    open: usize,
    inputs: Vec<Input>,
    /// As verification/production-161/histories.bend reads it, without the label.
    question: String,
}

const FACINGS: [(Side, &str); 4] = [
    (Side::North, "N"),
    (Side::East, "E"),
    (Side::South, "S"),
    (Side::West, "W"),
];

fn list(items: impl Iterator<Item = String>) -> String {
    let items: Vec<_> = items.collect();
    if items.is_empty() {
        "-".into()
    } else {
        items.join(",")
    }
}

/// 64-bit FNV-1a, as in tests/common/bend_scene.rs. An answer names its question by this.
fn label(question: &str) -> String {
    let hash = question.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{hash:016x}")
}

impl History {
    /// `head` is what the question says before the inputs.
    fn new(law: Law, maps: Vec<Map>, open: usize, inputs: Vec<Input>, head: &str) -> Self {
        let mut on = open;
        let written = list(inputs.iter().map(|&input| {
            if let Input::Open(map) = input {
                on = map;
            }
            let map = &maps[on].name;
            match input {
                Input::Open(_) => format!("O:{map}"),
                Input::Height(mm) => format!("H:{map}:{mm}"),
                Input::Start(tile) => format!("S:{map}:{tile}"),
                Input::Facing(tile, side) => {
                    let (_, side) = FACINGS.into_iter().find(|&(s, _)| s == side).unwrap();
                    format!("F:{map}:{tile}:{side}")
                }
                Input::Undo => format!("U:{map}"),
                Input::Redo => format!("Z:{map}"),
            }
        }));
        Self {
            question: format!("{head} {written}"),
            law,
            maps,
            open,
            inputs,
        }
    }
}

/// Up to three floors with walls, a door and a Start, so that a change to anything but the
/// height would show.
fn any_map(r: &mut Random, door_height_mm: u32, wall_height_mm: u32) -> Dungeon {
    let mut edits = vec![
        Edit::SetDimensions(Dimensions {
            door_height_mm,
            wall_height_mm,
            ..Dimensions::default()
        }),
        Edit::SetExteriorWalls(r.below(2) == 0),
    ];
    for floor in 0..r.below(4) {
        let id = NodeId(18 - floor as u64);
        edits.push(Edit::Paint(id, Cell::new(floor as i32, 0, 0)));
        let kind = r.pick(&[BoundaryKind::Wall, BoundaryKind::Door]);
        let id_of_wall = BoundaryId(5 + floor as u64);
        let wall = Boundary {
            id: id_of_wall,
            kind,
        };
        edits.push(Edit::SetBoundary(id, Side::North, wall));
        if r.below(3) == 0 {
            edits.push(Edit::SetStart(Some(id)));
        }
    }
    Dungeon::default().edited(&edits).unwrap()
}

fn wall_heights(r: &mut Random, law: Law, length: usize) -> History {
    let mut ids = 0..;
    let count = 1 + r.below(4);
    let (mut maps, mut heights) = (Vec::new(), Vec::new());
    for _ in 0..count {
        // Skip some, as maps that were deleted leave gaps.
        let id = ids.nth(1 + r.below(3)).unwrap();
        let doors = [1, 2_200, 2_200, 2_999, MAX_DIMENSION_MM - 3];
        // Not the last two in a long history: they can leave a map with one height.
        let door = r.pick(&doors[..if length == LONG { 3 } else { 5 }]);
        let near = [door + 1, door + 2, MAX_DIMENSION_MM];
        let usual = [3_000, 3_375, 3_550, 3_860].map(|mm| mm.max(door + 1));
        let mut own: Vec<_> = near.into_iter().chain(usual).collect();
        for i in (1..own.len()).rev() {
            own.swap(i, r.below(i + 1));
        }
        own.truncate(2 + r.below(4));
        maps.push(Map {
            id: MapId(id),
            name: id.to_string(),
            seed: any_map(r, door, own[0]),
        });
        heights.push(own);
    }
    let open = r.below(count);
    let seeds = list(maps.iter().map(|map| {
        let dims = map.seed.dimensions();
        format!(
            "{}:{}:{}",
            map.id.0, dims.door_height_mm, dims.wall_height_mm
        )
    }));
    let sets = list(maps.iter().zip(&heights).map(|(map, own)| {
        let own: Vec<_> = own.iter().map(u32::to_string).collect();
        format!("{}:{}", map.id.0, own.join(":"))
    }));
    let head = match law {
        Law::Heights => format!("H {} {seeds}", maps[open].id.0),
        Law::Sets => format!("R {} {seeds} {sets}", maps[open].id.0),
        Law::Starts => unreachable!(),
    };

    // Runs of mostly heights, of Undo and of Redo take turns with a mix of everything.
    let (mut on, mut run, mut last, mut inputs) = (open, 0, 0, Vec::new());
    for step in 0..length {
        let filling = length == LONG && step < FILLING;
        let lasts = if length == LONG {
            [72, 96, 24, 60][run]
        } else {
            [6, 3, 2, 5][run]
        };
        let ends = r.below(lasts) == 0 && !filling;
        if ends || length == LONG && step == FILLING {
            run = (run + 1) % 4;
        }
        let kind = if run < 3 && r.below(10) != 0 {
            run
        } else {
            // Another map only once this one is full.
            r.pick(&[0, 0, 0, 1, 2, 3][..if filling { 5 } else { 6 }])
        };
        inputs.push(match kind {
            0 if law == Law::Heights && r.below(8) == 0 => {
                let door = maps[on].seed.dimensions().door_height_mm;
                let refused = [0, door - 1, door, MAX_DIMENSION_MM + 1, u32::MAX];
                Input::Height(r.pick(&refused))
            }
            0 => {
                // Mostly another one than the last.
                let mut next = r.pick(&heights[on]);
                if next == last {
                    next = r.pick(&heights[on]);
                }
                last = next;
                Input::Height(next)
            }
            1 => Input::Undo,
            2 => Input::Redo,
            _ => {
                on = r.below(count);
                Input::Open(on)
            }
        });
    }
    History::new(law, maps, open, inputs, &head)
}

/// One of the four fixed maps of #196: its Start and other floor, where they are, the wall
/// and which way the Start faces.
fn fixed_map([start, other]: [u64; 2], x: i32, wall: u64, facing: Side) -> Dungeon {
    let start = NodeId(start);
    Dungeon::default()
        .edited(&[
            Edit::SetDimensions(Dimensions {
                wall_height_mm: 3_000,
                door_height_mm: 2_200,
                ..Dimensions::default()
            }),
            Edit::Paint(start, Cell::new(x, 0, 0)),
            Edit::Paint(NodeId(other), Cell::new(x + 2, 0, 0)),
            Edit::SetBoundary(
                start,
                Side::North,
                Boundary {
                    id: BoundaryId(wall),
                    kind: BoundaryKind::Wall,
                },
            ),
            Edit::SetStart(Some(start)),
            Edit::SetStartFacing(start, facing),
        ])
        .unwrap()
}

fn starts(r: &mut Random) -> History {
    let shared = r.below(2) == 0;
    let tiles = [[7, if shared { 18 } else { 9 }], [16, 18]];
    let maps = vec![
        Map {
            id: MapId(1),
            name: "A".into(),
            seed: fixed_map(tiles[0], 0, 23, Side::East),
        },
        Map {
            id: MapId(2),
            name: "B".into(),
            seed: fixed_map(tiles[1], 4, 31, Side::West),
        },
    ];
    let open = r.below(2);
    let mut on = open;
    let inputs = (0..r.below(25))
        .map(|_| match r.below(18) {
            0..=1 => {
                on = r.below(2);
                Input::Open(on)
            }
            2..=4 => Input::Height(r.pick(&[3_000, 3_375, 3_550, 3_860, 100_001])),
            5..=7 => Input::Start(r.pick(&tiles[on])),
            8..=11 => Input::Facing(r.pick(&tiles[on]), r.pick(&Side::ALL)),
            12..=14 => Input::Undo,
            _ => Input::Redo,
        })
        .collect();
    let profile = if shared { "S" } else { "D" };
    let head = format!("M {profile} {}", maps[open].name);
    History::new(Law::Starts, maps, open, inputs, &head)
}

fn histories(law: Law) -> Vec<History> {
    let mut r = Random(match law {
        Law::Heights => 183,
        Law::Sets => 216,
        Law::Starts => 196,
    });
    if law == Law::Starts {
        return (0..1_000).map(|_| starts(&mut r)).collect();
    }
    // R2 allows less than #183, and its answers are longer.
    let (short, long) = if law == Law::Sets {
        (500, 8)
    } else {
        (1_000, 16)
    };
    let lengths = (0..short).map(|n| n % 25).chain(vec![LONG; long]);
    lengths
        .map(|length| wall_heights(&mut r, law, length))
        .collect()
}

/// A revision of one map as the model names it, and the records that it should hold.
#[derive(Clone, Debug)]
struct Frame {
    name: String,
    records: MapRecords,
}

/// Where one map stands, according to the model.
#[derive(Clone, Debug)]
struct Now {
    frame: Frame,
    undo: usize,
    redo: usize,
}

struct Replay<'a> {
    history: &'a History,
    session: Session,
    now: Vec<Now>,
    /// The game's number for each revision that the model named, by map.
    numbers: Vec<BTreeMap<String, u64>>,
    newest: u64,
}

impl<'a> Replay<'a> {
    fn new(history: &'a History, binding: Binding) -> Self {
        let mut project = Project::default();
        for map in &history.maps {
            // Maps that were deleted leave gaps in the numbers.
            for _ in 0..map.id.0 {
                let id = project.add_map(map.name.clone(), map.seed.clone());
                let id = id.unwrap();
                if id == map.id {
                    break;
                }
                project.remove_map(id);
            }
            assert!(project.maps().contains_key(&map.id));
        }
        let open = history.maps[history.open].id;
        let first: Vec<_> = history
            .maps
            .iter()
            .map(|map| {
                let name = match history.law {
                    Law::Heights => "0".into(),
                    Law::Sets | Law::Starts => format!("{}.0", map.name),
                };
                let records = map.seed.records();
                Frame { name, records }
            })
            .collect();
        Self {
            history,
            session: Session::new(project, binding, PathBuf::new(), Some(open)).unwrap(),
            numbers: first.iter().map(|f| [(f.name.clone(), 0)].into()).collect(),
            now: first
                .into_iter()
                .map(|frame| Now {
                    frame,
                    undo: 0,
                    redo: 0,
                })
                .collect(),
            newest: 0,
        }
    }

    fn map(&self, name: &str) -> usize {
        let mut maps = self.history.maps.iter();
        maps.position(|map| map.name == name).unwrap()
    }

    /// Does one input and says what happened, in the model's letters.
    fn act(&mut self, input: Input) -> &'static str {
        let session = &mut self.session;
        let edited = |result| match result {
            Ok(true) => "C",
            Ok(false) => "=",
            Err(MapEditError::Edit(EditError::InvalidDimensions(_))) => "X",
            Err(MapEditError::Edit(EditError::NotStart(_))) => "N",
            Err(error) => panic!("{error:?}"),
        };
        let starts = self.history.law == Law::Starts;
        match input {
            Input::Open(map) => {
                assert!(session.open_map(self.history.maps[map].id));
                "O"
            }
            Input::Height(mm) => edited(session.set_wall_height(session.map_id(), mm)),
            Input::Start(tile) => edited(session.set_start(NodeId(tile))),
            Input::Facing(tile, side) => edited(session.set_start_facing(NodeId(tile), side)),
            Input::Undo if !session.undo() => "E",
            Input::Redo if !session.redo() => "E",
            Input::Undo | Input::Redo if starts => "M",
            Input::Undo => "U",
            Input::Redo => "Z",
        }
    }

    /// Reads `REVISION:HEIGHT`, or `REVISION:MAP:HEIGHT:START:FACING` for #196.
    fn frame(&self, map: usize, text: &str) -> Frame {
        let words: Vec<_> = text.split(':').collect();
        let mut records = self.history.maps[map].seed.records();
        let height = match words[..] {
            [_, height] => height,
            [_, seed, height, start, facing] => {
                let shared = self.history.question.starts_with("M S");
                let expected = [if shared { "s" } else { "d" }, "b"][map];
                assert_eq!(seed, expected, "the rest of the map");
                records.start = Some(StartRecord {
                    floor: NodeId(start.parse().unwrap()),
                    facing: FACINGS.into_iter().find(|&(_, f)| f == facing).unwrap().0,
                });
                height
            }
            _ => panic!("{text}"),
        };
        records.dimensions.wall_height_mm = height.parse().unwrap();
        let name = words[0].into();
        Frame { name, records }
    }

    /// Takes over what a step changed, `MAP=NOW/UNDO/REDO`.
    fn change(&mut self, text: &str, committed: bool) {
        let (map, view) = text.split_once('=').unwrap();
        let map = self.map(map);
        let [now, undo, redo] = view.split('/').collect::<Vec<_>>()[..] else {
            panic!("{text}");
        };
        // R2 also says how many revisions the map has had.
        let (now, had) = now
            .split_once('#')
            .map_or((now, None), |(n, h)| (n, Some(h)));
        let frame = self.frame(map, now);
        if committed {
            let number = self.session.map_revision(self.history.maps[map].id);
            assert!(number > self.newest, "revision {number} isn't a new one");
            self.newest = number;
            let known = self.numbers[map].insert(frame.name.clone(), number);
            assert_eq!(known, None, "the model names {} twice", frame.name);
            if self.history.law == Law::Heights {
                assert_eq!(frame.name, number.to_string());
            }
        }
        if let Some(had) = had {
            assert_eq!(had, self.numbers[map].len().to_string());
        }
        let count = |text: &str| {
            let (steps, usable) = text.split_at(text.len() - 1);
            let steps: usize = steps.parse().unwrap();
            assert_eq!(usable == "+", steps > 0, "{text}");
            steps
        };
        self.now[map] = Now {
            frame,
            undo: count(undo),
            redo: count(redo),
        };
    }

    /// Every map, not only the open one.
    fn compare(&self) {
        let none = Revisions::default();
        for (map, (now, numbers)) in self
            .history
            .maps
            .iter()
            .zip(self.now.iter().zip(&self.numbers))
        {
            let name = &map.name;
            let game = &self.session.project.maps()[&map.id];
            assert_eq!(game.dungeon().records(), now.frame.records, "map {name}");
            let revisions = self.session.revisions.get(&map.id).unwrap_or(&none);
            let number = numbers[&now.frame.name];
            assert_eq!(revisions.current, number, "map {name}: revision");
            let (past, future) = game.retained_snapshots_for_test();
            let (undo, redo) = (now.undo, now.redo);
            assert_eq!(
                (past.len(), future.len()),
                (undo, redo),
                "map {name}: steps"
            );
            assert_eq!(revisions.undone.len(), undo, "map {name}: Undo revisions");
            assert_eq!(revisions.redone.len(), redo, "map {name}: Redo revisions");
            assert_eq!(game.can_undo(), undo > 0, "map {name}: Undo");
            assert_eq!(game.can_redo(), redo > 0, "map {name}: Redo");
        }
    }

    /// Every revision that each map keeps, `MAP=PAST|NOW|FUTURE`, nearest first.
    fn compare_all(&self, ends: &str) {
        let ends: Vec<_> = ends.split(';').collect();
        assert_eq!(ends.len(), self.history.maps.len());
        for (at, end) in ends.into_iter().enumerate() {
            let (name, end) = end.split_once('=').unwrap();
            assert_eq!(self.map(name), at);
            let [past, now, future] = end.split('|').collect::<Vec<_>>()[..] else {
                panic!("{end}");
            };
            let now = self.frame(at, now.split('#').next().unwrap());
            let read = |steps: &str, back: bool| -> Vec<Frame> {
                let mut from = now.clone();
                let steps = steps.split(',').filter(|&step| step != "-");
                steps
                    .map(|step| {
                        // R2 has both ends of each step. They have to join up.
                        let Some((older, newer)) = step.split_once('>') else {
                            return self.frame(at, step);
                        };
                        let (near, far) = if back { (newer, older) } else { (older, newer) };
                        let near = self.frame(at, near);
                        assert_eq!(near.name, from.name);
                        assert_eq!(near.records, from.records);
                        from = self.frame(at, far);
                        from.clone()
                    })
                    .collect()
            };
            let id = self.history.maps[at].id;
            let game = &self.session.project.maps()[&id];
            let none = Revisions::default();
            let revisions = self.session.revisions.get(&id).unwrap_or(&none);
            let (past_maps, future_maps) = game.retained_snapshots_for_test();
            let past_maps: Vec<_> = past_maps.collect();
            let kept_past = revisions
                .undone
                .iter()
                .rev()
                .zip(past_maps.into_iter().rev());
            let kept_future = revisions.redone.iter().rev().zip(future_maps);
            let kept = |steps: Vec<(&u64, &Dungeon)>| -> Vec<_> {
                steps.iter().map(|(&n, map)| (n, map.records())).collect()
            };
            let told = |frames: Vec<Frame>| -> Vec<_> {
                let number = |f: &Frame| self.numbers[at][&f.name];
                frames
                    .into_iter()
                    .map(|f| (number(&f), f.records))
                    .collect()
            };
            assert_eq!(
                (revisions.current, game.dungeon().records()),
                (self.numbers[at][&now.name], now.records.clone()),
                "map {name}"
            );
            let (past, future) = (read(past, true), read(future, false));
            assert_eq!(kept(kept_past.collect()), told(past), "map {name}: Undo");
            assert_eq!(
                kept(kept_future.collect()),
                told(future),
                "map {name}: Redo"
            );
        }
    }
}

/// Says which history and step an assertion failed on.
struct Context<'a> {
    history: &'a History,
    number: usize,
    step: usize,
    answer: &'a str,
}

impl Drop for Context<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            let Self { number, step, .. } = self;
            let input = step.checked_sub(1).and_then(|i| self.history.inputs.get(i));
            eprintln!(
                "{:?} history {number}, step {step}, {input:?}\nquestion: {}\nthe model: {}",
                self.history.law, self.history.question, self.answer
            );
        }
    }
}

#[derive(Debug, Default)]
struct Seen {
    /// Each input with the model's letter for what it did.
    did: BTreeMap<String, usize>,
    /// Steps that Undo no longer keeps.
    dropped: usize,
    /// How often nothing was left to undo on a map that had dropped some.
    bottom: usize,
}

/// The answers of one law against the game, one step at a time.
fn check(law: Law) -> Seen {
    let answers = ANSWERS.into_iter().find(|&(l, _)| l == law).unwrap().1;
    let histories = histories(law);
    assert_eq!(answers.lines().count(), histories.len());
    // Nothing here is ever saved, so one folder does for every history.
    let folder = super::common::TestDir::new();
    let (binding, _) = Project::default()
        .save_as(&folder.0, bdrpg::project::Found::Nothing)
        .unwrap();
    let mut binding = Some(binding);
    let mut seen = Seen::default();
    for (number, (history, answer)) in histories.iter().zip(answers.lines()).enumerate() {
        let mut context = Context {
            history,
            number,
            step: 0,
            answer,
        };
        let [name, steps, ends] = answer.split(' ').collect::<Vec<_>>()[..] else {
            panic!("{answer}");
        };
        assert_eq!(
            name,
            label(&history.question),
            "the answers are out of date"
        );
        let steps: Vec<_> = steps.split(',').filter(|&step| step != "-").collect();
        assert_eq!(steps.len(), history.inputs.len());
        let mut replay = Replay::new(history, binding.take().unwrap());
        let mut dropped = BTreeMap::<usize, usize>::new();
        replay.compare();
        for (&input, step) in history.inputs.iter().zip(steps) {
            context.step += 1;
            let mut parts = step.split(';');
            let (what, on) = parts.next().unwrap().split_at(1);
            assert_eq!(replay.act(input), what, "what happened");
            let open = replay.map(on);
            let id = history.maps[open].id;
            assert_eq!(replay.session.map_id(), id, "the open map");
            let full = replay.now[open].undo == 50;
            for part in parts {
                replay.change(part, what == "C");
            }
            replay.compare();
            let name = format!("{input:?}");
            let name = name.split('(').next().unwrap();
            *seen.did.entry(format!("{name} {what}")).or_default() += 1;
            if full && what == "C" {
                assert_eq!(replay.now[open].undo, 50);
                *dropped.entry(open).or_default() += 1;
            }
            let empty = matches!(input, Input::Undo) && what == "E";
            seen.bottom += usize::from(empty && dropped.contains_key(&open));
        }
        replay.compare_all(ends);
        assert_eq!(!dropped.is_empty(), history.inputs.len() == LONG);
        seen.dropped += dropped.values().sum::<usize>();
        binding = Some(replay.session.binding);
    }
    println!("{law:?}: {} histories, {seen:?}", histories.len());
    seen
}

/// Every input came up often with every one of these letters, and with no others.
fn all_came_up(seen: &Seen, all: &str) {
    assert!(seen.did.keys().eq(all.split(", ")), "{seen:?}");
    assert!(seen.did.values().all(|&times| times >= 100), "{seen:?}");
}

#[test]
fn wall_height_histories_match_the_signed_model() {
    let seen = check(Law::Heights);
    let all = "Height =, Height C, Height X, Open O, Redo E, Redo Z, Undo E, Undo U";
    all_came_up(&seen, all);
    assert!(seen.dropped >= 100 && seen.bottom > 0);
}

#[test]
fn wall_height_histories_with_fixed_heights_match_the_signed_model() {
    let seen = check(Law::Sets);
    let all = "Height =, Height C, Open O, Redo E, Redo Z, Undo E, Undo U";
    all_came_up(&seen, all);
    assert!(seen.dropped >= 100 && seen.bottom > 0);
}

#[test]
fn start_and_facing_histories_match_the_signed_model() {
    let seen = check(Law::Starts);
    let all = "Facing =, Facing C, Facing N, Height =, Height C, Height X, Open O, \
               Redo E, Redo M, Start =, Start C, Undo E, Undo M";
    all_came_up(&seen, all);
}

/// Writes the questions, in files that Bend can read: see the package's README.
#[test]
#[ignore = "writes target/tmp/production-161"]
fn write_questions() {
    let folder = std::path::Path::new("../../target/tmp/production-161");
    std::fs::create_dir_all(folder).unwrap();
    for (law, file) in [
        (Law::Heights, "heights"),
        (Law::Sets, "sets"),
        (Law::Starts, "starts"),
    ] {
        let lines = histories(law).into_iter().map(|history| {
            let name = label(&history.question);
            format!("{name} {}\n", history.question)
        });
        std::fs::write(folder.join(file), lines.collect::<String>()).unwrap();
    }
}
