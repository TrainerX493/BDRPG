//! Two editors save into one folder at the same moment. race.sh copies this file into
//! crates/editor-model/tests/ of a disposable clone and holds renames back for two seconds, so the
//! second save starts between the first one's last check and its rename. A second test has another
//! program, which ignores the lock, create the file at any moment of a save.
//! Built with --cfg before for master, whose Save As takes a flag in place of what was found.
#![cfg(target_os = "linux")]
use bdrpg::project::Project;
use bdrpg::storage::SaveError;
use editor_model::Session;
use std::io::Write;
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::{env, fs, thread};

#[cfg(before)]
fn save_as(session: &mut Session, folder: &Path) -> Result<(), SaveError> {
    session.save_as(folder, false).map(drop)
}

#[cfg(not(before))]
fn save_as(session: &mut Session, folder: &Path) -> Result<(), SaveError> {
    let found = bdrpg::project::Found::look(folder)?;
    session.save_as(folder, found).map(drop)
}

fn save(session: &mut Session, _: &Path) -> Result<(), SaveError> {
    session.save().map(drop)
}

type Save = fn(&mut Session, &Path) -> Result<(), SaveError>;

fn race(name: &str, first: Save, second: Save) {
    let root = env::temp_dir().join(format!("race-{}-{}", std::process::id(), name.len()));
    fs::create_dir(&root).unwrap();
    let shared = root.join("shared");
    Session::create(&shared).unwrap();
    // Save works on the shared project. Save As brings another one there.
    let session = |save: usize, own: &str| match save == crate::save as Save as usize {
        true => Session::open(&shared, None).unwrap(),
        false => Session::create(&root.join(own)).unwrap(),
    };
    let mut a = session(first as usize, "a");
    let mut b = session(second as usize, "b");
    assert!(a.rename_map(a.map_id(), "First's work"));
    assert!(b.rename_map(b.map_id(), "Second's work"));
    let (a_saved, b_saved) = thread::scope(|s| {
        let a_saves = s.spawn(|| first(&mut a, &shared));
        thread::sleep(Duration::from_millis(1000));
        let b_saved = second(&mut b, &shared);
        (a_saves.join().unwrap(), b_saved)
    });
    let told = |saved: &Result<(), SaveError>| match saved {
        Ok(()) => "saved".to_string(),
        Err(err) => format!("refused ({err})"),
    };
    let on_disk = Project::open(&shared).unwrap();
    let on_disk = &on_disk.maps().values().next().unwrap().name;
    println!("{name}:");
    println!("  first {}, second {}", told(&a_saved), told(&b_saved));
    println!("  the file holds {on_disk}");
    println!(
        "  {}",
        match (a_saved.is_ok(), b_saved.is_ok()) {
            (true, true) => "LOST: both were told that their work is saved",
            (false, false) => "nobody saved",
            _ => "nothing lost: the other one knows",
        }
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "needs strace, see race.sh"]
fn saves_that_meet() {
    race("Save As during a Save", save, save_as);
    if env::var_os("FIRST_ONLY").is_some() {
        return;
    }
    race("Save during a Save As", save_as, save);
    race("two Save As runs", save_as, save_as);
}

#[cfg(before)]
fn save_as_new(project: &Project, folder: &Path) -> bool {
    project.save_as(folder, false).is_ok()
}

#[cfg(not(before))]
fn save_as_new(project: &Project, folder: &Path) -> bool {
    let found = bdrpg::project::Found::Nothing;
    project.save_as(folder, found).is_ok()
}

#[test]
#[ignore = "see race.sh"]
fn a_file_that_appears() {
    const ROUNDS: u32 = 20_000;
    let root = env::temp_dir().join(format!("appears-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let project = Project::default();
    // A save's usual length, so that the file appears at any moment of one.
    let started = Instant::now();
    for warm in 0..200 {
        let folder = root.join(format!("warm-{warm}"));
        fs::create_dir(&folder).unwrap();
        assert!(save_as_new(&project, &folder));
    }
    let usual = started.elapsed() / 200;
    let (start, starts) = mpsc::channel::<(std::path::PathBuf, Instant)>();
    let (created, creations) = mpsc::channel();
    let (mut lost, mut refused, mut in_time) = (0, 0, 0);
    thread::scope(|s| {
        s.spawn(move || {
            for (path, at) in starts {
                while Instant::now() < at {
                    std::hint::spin_loop();
                }
                let file = fs::File::create_new(path);
                created
                    .send(file.and_then(|mut file| file.write_all(b"outside")).is_ok())
                    .unwrap();
            }
        });
        for round in 0..ROUNDS {
            let folder = root.join(round.to_string());
            fs::create_dir(&folder).unwrap();
            let file = folder.join("project.json");
            let at = Instant::now() + usual * (round % 1000) / 700;
            start.send((file.clone(), at)).unwrap();
            let saved = save_as_new(&project, &folder);
            let outside = creations.recv().unwrap();
            let kept = fs::read(&file).unwrap() == b"outside";
            match (saved, outside, kept) {
                (true, true, false) => lost += 1,
                (false, true, true) => refused += 1,
                (true, false, false) => in_time += 1,
                odd => panic!("{odd:?}"),
            }
            fs::remove_dir_all(folder).unwrap();
        }
        drop(start);
    });
    fs::remove_dir_all(root).unwrap();
    println!(
        "another program creates the file during a Save As into an empty folder, {ROUNDS} times:"
    );
    println!("  {refused} saves refused, the file is untouched");
    println!("  {in_time} saves came first, and the other program was told that the file exists");
    println!(
        "  {lost} times LOST: both were told that it worked, and the other program's file is gone"
    );
}
