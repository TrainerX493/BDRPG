#[path = "../../../../desktop/src/folder_picker.rs"]
mod folder_picker;

fn main() {
    let pick = folder_picker::pick("Open project", "Open", "/tmp".into(), None);
    if std::env::args().nth(1).as_deref() == Some("abandon") {
        let task = bevy::tasks::IoTaskPool::get_or_init(bevy::tasks::TaskPool::new).spawn(pick);
        std::thread::sleep(std::time::Duration::from_millis(900));
        drop(task);
        std::thread::sleep(std::time::Duration::from_millis(1500));
        println!("Picker task dropped");
    } else {
        println!("{:?}", bevy::tasks::block_on(pick));
    }
}
