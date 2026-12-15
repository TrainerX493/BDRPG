    #[test]
    fn extra91_pass_measurement() {
        use egui::{Key, PointerButton::Primary};
        let map = Dungeon::default().edited(&(0..16_384)
            .map(|i|Edit::Paint(NodeId(i as u64+1),Cell::new(i%128,i/128,0))).collect::<Vec<_>>()).unwrap();
        let root=tempfile::tempdir().unwrap();
        let mut project=Project::default(); project.add_map("Dense".into(),map).unwrap();
        project.save(root.path()).unwrap();
        for scale in [1.,1.5] {
            for same in [false,true] {
                let mut h=workspace(Session::open(root.path(),None).unwrap(),scale);
                let pos=h.get_by_role(Role::TextInput).rect().center();
                for sample in 0..12 {
                    let t=h.ctx.input(|i|i.time)+1.;
                    h.input_mut().time=Some(t);
                    if same {h.input_mut().events.extend(click_events(pos,Primary));}
                    else {batch(&mut h,click_events(pos,Primary));}
                    h.input_mut().events.extend(key_events(Key::Num1,"1").into_iter().chain(key_events(Key::Num2,"2")));
                    let start=std::time::Instant::now();
                    h.step();
                    let first=start.elapsed().as_micros();
                    let passes=h.output().platform_output.num_completed_passes;
                    let first_query=h.state().inventory.as_ref().unwrap().query.clone();
                    let n=h.run();
                    let total=start.elapsed().as_micros();
                    assert_eq!(find(&h),"12");
                    assert!(listed(&h,"Tile Space #12   (11, 0)"));
                    assert_eq!(h.state().session.revision(),0);
                    if sample!=0 {
                        println!("metric scale={scale} same={same} sample={sample} passes={passes} first_us={first} through_idle_us={total} draws={n} interim={first_query:?}");
                    }
                    h.get_by_role_and_label(Role::Button,"×").click(); h.run();
                    assert_eq!(find(&h),"");
                }
            }
        }
    }
