#[test]
fn check_r1d_entry() {
    use egui::{Event,Modifiers};
    fn spin(h:&Harness<'_,Editor>) -> String {
        let n=h.get_by_role(Role::SpinButton);
        n.accesskit_node().value().map(|s|s.replace('−',"-")).unwrap_or_default()
    }
    for scale in [1.,1.5] {
        for (text,seq,ticks) in [
            ("3.1", "U A 6.0",60), ("3.1","A 6.0 U",61), ("3.1","D A 6.0",60),("3.1","A 6.0 D",59),
            ("3.1","U A p-0.6",-6),("3.1","U A -0.5 D",-6),("5.6","U",57),("-1.3","D",-14),
            ("11.9","R D",119),("-11.9","D D D U",-119),("12.0","U",120),("-12.0","D",-120),
            ("1.9","U B 4",24),("-1.9","D B 4",-24),("1.9","U B 4 D",23),("1.9","U S 4 D",23),
            ("1.29","U",999),("12.1","D",999),("-12.1","U",999),("x","U A p5.6 D",55),
            ("3.1","U A x",999),("3.1","U A 12.1 D",999),("3.1","U A 6.0 T",60),("3.1","U T",32),
            ("3.1","U Enter",32),("1.3","W U",999),("1.3","U Esc",998),("1.3","U !",998),
            ("3.1","A U 6",60),("3","A U 6",60),("0.0","A D 1",10),("9.9","A U 1",10),
            ("0.1","A D D 1",10),("9.9","A U p1.2",12),("0.0","A D -0.6",-6),
            ("9.9","U B 4",104),("0.0","D B 4",-4),
            ("3.1","U A 6.0 A D 2",20), ("3.1","U A 6.0 U D U",61),
            ("3.1","< U",31), ("3.1","< A 6.0",31),
        ] {
        for run in [0,1,2] {
            let root=tempfile::tempdir().unwrap();
            let mut h=elevation_harness(root.path(),scale);
            let fill=seq.contains("-0.");
            let start=if fill {
                let s=&mut h.state_mut().session;
                s.elevation="-0.6".parse().unwrap();
                for x in -1..=1 {for z in -1..=1 { if x!=0||z!=0 {
                    s.begin_stroke((x as f32+0.5,z as f32+0.5));
                    assert!(s.finish_stroke().unwrap());
                }}}
                s.tool=Tool::Fill;
                s.elevation=Elevation::from_level(0);
                s.revision()
            } else {0};
            h.run();
            begin_elevation_input(&mut h,text);
            h.run();
            let pos=tile_center(&h,0,0);
            let mut early=false;
            for tok in seq.split(' ') {
                match tok {
                    "U"=>elevation_keys(&mut h,&[Key::ArrowUp]),
                    "D"=>elevation_keys(&mut h,&[Key::ArrowDown]),
                    "B"=>elevation_keys(&mut h,&[Key::Backspace]),
                    "T"=>elevation_keys(&mut h,&[Key::Tab]),
                    "W"=>{elevation_keys(&mut h,&[Key::W]);h.input_mut().events.push(Event::Text("w".into()));},
                    "Enter"=>elevation_keys(&mut h,&[Key::Enter]),
                    "Esc"=>elevation_keys(&mut h,&[Key::Escape]),
                    "!"=>h.input_mut().events.push(Event::WindowFocused(false)),
                    "A"=>elevation_select_all(&mut h),
                    "S"=>for pressed in [true,false] {h.input_mut().events.push(Event::Key{key:Key::ArrowLeft,pressed,repeat:false,physical_key:None,modifiers:Modifiers::SHIFT});},
                    "R"=>for (pressed,repeat) in [(true,false),(true,true),(true,true),(false,false)] {h.input_mut().events.push(Event::Key{key:Key::ArrowUp,pressed,repeat,physical_key:None,modifiers:Modifiers::NONE});},
                    "<"=>{early=true;elevation_button(&mut h,pos,true);elevation_button(&mut h,pos,false);},
                    _ if tok.starts_with("p")=>h.input_mut().events.push(Event::Paste(tok[1..].into())),
                    _=>for c in tok.chars(){h.input_mut().events.push(Event::Text(c.to_string()));},
                }
                if run==2 {h.run();}
            }
            if run==1 {h.run();}
            let shown=if run>0 {spin(&h)} else {"batched".to_owned()};
            if !early {
                elevation_button(&mut h,pos,true);
                if run==2 {h.run();}
                elevation_button(&mut h,pos,false);
            }
            h.run();
            let s=&mut h.state_mut().session;
            let actual=s.map().dungeon().floors().iter().find(|(_,c)|c.x==0&&c.z==0).map(|(i,c)|(i.0,c.level.tenths()));
            let rev=s.revision();
            let edit=s.elevation.tenths();
            let check=if ticks==998 {run>0||actual.is_none()} else if ticks==999 {actual.is_none()&&start==rev} else {actual==Some((if fill {9}else{1},ticks)) && rev==start+1 && edit==ticks};
            let tool=s.tool;
            assert_eq!(tool,if fill {Tool::Fill}else{Tool::Floor});
            if let Some((i,n))=actual {
                assert!(s.undo());
                assert!(!s.map().dungeon().floors().keys().any(|k|k.0==i));
                assert!(s.redo());
                assert!(s.map().dungeon().floors().iter().any(|(k,c)|k.0==i&&c.level.tenths()==n));
            }
            println!("R1D scale={scale} run={run} draft={text} keys=[{seq}] tool={tool:?} shown={shown:?} height={edit} tile={actual:?} rev={start}>{rev} ticks={ticks} agree={check}");
        }}
    }
}
#[test]
fn check_r1d_open() {
    for scale in [1.,1.5] {
        for run in 0..3 {
            for seq in ["Down","Up","type","type-up"] {
                let root=tempfile::tempdir().unwrap();
                let mut h=elevation_harness(root.path(),scale);
                let center=h.get_by_role(Role::SpinButton).rect().center();
                elevation_button(&mut h,center,true);
                if run>0 {h.run();}
                elevation_button(&mut h,center,false);
                if run>1 {h.run();}
                match seq {
                    "Down"=>{elevation_keys(&mut h,&[Key::ArrowDown]);h.input_mut().events.push(egui::Event::Text("1".into()));},
                    "Up"=>{elevation_keys(&mut h,&[Key::ArrowUp]);h.input_mut().events.push(egui::Event::Text("1".into()));},
                    "type"=>h.input_mut().events.push(egui::Event::Text("1".into())),
                    _=>{h.input_mut().events.push(egui::Event::Text("1".into()));elevation_keys(&mut h,&[Key::ArrowUp]);},
                }
                h.run();
                let shown=h.get_by_role(Role::SpinButton).accesskit_node().value().unwrap_or_default().to_string();
                let pos=tile_center(&h,0,0);
                elevation_button(&mut h,pos,true);elevation_button(&mut h,pos,false);
                h.run();
                println!("OPEN scale={scale} run={run} keys={seq} shown={shown:?} floors={:?}",h.state().session.map().dungeon().floors());
            }
        }
    }
}
