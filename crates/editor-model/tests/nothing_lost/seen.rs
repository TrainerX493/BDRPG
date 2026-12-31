//! What came up in the histories, and the list of what has to.
use super::story::{kind, line, place};
use super::*;

/// How often things came up.
pub type Counts = BTreeMap<String, usize>;

impl Tie {
    fn saw(&mut self, what: String) {
        *self.seen.entry(what).or_default() += 1;
    }

    /// What came up, for the list of what has to.
    pub fn count(
        &mut self,
        step: &Do,
        request: &Result<Option<Request>, &'static str>,
        before: &Things,
        after: &Things,
        said: Result<bool, String>,
    ) {
        let differs = before != after;
        let refused = request.is_err() || said.is_err();
        self.count_steps(step, differs, refused);
        let name = match step {
            Do::Draw(stroke) => stroke.name(),
            Do::Delete { cut: true, .. } => "Cut".into(),
            Do::Uphill(..) => "Smooth uphill".into(),
            _ => {
                let written = format!("{step:?}");
                written.split(['(', ' ']).next().unwrap().into()
            }
        };
        match request {
            Err(why) => self.saw(format!("{name}: refused, {why}")),
            Ok(None) if !matches!(step, Do::Undo | Do::Redo) => {
                self.saw(format!("{name}: nothing asked"));
            }
            Ok(request) => {
                if let Err(why) = said {
                    // `Edit(EdgeOccupied(Edge {`
                    let mut why = why.split(['(', ' ']);
                    let why = why.find(|why| !["Edit", "Blocked"].contains(why)).unwrap();
                    return self.saw(format!("{name}: refused, {why}"));
                }
                let request = request.as_ref();
                if let (Do::Draw(stroke), Some(request)) = (step, request) {
                    if differs {
                        self.saw(format!("{name}: with {}", stroke.brush()));
                    }
                    if stroke.tool == Tool::Floor && !stroke.finish_only {
                        self.near(stroke.level, request, before, after);
                    }
                }
                let copy = self.clip.as_ref().filter(|_| matches!(step, Do::Paste(..)));
                if let Some((clip, _)) = copy {
                    let far = clip.portals.iter().any(|(from, to)| from != to);
                    if clip.turned && far && differs {
                        self.saw("Paste: a turned copy with a portal".into());
                    }
                    let lines = request.unwrap().word.split(',').skip(1);
                    let sides = lines.filter(|part| part.split('.').count() == 5).count();
                    let new = after.keys().filter(|which| which.0 == 'S');
                    let new = new.filter(|which| !before.contains_key(which)).count();
                    if new < sides {
                        self.saw("Paste: a side that is there already stays".into());
                    }
                }
                self.look(&name, request, before, after);
            }
        }
    }

    /// How far Undo and Redo go, and what they come after.
    fn count_steps(&mut self, step: &Do, differs: bool, refused: bool) {
        let here = self.maps[&self.open];
        let mut others = self.maps.values().filter(|&&story| story != here);
        let full = others.any(|&story| self.stories[story].steps.there[0] == UNDO_LIMIT);
        let steps = &mut self.stories[here].steps;
        let mut saw = Vec::new();
        let between = match step {
            Do::Undo | Do::Redo => {
                let back = usize::from(matches!(step, Do::Redo));
                let name = ["Undo", "Redo"][back];
                let row = if steps.row.0 == name { steps.row.1 } else { 0 };
                if differs {
                    steps.row = (name, row + 1);
                    steps.there[back] -= 1;
                    steps.there[1 - back] += 1;
                    let since = std::mem::take(&mut steps.since);
                    saw.extend(since.iter().map(|what| format!("{name}: after {what}")));
                    if full {
                        saw.push(format!("{name}: with 50 steps on another map"));
                    }
                    if row + 1 == UNDO_LIMIT {
                        saw.push(format!("{name}: the 50th in a row"));
                        if steps.redone && back == 0 {
                            saw.push("Undo: the 50th in a row, all redone before".into());
                        }
                        steps.redone = back == 1;
                    }
                } else if row == UNDO_LIMIT {
                    saw.push(format!("{name}, the 51st: nothing"));
                } else if let Some(what) = steps.lost[back] {
                    saw.push(format!("{name}: nothing, after {what}"));
                }
                None
            }
            Do::Reopen { .. } => {
                for &story in self.maps.values() {
                    let steps = &mut self.stories[story].steps;
                    let lost = steps.there.map(|there| (there > 0).then_some("opening"));
                    *steps = Steps::default();
                    steps.lost = lost;
                }
                None
            }
            _ if differs => {
                let [undos, redos] = steps.there;
                if redos > 0 && undos + redos == UNDO_LIMIT {
                    saw.push("A change: with 50 steps, some of them undone".into());
                }
                if redos > 0 && steps.row.0 == "Redo" {
                    saw.push("A change: after some Redos, with more to redo".into());
                }
                *steps = Steps::default();
                steps.there = [UNDO_LIMIT.min(undos + 1), 0];
                steps.lost[1] = (redos > 0).then_some("a change");
                None
            }
            Do::Copy(..) => Some("Copy"),
            Do::Turn { .. } => Some("Turn"),
            Do::LetGo(..) => Some("a stroke let go"),
            Do::Save => Some("Save"),
            Do::Open(_) => Some("opening a map"),
            Do::AddMap => Some("adding a map"),
            Do::DeleteMap(_) => Some("deleting a map"),
            _ if refused => Some("a refused change"),
            _ => Some("a change of nothing"),
        };
        let reopened = matches!(step, Do::Reopen { .. });
        let elsewhere = (differs && !reopened).then_some("work on another map");
        for (n, story) in self.stories.iter_mut().enumerate() {
            story.steps.since.extend(between);
            if n != here {
                story.steps.since.extend(elsewhere);
            }
        }
        for what in saw {
            self.saw(what);
        }
    }

    /// The floors in the painted cells that are right at the limit of what comes along.
    fn near(&mut self, level: i32, request: &Request, before: &Things, after: &Things) {
        for (which, what) in before.iter().filter(|(which, _)| which.0 == 'F') {
            let (x, z, from) = place(what);
            let (far, stayed) = ((from - level).abs(), after.get(which) == Some(what));
            if request.floors.contains(&(x, z, level)) {
                if far == reach() && !stayed {
                    self.saw("Floor: a floor comes from just near enough".into());
                }
                if far == reach() + 1 && stayed {
                    self.saw("Floor: a floor just too far away stays".into());
                }
            }
        }
    }

    /// What became of each thing. Undo, Redo and opening have no request.
    pub fn look(&mut self, name: &str, request: Option<&Request>, before: &Things, after: &Things) {
        let mut saw = BTreeSet::new();
        let floor = |number: u64| ('F', vec![number]);
        let moved = |number: u64| before.get(&floor(number)) != after.get(&floor(number));
        let floors = |things: &Things| -> BTreeSet<Place> {
            let floors = things.iter().filter(|(which, _)| which.0 == 'F');
            floors.map(|(_, what)| place(what)).collect()
        };
        let (were, are) = (floors(before), floors(after));
        for one in before {
            let (which, what) = one;
            let kind = kind(one);
            let beside: Vec<_> = match which.0 {
                'S' => line(what).places().into_iter().collect(),
                _ => Vec::new(),
            };
            let beside: Vec<_> = beside.iter().filter(|at| were.contains(at)).collect();
            match after.get(which) {
                Some(now) if now == what => {
                    saw.insert(format!("{kind} kept"));
                    let needs = match which.0 {
                        'P' => what,
                        'J' => &which.1,
                        'B' => &what[..1].to_vec(),
                        'H' => &which.1[2..].to_vec(),
                        _ => &Vec::new(),
                    };
                    if needs.iter().any(|&number| moved(number)) {
                        saw.insert(format!("{kind} kept, its floor moved"));
                    }
                    if beside.iter().any(|at| !are.contains(at)) {
                        saw.insert(format!("{kind} kept by its other floor"));
                    }
                }
                Some(now) if which.0 == 'S' && now[..4] != what[..4] => {
                    let both = ["", " with both floors"][usize::from(beside.len() == 2)];
                    saw.insert(format!("{kind} moved{both}"));
                }
                Some(_) => {
                    saw.insert(format!("{kind} changed"));
                }
                None => {
                    let picked = request.map(|request| match which.0 {
                        'F' => request.floors.contains(&place(what)),
                        'S' => request.sides.contains(&line(what)),
                        _ => false,
                    });
                    let how = match picked {
                        Some(true) => "erased",
                        Some(false) => "gone along",
                        None => "gone",
                    };
                    saw.insert(format!("{kind} {how}"));
                }
            }
        }
        for one in after.iter().filter(|one| !before.contains_key(one.0)) {
            saw.insert(format!("{} new", kind(one)));
        }
        if before == after {
            saw = ["nothing".into()].into();
        }
        for what in saw {
            self.saw(format!("{name}: {what}"));
        }
    }
}

/// Everything that has to come up, by what the model says of each thing. `*` stands for each kind,
/// `side` for a wall, a door and an opening, `cells` and `sides` for each brush, and `between` for each
/// of [`BETWEEN`]. "Gone along" is what went although nobody picked it.
const EVERY: &str = "
Floor: * kept | cells | floor new | floor changed | nothing
Floor: side moved | side moved with both floors | side kept by its other floor
Floor: portal kept, its floor moved | finish kept, its floor moved | Start kept, its floor moved
Floor: anchor kept, its floor moved | older request kept, its floor moved
Floor: finish new | finish changed
Floor: a floor comes from just near enough | a floor just too far away stays
Floor: refused, AmbiguousFloorReplacement | refused, EdgeOccupied
Floor: refused, a height that can't be edited
Finish only: * kept | sides | finish new | finish changed | nothing
Finish only: refused, a height that can't be edited
Smooth uphill: * kept | finish new | finish changed | nothing
Smooth uphill: refused, a height that can't be edited
Erase: * kept | cells | floor erased | side gone along | side kept by its other floor
Erase: portal gone along | finish gone along | Start gone along | anchor gone along
Erase: older request gone along | nothing | refused, a height that can't be edited
Fill: * kept | floor erased | side gone along
Fill: wall kept by its other floor | door kept by its other floor
Fill: portal gone along | finish gone along | Start gone along | anchor gone along
Fill: older request gone along | floor new | finish new
Fill: refused, no pocket, but the outside | refused, a height that can't be edited
Delete: * kept | floor erased | side erased | side gone along
Delete: portal gone along | finish gone along | Start gone along | anchor gone along
Delete: older request gone along | refused, a height that can't be edited
Cut: * kept | floor erased | side erased | side gone along
Cut: portal gone along | finish gone along | Start gone along | anchor gone along
Cut: older request gone along | refused, a height that can't be edited
Wall: * kept | sides | wall new | door changed | opening changed | nothing
Wall: refused, a height that can't be edited
Door: * kept | with one side | door new | wall changed | opening changed | nothing
Door: refused, a height that can't be edited
Opening: * kept | sides | opening new | wall changed | door changed | nothing
Opening: refused, a height that can't be edited
Clear: * kept | sides | side erased | nothing | refused, a height that can't be edited
Paste: * kept | floor new | side new | portal new | finish new | older request new | nothing
Paste: a side that is there already stays | a turned copy with a portal
Paste: refused, Occupied | refused, EdgeOccupied | refused, NoFloor
Paste: refused, a height that can't be edited | refused, nothing copied
Start: * kept | Start new | Start changed | nothing | refused, MissingNode
Facing: * kept | Start changed | nothing | refused, not the Start
WallHeight: * kept | setting changed | nothing | refused, too low for the doors
AutoWall: * kept | setting changed | nothing
Undo: * kept | floor new | side new | portal new | finish new | Start new | anchor new
Undo: older request new | floor gone | side gone | portal gone | finish gone | Start gone
Undo: older request gone | floor changed | side changed | finish changed | Start changed
Undo: setting changed | side moved | side moved with both floors
Undo: nothing | nothing, after opening | between | with 50 steps on another map
Undo: the 50th in a row | the 50th in a row, all redone before
Undo, the 51st: nothing
Redo: * kept | floor new | side new | portal new | finish new | Start new | older request new
Redo: floor gone | side gone | portal gone | finish gone | Start gone | anchor gone
Redo: older request gone | floor changed | side changed | finish changed | Start changed
Redo: setting changed | side moved | side moved with both floors
Redo: nothing | nothing, after opening | nothing, after a change | between
Redo: the 50th in a row | with 50 steps on another map
Redo, the 51st: nothing
A change: with 50 steps, some of them undone | after some Redos, with more to redo
Open again: nothing
Open again, not saved: * kept | floor new | side new | portal new | finish new | Start new
Open again, not saved: anchor new | older request new | floor gone | side gone | portal gone
Open again, not saved: finish gone | Start gone | anchor gone | older request gone
Open again, not saved: floor changed | side changed | finish changed | Start changed
Open again, not saved: setting changed | nothing
LetGo: nothing asked
AddMap: nothing asked
DeleteMap: nothing asked
Turn: nothing asked
";

/// What has to come between a change and its Undo, and between an Undo and its Redo.
const BETWEEN: [&str; 10] = [
    "a refused change",
    "a change of nothing",
    "a stroke let go",
    "Copy",
    "Turn",
    "Save",
    "opening a map",
    "adding a map",
    "deleting a map",
    "work on another map",
];

/// Every kind of thing on a map. A finish is a painted Step or Ramp.
const KINDS_OF_THINGS: [&str; 12] = [
    "floor",
    "wall",
    "door",
    "opening",
    "portal",
    "finish",
    "Start",
    "anchor",
    "older request",
    "Custom Surface",
    "Surface's anchor",
    "setting",
];

/// The brushes that the list wants for cells and for sides. Ctrl with each shape is there too.
fn every_brush() -> Vec<String> {
    let shapes = ["freehand 1", "freehand 2", "freehand 3"];
    let shapes = shapes.into_iter().chain(["line 1", "line 2", "line 3"]);
    let shapes = shapes.chain(["rectangle"]);
    shapes.map(|brush| format!("with {brush}")).collect()
}

/// All of [`EVERY`], written out.
pub fn every() -> Vec<String> {
    let mut all = Vec::new();
    for line in EVERY.trim().lines() {
        let (name, every) = line.split_once(": ").unwrap();
        for what in every.split(" | ") {
            let what: Vec<_> = if what == "cells" || what == "sides" {
                every_brush()
            } else if what == "between" {
                BETWEEN.map(|what| format!("after {what}")).into()
            } else if let Some(rest) = what.strip_prefix('*') {
                // There is one Start, and these two are about it.
                let start = ["Start", "Facing"].contains(&name);
                let kinds = KINDS_OF_THINGS.iter();
                let kinds = kinds.filter(|&&kind| !(start && kind == "Start"));
                kinds.map(|kind| format!("{kind}{rest}")).collect()
            } else if let Some(rest) = what.strip_prefix("side ") {
                let sorts = KINDS_OF_THINGS[1..4].iter();
                sorts.map(|sort| format!("{sort} {rest}")).collect()
            } else {
                vec![what.into()]
            };
            all.extend(what.iter().map(|what| format!("{name}: {what}")));
        }
    }
    for brush in ["Wall: with", "Floor: with"] {
        let ctrl = ["freehand 1, Ctrl", "line 1, Ctrl", "rectangle, Ctrl"];
        all.extend(ctrl.map(|ctrl| format!("{brush} {ctrl}")));
    }
    all
}
