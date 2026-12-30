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
        let undone = self.stories[self.maps[&self.open]].undone;
        let name = match step {
            Do::Draw(stroke) => stroke.name(),
            Do::Delete { cut: true, .. } => "Cut".into(),
            Do::Uphill(..) => "Smooth uphill".into(),
            Do::Undo if differs => {
                if undone + 1 == UNDO_LIMIT {
                    self.saw("Undo: the 50th in a row".into());
                }
                self.story_mut().undone += 1;
                "Undo".into()
            }
            Do::Undo if undone == UNDO_LIMIT => "Undo, the 51st".into(),
            _ => {
                let written = format!("{step:?}");
                written.split(['(', ' ']).next().unwrap().into()
            }
        };
        if !matches!(step, Do::Undo) {
            self.story_mut().undone = 0;
        }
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
/// `side` for a wall, a door and an opening, and `cells` and `sides` for each brush. "Gone along" is
/// what went although nobody picked it.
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
Undo: the 50th in a row | nothing
Undo, the 51st: nothing
Redo: * kept | floor new | side new | portal new | finish new | Start new | older request new
Redo: floor gone | side gone | portal gone | finish gone | Start gone | anchor gone
Redo: older request gone | floor changed | side changed | finish changed | Start changed
Redo: setting changed | side moved | side moved with both floors | nothing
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
