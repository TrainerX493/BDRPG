
#[test]
fn i105_r1_abbey() {
    let fresh = std::path::PathBuf::from(std::env::var_os("R1_ABBEY").unwrap());
    let session = Session::open(&fresh, None).unwrap();
    let mut e = Editor::new(session, crate::shortcuts::Keymap::for_capture(), None, None);
    let file = fresh.join("project.json");
    let before = std::fs::read(&file).unwrap();
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/abbey-tour.json");
    let mut first = None;
    for speed in [0.5, 1., 1.5] {
        let map = e.session.compiled();
        e.play = playing(&e.session, Player::launch(map, None).unwrap());
        e.play.speed = speed;
        for n in [265, 242, 219, 196, 173] {
            e.play.command(&e.session, Control::Forward);
            let w = e.play.walk.as_mut().unwrap();
            assert_eq!(w.player.node, NodeId(n));
            let seconds = if n == 173 {0.44} else {0.24} / speed;
            w.advance(map, 0.);
            w.advance(map, seconds - 0.00001);
            assert!(w.motion.is_some());
            w.advance(map, seconds + 0.00001);
            assert!(w.motion.is_none());
        }
        let tour = crate::preview::Tour::load(&script, &e.session).unwrap();
        let mut trace = vec![];
        tour.write_trace(&mut trace).unwrap();
        let lines = std::str::from_utf8(&trace).unwrap().lines().collect::<Vec<_>>();
        assert_eq!(lines.len(), 82);
        for (i, line) in lines.iter().enumerate() {
            let row: serde_json::Value = serde_json::from_str(line).unwrap();
            assert_eq!(row["frame"], i);
            assert_eq!(row["sample"], if i == 0 {0} else {(i-1)%9+1});
        }
        assert_eq!(first.get_or_insert_with(||trace.clone()), &trace);
        assert_eq!(e.session.revision(), 0);
        assert_eq!(e.session.map().dungeon().start(), Some(NodeId(288)));
        assert!(!e.session.can_undo() && !e.session.can_redo() && !e.session.unsaved());
    }
    e.session.save().unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), before);
    let mut out = std::fs::File::create_new(fresh.join("trace.jsonl")).unwrap();
    std::io::Write::write_all(&mut out, &first.unwrap()).unwrap();
}
