//! Runs histories of several editors and outside programs on real folders, and compares every
//! outcome, what the three places for a project hold at the end and the work on the screens with
//! the Bend model behind the laws on saving (#163).
//!
//! verification/unseen-work-163/README.md says how the moves are written, what this does and
//! doesn't show, and how to make histories.txt again. Checked histories, not a proof.
#![cfg(target_os = "linux")]

#[path = "../../../tests/common/mod.rs"]
mod common;

use bdrpg::project::Found;
use bdrpg::storage::save_steps::{before_steps, SaveStep};
use bdrpg::storage::SaveError;
use common::TestDir;
use editor_model::Session;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fmt::{self, Write as _};
use std::fs;
use std::io::{self, BufRead, BufReader, Write as _};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

/// Histories, and what happens in them according to the model.
const MODEL: &str = include_str!("../../../verification/unseen-work-163/histories.txt");

/// The lines of [`MODEL`], after the hashes that it begins with. Those are of the two files that
/// gave its answers, and these must still be the same.
fn model() -> Vec<&'static str> {
    let hashes = Command::new("sha256sum")
        .args(["answers.bend", "subject.bend"])
        .current_dir("../../verification/unseen-work-163")
        .output()
        .unwrap();
    assert!(hashes.status.success(), "{hashes:?}");
    let answers = MODEL.strip_prefix(std::str::from_utf8(&hashes.stdout).unwrap());
    let answers = answers.expect("histories.txt was made with another model");
    answers.lines().collect()
}

/// What an outside program writes: a project, a damaged one, or one from an earlier version.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Project,
    Damaged,
    Earlier,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Button {
    Open(usize),
    Save(u32),
    SaveAs(usize, u32),
    /// A Save As that changes nothing first.
    SaveAsIs(usize),
    New(usize),
    Yes,
    No,
    Crash,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Move {
    /// An editor, and what its user does there. A save first changes the project, but for one.
    Press(usize, Button),
    /// A new file in place of the one there, or the same file with other bytes.
    Put {
        place: usize,
        kind: Kind,
        number: u32,
        same_file: bool,
    },
    Delete(usize),
    /// Moves the folder away.
    Take(usize),
    /// Puts the file there, if any, in a new folder that takes the place of the old one.
    Rehouse(usize),
    /// Swaps the folders at places 1 and 2.
    Swap,
}

#[derive(Clone, Debug)]
struct Turn {
    it: Move,
    /// Moves in the middle of that one's save, before these steps of it.
    inside: Vec<Cut>,
}

type Cut = (SaveStep, Vec<Move>);

struct History {
    setup: usize,
    turns: Vec<Turn>,
}

impl fmt::Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(place) => write!(f, "O.{place}"),
            Self::Save(work) => write!(f, "S.{work}"),
            Self::SaveAs(place, work) => write!(f, "A.{place}.{work}"),
            Self::SaveAsIs(place) => write!(f, "A.{place}"),
            Self::New(place) => write!(f, "W.{place}"),
            Self::Yes => f.write_str("Y"),
            Self::No => f.write_str("N"),
            Self::Crash => f.write_str("X"),
        }
    }
}

impl Button {
    /// The button that `Display` writes like this.
    fn read(text: &str) -> Self {
        let mut parts = text.split('.');
        let name = parts.next().unwrap();
        let numbers: Vec<u32> = parts.map(|n| n.parse().unwrap()).collect();
        match (name, &numbers[..]) {
            ("O", &[place]) => Self::Open(place as usize),
            ("S", &[work]) => Self::Save(work),
            ("A", &[place, work]) => Self::SaveAs(place as usize, work),
            ("A", &[place]) => Self::SaveAsIs(place as usize),
            ("W", &[place]) => Self::New(place as usize),
            ("Y", []) => Self::Yes,
            ("N", []) => Self::No,
            _ => panic!("not a button: {text}"),
        }
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Press(editor, button) => {
                write!(f, "{}.{button}", ["a", "b", "c"][editor])
            }
            Self::Put {
                place,
                kind,
                number,
                same_file,
            } => {
                let letter = if same_file { "I" } else { "R" };
                write!(f, "{letter}.{place}.{}.{number}", kind.letter())
            }
            Self::Delete(place) => write!(f, "D.{place}"),
            Self::Take(place) => write!(f, "U.{place}"),
            Self::Rehouse(place) => write!(f, "V.{place}"),
            Self::Swap => f.write_str("T"),
        }
    }
}

fn letter(step: SaveStep) -> &'static str {
    match step {
        SaveStep::Compare => "l",
        SaveStep::Stage => "c",
        SaveStep::CompareAgain => "s",
        SaveStep::Rename => "r",
        SaveStep::Finish => "w",
    }
}

impl fmt::Display for History {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.setup)?;
        for Turn { it, inside } in &self.turns {
            write!(f, " {it}")?;
            for (step, moves) in inside {
                let moves: Vec<_> = moves.iter().map(Move::to_string).collect();
                write!(f, "/{}/{}", letter(*step), moves.join("+"))?;
            }
        }
        Ok(())
    }
}

impl Kind {
    fn letter(self) -> char {
        match self {
            Self::Project => 'p',
            Self::Damaged => 'd',
            Self::Earlier => 'o',
        }
    }
}

/// The exact bytes of each file that a history can hold. A project's work is the name of its
/// only map, and work 0 is a new project.
struct Files {
    new: String,
}

impl Files {
    fn new() -> Self {
        let dir = folder(true);
        Session::create(&dir.0).unwrap();
        let new = fs::read_to_string(dir.0.join("project.json")).unwrap();
        assert_eq!(new.matches("\"Map 1\"").count(), 1);
        assert_eq!(new.matches("\"project_version\": 2").count(), 1);
        Self { new }
    }

    fn bytes(&self, kind: Kind, number: u32) -> String {
        let project = match number {
            0 => self.new.clone(),
            _ => self.new.replace("\"Map 1\"", &format!("\"{number}\"")),
        };
        match kind {
            Kind::Project => project,
            Kind::Damaged => format!("{{\"cut short\": {number}"),
            Kind::Earlier => project.replace("\"project_version\": 2", "\"project_version\": 1"),
        }
    }

    /// What a file holds, if it is one of these to the last byte.
    fn name(&self, bytes: &str) -> String {
        let number = |text: &str| {
            let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        };
        let guess = if let Some((_, rest)) = bytes.split_once("\"cut short\": ") {
            number(rest).map(|n| (Kind::Damaged, n))
        } else {
            let kind = if bytes.contains("\"project_version\": 1,") {
                Kind::Earlier
            } else {
                Kind::Project
            };
            let name = bytes
                .split_once("\"name\": \"")
                .map_or("", |(_, rest)| rest);
            match name.starts_with("Map 1\"") {
                true => Some((kind, 0)),
                false => number(name).map(|n| (kind, n)),
            }
        };
        match guess {
            Some((kind, n)) if self.bytes(kind, n) == bytes => format!("{}{n}", kind.letter()),
            _ => format!("not a file of this history: {bytes}"),
        }
    }

    /// The project file in `folder`, or 0 where there is none.
    fn at(&self, folder: &Path) -> String {
        match fs::read_to_string(folder.join("project.json")) {
            Ok(bytes) => self.name(&bytes),
            Err(err) if err.kind() == io::ErrorKind::NotFound => "0".into(),
            Err(err) => err.to_string(),
        }
    }
}

/// An open project and its open Save As question, as desktop/src/dialogs.rs keeps them.
struct Editor {
    session: Session,
    question: Option<(usize, Found)>,
}

struct World {
    /// The whole history, as `Display` writes it.
    history: String,
    root: PathBuf,
    files: Rc<Files>,
    editors: [Option<Editor>; 3],
    /// How often each editor is still to crash in the middle of a save. Until then it runs in a
    /// process of its own.
    crashes: [usize; 3],
    processes: [Option<Process>; 3],
    /// Folders and files that outside programs moved so far.
    moved: u32,
    /// A crash inside a save leaves its new file behind, under a name of its own.
    crashed_inside: bool,
}

type Shared = Rc<RefCell<World>>;

fn place(root: &Path, number: usize) -> PathBuf {
    root.join(number.to_string())
}

/// The work on an editor's screen.
fn work(editor: &Option<Editor>) -> String {
    editor.as_ref().map_or("-".into(), Editor::work)
}

impl Editor {
    fn work(&self) -> String {
        match self.session.map().name.as_str() {
            "Map 1" => "0".into(),
            name => name.into(),
        }
    }

    fn change(&mut self, work: u32) {
        let map = self.session.map_id();
        assert!(self.session.rename_map(map, &work.to_string()));
    }

    fn save(&mut self) -> String {
        self.session.save().map_or("x", |_| "s").into()
    }

    /// `offer_save_as` in desktop/src/dialogs.rs.
    fn offer_save_as(&mut self, files: &Files, root: &Path, to: usize, changed: bool) -> String {
        let directory = place(root, to);
        if self.session.is_open_directory(&directory) {
            return self.save();
        }
        match Found::look(&directory) {
            Ok(Found::Nothing) if !changed => self.save_as(files, root, to, Found::Nothing),
            Ok(found) => {
                // Nothing runs between the look and this.
                let shown = files.at(&directory);
                let kind = match &found {
                    Found::Nothing => '0',
                    Found::Project(_) => 'p',
                    Found::Unreadable(..) => 'd',
                };
                self.question = Some((to, found));
                if shown.starts_with(kind) {
                    format!("?{shown}")
                } else {
                    format!("?{kind} for {shown}")
                }
            }
            Err(_) => "x".into(),
        }
    }

    /// `save_as` in desktop/src/dialogs.rs.
    fn save_as(&mut self, files: &Files, root: &Path, to: usize, found: Found) -> String {
        match self.session.save_as(&place(root, to), found) {
            Ok(_) => "s".into(),
            Err(SaveError::Changed) => self.offer_save_as(files, root, to, true),
            Err(_) => "x".into(),
        }
    }
}

/// What an editor shows after a button, and its open project. None after a crash. A save that
/// stopped or asks also shows the work that is still on the screen.
fn press(
    files: &Files,
    root: &Path,
    editor: Option<Editor>,
    button: Button,
) -> (String, Option<Editor>) {
    let (mut shown, editor) = outcome(files, root, editor, button);
    let work = editor.as_ref().map(Editor::work).unwrap_or_default();
    match shown.chars().next() {
        Some('x') => shown += &work,
        Some('?') => shown = format!("{shown}:{work}"),
        _ => {}
    }
    (shown, editor)
}

fn outcome(
    files: &Files,
    root: &Path,
    editor: Option<Editor>,
    button: Button,
) -> (String, Option<Editor>) {
    let started = |shown: &str, session| {
        let editor = Editor {
            session,
            question: None,
        };
        let shown = shown.replace('#', &editor.work());
        (shown, Some(editor))
    };
    match (button, editor) {
        (Button::Crash, _) => ("g".into(), None),
        // A question takes only its own buttons.
        (Button::Yes | Button::No, Some(mut editor)) if editor.question.is_some() => {
            let (to, found) = editor.question.take().unwrap();
            let shown = match button {
                Button::Yes => editor.save_as(files, root, to, found),
                _ => "x".into(),
            };
            (shown, Some(editor))
        }
        (_, Some(editor)) if editor.question.is_some() => ("-".into(), Some(editor)),
        // `perform` in desktop/src/dialogs.rs: these two replace the session if they work.
        (Button::Open(at), editor) => match Session::open(&place(root, at), None) {
            Ok(session) => started("o#", session),
            Err(_) => ("x".into(), editor),
        },
        (Button::New(at), editor) => match Session::create(&place(root, at)) {
            Ok(session) => started("s", session),
            Err(_) => ("x".into(), editor),
        },
        (Button::Save(work), Some(mut editor)) => {
            editor.change(work);
            (editor.save(), Some(editor))
        }
        (Button::SaveAs(..) | Button::SaveAsIs(_), Some(mut editor)) => {
            let to = match button {
                Button::SaveAs(to, work) => {
                    editor.change(work);
                    to
                }
                Button::SaveAsIs(to) => to,
                _ => unreachable!(),
            };
            let shown = editor.offer_save_as(files, root, to, false);
            (shown, Some(editor))
        }
        (_, editor) => ("-".into(), editor),
    }
}

/// Has the root folder of a history in the process of one of its editors.
const APART: &str = "BDRPG_UNSEEN_WORK_EDITOR";

/// How long the test waits for an editor's process each time. An answer takes milliseconds.
const PATIENCE: Duration = Duration::from_secs(60);

/// One end of a socket between the test and an editor's process.
struct Lines(BufReader<UnixStream>);

impl Lines {
    fn say(&mut self, line: &str) -> io::Result<()> {
        self.0.get_mut().write_all(format!("{line}\n").as_bytes())
    }

    fn hear(&mut self) -> io::Result<String> {
        let mut line = String::new();
        self.0.read_line(&mut line)?;
        match line.pop() {
            Some('\n') => Ok(line),
            _ => Err(io::ErrorKind::UnexpectedEof.into()),
        }
    }
}

/// An editor in a process of its own. It waits before every step of a save, so killing it then is
/// a crash right there, with the folder locked. The process is this test program, started once more
/// like any other. A fork of this one wouldn't do: it has other threads, and a library's lock that
/// one of them holds just then would stay locked in the copy.
struct Process {
    child: Child,
    lines: Lines,
    /// On its screen after the last button.
    work: String,
}

impl Process {
    fn start(root: &Path) -> Self {
        let (ours, its) = UnixStream::pair().unwrap();
        ours.set_read_timeout(Some(PATIENCE)).unwrap();
        let child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "every_history_ends_as_the_bend_model_says"])
            .arg("--nocapture")
            .env(APART, root)
            .stdin(OwnedFd::from(its))
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        Self {
            child,
            lines: Lines(BufReader::new(ours)),
            work: "-".into(),
        }
    }

    /// What that process does: every button that it is told, until the test ends.
    fn play(root: &Path) {
        let socket = io::stdin().as_fd().try_clone_to_owned().unwrap();
        let test = Lines(BufReader::new(UnixStream::from(socket)));
        let test = Rc::new(RefCell::new(test));
        let files = Files::new();
        before_steps({
            let test = test.clone();
            move |step| {
                test.borrow_mut().say(letter(step)).unwrap();
                test.borrow_mut().hear().unwrap();
            }
        });
        let mut editor = None;
        loop {
            let Ok(button) = test.borrow_mut().hear() else {
                return;
            };
            let (shown, now) = press(&files, root, editor, Button::read(&button));
            editor = now;
            let said = format!("{} {shown}", work(&editor)).replace('\n', " ");
            test.borrow_mut().say(&said).unwrap();
        }
    }

    fn say(&mut self, line: &str) {
        // If it is gone, `hear` says so.
        let _ = self.lines.say(line);
    }

    /// A step that it is about to take, or its work and what it shows after a button.
    fn hear(&mut self, history: &str) -> String {
        self.lines.hear().unwrap_or_else(|err| {
            let _ = self.child.kill();
            let status = self.child.wait().unwrap();
            if err.kind() == io::ErrorKind::WouldBlock {
                panic!("{history}: an editor's process did nothing for {PATIENCE:?}");
            }
            panic!("{history}: an editor's process ended by itself, {status}");
        })
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // Once it is waited for, the system has let go of its lock too.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl World {
    /// The folders and open projects that a history starts from, as in answers.bend.
    fn start(root: &Path, files: &Rc<Files>, history: &History) -> Shared {
        let crashes = [0, 1, 2].map(|editor| {
            let crash = Move::Press(editor, Button::Crash);
            let crashes = |turn: &&Turn| {
                matches!(turn.it, Move::Press(saving, _) if saving == editor)
                    && turn.inside.iter().any(|(_, moves)| moves.contains(&crash))
            };
            history.turns.iter().filter(crashes).count()
        });
        let mut world = Self {
            history: history.to_string(),
            root: root.into(),
            files: files.clone(),
            editors: [None, None, None],
            crashes,
            processes: [None, None, None],
            moved: 0,
            crashed_inside: false,
        };
        for number in [1, 2] {
            fs::create_dir(place(root, number)).unwrap();
        }
        let put = |place, kind, number| Move::Put {
            place,
            kind,
            number,
            same_file: false,
        };
        world.outside(put(1, Kind::Project, 10));
        let second = match history.setup {
            1 => 1,
            2 => {
                world.outside(put(2, Kind::Project, 20));
                2
            }
            3 => {
                world.outside(put(2, Kind::Damaged, 20));
                1
            }
            _ => unreachable!(),
        };
        let world = Rc::new(RefCell::new(world));
        for (editor, at) in [(0, 1), (1, second)] {
            run(&world, Move::Press(editor, Button::Open(at)));
        }
        world
    }

    /// What a program that knows nothing of the lock does.
    fn outside(&mut self, it: Move) {
        let folder = |number| place(&self.root, number);
        let gone = self.root.join(format!("moved-{}", self.moved));
        self.moved += 1;
        match it {
            Move::Put {
                place,
                kind,
                number,
                same_file,
            } => {
                let folder = folder(place);
                let file = folder.join("project.json");
                let bytes = self.files.bytes(kind, number);
                if !folder.exists() {
                    // Nowhere to put it.
                } else if same_file {
                    fs::write(file, bytes).unwrap();
                } else {
                    fs::write(&gone, bytes).unwrap();
                    fs::rename(gone, file).unwrap();
                }
            }
            Move::Delete(place) => {
                let _ = fs::remove_file(folder(place).join("project.json"));
            }
            Move::Take(place) => {
                let _ = fs::rename(folder(place), gone);
            }
            Move::Rehouse(place) => {
                let (old, new) = (folder(place), gone.with_extension("new"));
                if old.join("project.json").exists() {
                    fs::create_dir(&new).unwrap();
                    fs::rename(old.join("project.json"), new.join("project.json")).unwrap();
                    fs::rename(&old, gone).unwrap();
                    fs::rename(new, old).unwrap();
                }
            }
            Move::Swap => {
                let _ = fs::rename(folder(1), &gone);
                let _ = fs::rename(folder(2), folder(1));
                let _ = fs::rename(gone, folder(2));
            }
            Move::Press(..) => unreachable!(),
        }
    }

    /// Places 1 to 3: `_` for no folder, or its file, every copy of an unreadable one, and any
    /// file that shouldn't be there.
    fn disk(&self) -> String {
        let show = |number| {
            let folder = place(&self.root, number);
            if !folder.exists() {
                return "_".into();
            }
            let mut shown = self.files.at(&folder);
            for n in 1.. {
                let copy = folder.join(format!("project.unreadable-{n}.json"));
                match fs::read_to_string(copy) {
                    Ok(bytes) => write!(shown, "+{}", self.files.name(&bytes)).unwrap(),
                    Err(_) => break,
                }
            }
            for entry in fs::read_dir(&folder).unwrap() {
                let name = entry.unwrap().file_name().into_string().unwrap();
                let left = name.starts_with(".bdrpg-save-") && self.crashed_inside;
                if name != "project.json" && !name.starts_with("project.unreadable-") && !left {
                    write!(shown, " and {name}").unwrap();
                }
            }
            shown
        };
        [1, 2, 3].map(show).join(" ")
    }

    /// The work on every editor's screen.
    fn screens(&self) -> String {
        let work = |editor: usize| match &self.processes[editor] {
            Some(process) => process.work.clone(),
            None => work(&self.editors[editor]),
        };
        [0, 1, 2].map(work).join(" ")
    }
}

/// One move with nothing inside, and what its editor shows.
fn run(world: &Shared, it: Move) -> String {
    run_with(world, it, |_| {})
}

/// `it`, with other moves in the middle of its save. Shows `[INSIDE]OUTSIDE`.
fn run_around(world: &Shared, it: Move, cuts: &[Cut]) -> String {
    let shown = Rc::new(RefCell::new(vec![String::new(); cuts.len()]));
    let last = run_with(world, it, {
        let (world, shown, cuts) = (world.clone(), shown.clone(), cuts.to_vec());
        move |now| {
            if let Some(cut) = cuts.iter().position(|(step, _)| *step == now) {
                let inside: Vec<_> = cuts[cut].1.iter().map(|&it| run(&world, it)).collect();
                shown.borrow_mut()[cut] = inside.join(",");
            }
        }
    });
    let inside: String = shown.borrow().iter().map(|s| format!("[{s}]")).collect();
    inside + &last
}

/// One move, and what its editor shows. `visit` runs before each step of its save.
fn run_with(world: &Shared, it: Move, visit: impl FnMut(SaveStep) + 'static) -> String {
    let Move::Press(number, button) = it else {
        world.borrow_mut().outside(it);
        return "-".into();
    };
    if world.borrow().crashes[number] > 0 {
        return run_apart(world, number, button, visit);
    }
    // Other editors may move during this, so the world isn't borrowed then.
    let (root, files, editor) = {
        let mut world = world.borrow_mut();
        let editor = world.editors[number].take();
        (world.root.clone(), world.files.clone(), editor)
    };
    before_steps(visit);
    let (shown, editor) = press(&files, &root, editor, button);
    before_steps(|_| {});
    world.borrow_mut().editors[number] = editor;
    shown
}

/// The same for an editor in a process of its own. Any `visit` may crash it.
fn run_apart(
    world: &Shared,
    number: usize,
    button: Button,
    mut visit: impl FnMut(SaveStep),
) -> String {
    if button == Button::Crash {
        world.borrow_mut().processes[number] = None;
        return "g".into();
    }
    {
        let world = &mut *world.borrow_mut();
        world.processes[number]
            .get_or_insert_with(|| Process::start(&world.root))
            .say(&button.to_string());
    }
    loop {
        let said = {
            let world = &mut *world.borrow_mut();
            let Some(process) = &mut world.processes[number] else {
                world.crashes[number] -= 1;
                world.crashed_inside = true;
                return "g".into();
            };
            let said = process.hear(&world.history);
            if let Some((work, shown)) = said.split_once(' ') {
                process.work = work.into();
                return shown.into();
            }
            said
        };
        let step = STEPS.into_iter().find(|&step| letter(step) == said);
        visit(step.unwrap());
        if let Some(process) = &mut world.borrow_mut().processes[number] {
            process.say("go on");
        }
    }
}

/// What each move shows, and what is on disk and on the screens at the end.
fn answer(root: &Path, files: &Rc<Files>, history: &History) -> String {
    let world = World::start(root, files, history);
    let shown: Vec<_> = history
        .turns
        .iter()
        .map(|Turn { it, inside }| match &inside[..] {
            [] => run(&world, *it),
            cuts => run_around(&world, *it, cuts),
        })
        .collect();
    let world = world.borrow();
    format!("{} {} | {}", shown.join(","), world.disk(), world.screens())
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (z ^ (z >> 31)) % n
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.below(from.len() as u64) as usize]
    }
}

const NEW: u32 = u32::MAX;

/// Numbers everything written in a history from 21 on, so that nothing is written twice.
fn numbered(setup: usize, mut turns: Vec<Turn>) -> History {
    let mut next = 21;
    let mut number = |it: &mut Move| {
        if let Move::Press(_, Button::Save(n) | Button::SaveAs(_, n))
        | Move::Put { number: n, .. } = it
        {
            if *n == NEW {
                *n = next;
                next += 1;
            }
        }
    };
    for Turn { it, inside } in &mut turns {
        number(it);
        inside
            .iter_mut()
            .flat_map(|i| &mut i.1)
            .for_each(&mut number);
    }
    History { setup, turns }
}

fn put(place: usize, kind: Kind) -> Move {
    Move::Put {
        place,
        kind,
        number: NEW,
        same_file: false,
    }
}

fn rewrite(place: usize, kind: Kind) -> Move {
    Move::Put {
        place,
        kind,
        number: NEW,
        same_file: true,
    }
}

/// A different file that holds exactly what place 1 started with.
const SAME_BYTES: Move = Move::Put {
    place: 1,
    kind: Kind::Project,
    number: 10,
    same_file: false,
};

/// Every history of up to `length` moves from these that begins with editor a, and answers only
/// questions that can be there.
fn every(length: usize, buttons: &[Button], outside: &[Move]) -> Vec<Vec<Move>> {
    let moves: Vec<_> = [0, 1]
        .into_iter()
        .flat_map(|editor| {
            buttons
                .iter()
                .map(move |&button| Move::Press(editor, button))
        })
        .chain(outside.iter().copied())
        .collect();
    let mut all = vec![];
    let mut last = vec![vec![]];
    for _ in 0..length {
        let longer = |history: &Vec<Move>| {
            let history = history.clone();
            moves.iter().filter_map(move |&it| {
                let mine = |editor| {
                    let is_mine = move |it: &&Move| matches!(it, Move::Press(e, _) if *e == editor);
                    history.iter().rev().find(is_mine)
                };
                let fits = match it {
                    Move::Press(1, _) if mine(0).is_none() => false,
                    Move::Press(editor, Button::Yes | Button::No) => matches!(
                        mine(editor),
                        Some(Move::Press(_, Button::SaveAs(..) | Button::Yes))
                    ),
                    _ => true,
                };
                fits.then(|| [&history[..], &[it]].concat())
            })
        };
        last = last.iter().flat_map(longer).collect();
        all.extend(last.iter().cloned());
    }
    all
}

/// Every history of up to two moves from a long list, and of three from a shorter one.
fn short_histories() -> Vec<History> {
    use Button::*;
    use Kind::*;
    let buttons = [
        Save(NEW),
        SaveAs(1, NEW),
        SaveAs(2, NEW),
        SaveAs(3, NEW),
        Yes,
        Open(1),
        New(2),
        Crash,
        No,
        Open(2),
        New(1),
        New(3),
    ];
    let outside = [
        put(1, Project),
        put(2, Damaged),
        rewrite(1, Project),
        Move::Delete(1),
        Move::Take(1),
        Move::Swap,
        SAME_BYTES,
        put(1, Earlier),
        put(2, Project),
        put(2, Earlier),
        rewrite(2, Damaged),
        Move::Delete(2),
        Move::Take(2),
        Move::Rehouse(1),
        Move::Rehouse(2),
    ];
    let mut histories = every(2, &buttons, &outside);
    let three = every(3, &buttons[..8], &outside[..6]);
    histories.extend(three.into_iter().filter(|moves| {
        // What comes after the last save shows nothing new.
        moves.len() == 3 && matches!(moves[2], Move::Press(_, button) if !matches!(button, Crash))
    }));
    let turn = |it| Turn { it, inside: vec![] };
    (1..=3)
        .flat_map(|setup| {
            histories
                .iter()
                .map(move |moves| numbered(setup, moves.iter().copied().map(turn).collect()))
        })
        .collect()
}

const STEPS: [SaveStep; 5] = [
    SaveStep::Compare,
    SaveStep::Stage,
    SaveStep::CompareAgain,
    SaveStep::Rename,
    SaveStep::Finish,
];

/// A save by editor a that goes through if nobody comes between.
struct Healthy {
    setup: usize,
    before: Option<Button>,
    save: Button,
    /// Where it saves to, and where editor b's own project is.
    at: usize,
    home: usize,
    /// What it replaces, exactly as it is.
    old: Option<(Kind, u32)>,
}

const fn healthy(
    setup: usize,
    before: Option<Button>,
    save: Button,
    [at, home]: [usize; 2],
    old: Option<(Kind, u32)>,
) -> Healthy {
    Healthy {
        setup,
        before,
        save,
        at,
        home,
        old,
    }
}

/// One of each kind of save.
const HEALTHY: [Healthy; 8] = {
    use Button::*;
    use Kind::*;
    let first = Some(SaveAs(2, NEW));
    let ten = Some((Project, 10));
    [
        healthy(1, None, Save(NEW), [1, 1], ten),
        healthy(1, None, SaveAs(2, NEW), [2, 1], None),
        healthy(1, None, SaveAs(3, NEW), [3, 1], None),
        healthy(1, None, New(2), [2, 1], None),
        healthy(1, None, New(3), [3, 1], None),
        healthy(2, first, Yes, [2, 2], Some((Project, 20))),
        healthy(3, first, Yes, [2, 1], Some((Damaged, 20))),
        healthy(3, Some(SaveAs(1, NEW)), Save(NEW), [1, 1], None),
    ]
};

impl Healthy {
    fn around(&self, inside: Vec<Cut>, after: Option<Move>) -> History {
        let turn = |it, inside| Turn { it, inside };
        let mut turns = vec![];
        turns.extend(self.before.map(|b| turn(Move::Press(0, b), vec![])));
        turns.push(turn(Move::Press(0, self.save), inside));
        turns.extend(after.map(|it| turn(it, vec![])));
        numbered(self.setup, turns)
    }
}

/// Other moves at every step of every kind of save, with and without a later save, and moves
/// at two steps of one save, some of which take back what they did.
fn interrupted_histories() -> Vec<History> {
    use Button::*;
    use Kind::*;
    let mut histories = vec![];
    let b = |button| Move::Press(1, button);
    for save in &HEALTHY {
        let at = save.at;
        let inner = [
            vec![b(Save(NEW))],
            vec![b(SaveAs(at, NEW))],
            vec![b(New(at))],
            vec![b(Open(at))],
            vec![put(at, Project)],
            vec![put(at, Damaged)],
            vec![rewrite(at, Project)],
            vec![rewrite(at, Damaged)],
            vec![Move::Delete(at)],
            vec![Move::Delete(at), b(SaveAs(at, NEW))],
            vec![Move::Take(at)],
            vec![Move::Take(at), b(SaveAs(at, NEW))],
            vec![Move::Rehouse(at)],
            vec![Move::Swap],
            vec![Move::Swap, b(Save(NEW))],
            vec![Move::Press(0, Crash)],
            vec![Move::Press(0, Crash), b(SaveAs(at, NEW)), b(Yes)],
        ];
        for step in STEPS {
            for moves in &inner {
                // The model lets go of the folder in the step that renames the file, and the
                // code right after it, so another save into it is told "busy" until then.
                let locked_out = match moves[..] {
                    [Move::Press(1, Save(_))] => save.home == at,
                    [Move::Press(1, SaveAs(..) | New(_))] => true,
                    [Move::Delete(_), _] | [Move::Swap, _] => true,
                    _ => false,
                };
                if step == SaveStep::Finish && locked_out {
                    continue;
                }
                // The last one shows what a save that stopped has left of the project.
                let spare = if at == 3 { 2 } else { 3 };
                let as_is = Move::Press(0, SaveAsIs(spare));
                for after in [
                    None,
                    Some(b(Save(NEW))),
                    Some(Move::Press(0, Yes)),
                    Some(as_is),
                ] {
                    histories.push(save.around(vec![(step, moves.clone())], after));
                }
            }
        }
        let back = match save.old {
            None => Move::Delete(at),
            Some((kind, number)) => Move::Put {
                place: at,
                kind,
                number,
                same_file: true,
            },
        };
        let twice = [
            [Move::Swap, Move::Swap],
            [rewrite(at, Project), back],
            [rewrite(at, Damaged), back],
            [Move::Delete(at), put(at, Project)],
            [Move::Swap, put(at, Project)],
            [put(at, Damaged), Move::Swap],
        ];
        for (i, first) in STEPS.into_iter().enumerate() {
            for second in STEPS.into_iter().skip(i + 1) {
                for [one, two] in twice {
                    let cuts = vec![(first, vec![one]), (second, vec![two])];
                    histories.push(save.around(cuts, None));
                }
            }
        }
    }
    histories
}

/// Longer histories of three editors, picked at random from a fixed seed.
fn long_histories(count: usize) -> Vec<History> {
    use Button::*;
    use Kind::*;
    let mut random = Random(163);
    let outside = |random: &mut Random| {
        let at = random.pick(&[1, 1, 2, 2, 3]);
        match random.below(10) {
            0..=2 => put(
                at,
                random.pick(&[Project, Project, Damaged, Damaged, Earlier]),
            ),
            3..=4 => rewrite(at, random.pick(&[Project, Damaged])),
            5..=6 => Move::Delete(at),
            7 => random.pick(&[Move::Take(at), Move::Rehouse(at)]),
            _ => Move::Swap,
        }
    };
    // `asked` has the editors that may have a question open.
    let press = |random: &mut Random, editor: usize, asked: &BTreeSet<usize>| {
        if asked.contains(&editor) && random.below(4) > 0 {
            return random.pick(&[Yes, Yes, Yes, No]);
        }
        let at = random.pick(&[1, 1, 2, 2, 3]);
        match random.below(12) {
            0..=3 => Save(NEW),
            4..=7 => SaveAs(at, NEW),
            8..=9 => Open(at),
            10 => New(at),
            _ => Crash,
        }
    };
    let saves = |it: Move| matches!(it, Move::Press(_, Save(_) | SaveAs(..) | New(_) | Yes));
    let note = |asked: &mut BTreeSet<usize>, it: Move| match it {
        Move::Press(editor, SaveAs(..) | Yes) => {
            asked.insert(editor);
        }
        Move::Press(editor, _) => {
            asked.remove(&editor);
        }
        _ => {}
    };
    (0..count)
        .map(|_| {
            let mut asked = BTreeSet::new();
            let mut turns = vec![];
            for _ in 0..8 + random.below(7) {
                let editor = random.below(3) as usize;
                let it = match random.below(4) {
                    0 => outside(&mut random),
                    _ => Move::Press(editor, press(&mut random, editor, &asked)),
                };
                note(&mut asked, it);
                let mut inside = vec![];
                if saves(it) && random.below(3) == 0 {
                    let step = random.pick(&STEPS);
                    let mut moves = vec![];
                    if random.below(6) == 0 {
                        moves.push(Move::Press(editor, Crash));
                    }
                    for _ in 0..1 + random.below(3) {
                        let other = (editor + 1 + random.below(2) as usize) % 3;
                        let it = match random.below(2) {
                            0 => outside(&mut random),
                            _ => Move::Press(other, press(&mut random, other, &asked)),
                        };
                        // See `locked_out`.
                        if step != SaveStep::Finish || !saves(it) {
                            note(&mut asked, it);
                            moves.push(it);
                        }
                    }
                    if !moves.is_empty() {
                        inside.push((step, moves));
                    }
                }
                turns.push(Turn { it, inside });
            }
            numbered(1 + random.below(3) as usize, turns)
        })
        .collect()
}

fn histories() -> Vec<History> {
    let mut all = short_histories();
    all.extend(interrupted_histories());
    all.extend(long_histories(1_000));
    all
}

/// A new folder in memory where there is one, as thousands of saves sync slowly on some disks.
fn folder(in_memory: bool) -> TestDir {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    if in_memory {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = format!("/dev/shm/bdrpg-unseen-work-{}-{id}", std::process::id());
        if fs::create_dir(&path).is_ok() {
            return TestDir(path.into());
        }
    }
    TestDir::new()
}

#[test]
fn every_history_ends_as_the_bend_model_says() {
    if let Some(root) = env::var_os(APART) {
        return Process::play(Path::new(&root));
    }
    let histories = histories();
    let model = model();
    assert_eq!(histories.len(), model.len(), "histories.txt is out of date");
    let threads = thread::available_parallelism()
        .map_or(1, usize::from)
        .min(4);
    let next = AtomicUsize::new(0);
    let different = Mutex::new(BTreeMap::new());
    thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let files = Rc::new(Files::new());
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(history) = histories.get(i) else {
                        break;
                    };
                    let (question, expected) = model[i].split_once(" = ").unwrap();
                    assert_eq!(
                        history.to_string(),
                        question,
                        "histories.txt is out of date"
                    );
                    let on_disk = i.is_multiple_of(20);
                    let real = answer(&folder(!on_disk).0, &files, history);
                    if real != expected {
                        let note = format!("{question}\n  model: {expected}\n  code:  {real}");
                        different.lock().unwrap().insert(i, note);
                    }
                }
            });
        }
    });
    let first: Vec<_> = different.into_inner().unwrap().into_values().collect();
    assert!(
        first.is_empty(),
        "{} of {} histories end differently, such as\n{}",
        first.len(),
        histories.len(),
        first[..first.len().min(3)].join("\n")
    );
}

/// Writes the questions for the Bend model; its answers are histories.txt.
#[test]
#[ignore = "only for making histories.txt again"]
fn write_histories_for_the_bend_model() {
    let path = concat!(env!("CARGO_TARGET_TMPDIR"), "/unseen-work-histories.txt");
    let histories: String = histories().iter().map(|h| format!("{h}\n")).collect();
    fs::write(path, histories).unwrap();
    println!("{path}");
}
