//! Two editors save into one folder at the same moment. race.sh copies this file into
//! crates/editor-model/tests/ of a disposable clone and holds renames back for two seconds, so the
//! second save starts between the first one's last check and its rename.
//! Built with --cfg before for master, whose Save As takes a flag in place of what was found.
#![cfg(target_os = "linux")]
use bdrpg::project::Project;
use bdrpg::storage::SaveError;
use editor_model::Session;
use std::path::Path;
use std::time::Duration;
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
