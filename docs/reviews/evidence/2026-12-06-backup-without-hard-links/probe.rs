use bdrpg::project::Project;
use std::{fs, path::Path};

fn listing(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir).unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (dir, fixture) = (Path::new(&args[1]), &args[2]);
    let legacy = fs::read(fixture).unwrap();
    let _ = fs::remove_dir_all(dir);
    fs::create_dir(dir).unwrap();
    fs::write(dir.join("project.json"), &legacy).unwrap();
    let project = Project::open(dir).unwrap();
    for attempt in 1..=2 {
        let result = project.save(dir);
        println!("save {attempt}: {result:?}");
        println!("  files: {:?}", listing(dir));
        println!("  manifest unchanged: {}", fs::read(dir.join("project.json")).unwrap() == legacy);
        if let Ok(b) = fs::read(dir.join("project.pre-v2.json")) {
            println!("  backup equals original: {}", b == legacy);
        }
        if attempt == 1 && result.is_ok() {
            fs::write(dir.join("project.json"), &legacy).unwrap();
            println!("  restored original manifest for a retry");
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
