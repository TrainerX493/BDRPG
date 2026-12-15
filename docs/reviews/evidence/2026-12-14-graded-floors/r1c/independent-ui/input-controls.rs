    #[test]
    fn review_r1c_pressed_together() {
        let mut count=0;
        for scale in [1.,1.5] {
            for text in ["5.6","-1.3","12.0","-12.0","+1.0","−2.1","1.21","-12.1","12.1","1e2"] {
                for paste in [false,true] {
                    for split in [0,1,2,3] {
                        let root = tempfile::tempdir().unwrap();
                        let mut h=elevation_harness(root.path(),scale);
                        h.get_by_role(Role::SpinButton).click();h.run();
                        h.input_mut().events.push(if paste{egui::Event::Paste(text.into())}else{egui::Event::Text(text.into())});
                        if split&1!=0{h.run();}
                        let down=text.starts_with('-') || text.starts_with('−');
                        let tick=if down{Key::ArrowDown}else{Key::ArrowUp};
                        elevation_keys(&mut h,&[tick,tick]);
                        if split&2!=0{h.run();}
                        let pos=tile_center(&h,0,0);
                        elevation_button(&mut h,pos,true);
                        if split%2==1{h.step();}
                        elevation_button(&mut h,pos,false);h.run();
                        let s=&h.state().session;
                        let observed=s.map().dungeon().floors().values().next().map(|t|t.level.tenths());
                        let expected=match text{"5.6"=>Some(58),"-1.3"=>Some(-15),"12.0"=>Some(120),"-12.0"=>Some(-120),"+1.0"=>Some(12),"−2.1"=>Some(-23),_=>None};
                        assert_eq!(observed,expected,"scale={scale} text={text} paste={paste} split={split}");
                        assert_eq!(s.revision(),u64::from(expected.is_some()));
                        assert_eq!(s.elevation.tenths(),expected.unwrap_or(0));
                        if expected.is_some(){assert!(h.state_mut().session.undo());assert!(h.state_mut().session.redo());}
                        count+=1;
                    }
                }
            }
        }
        println!("R1c: {count} exact floor cases");
    }
