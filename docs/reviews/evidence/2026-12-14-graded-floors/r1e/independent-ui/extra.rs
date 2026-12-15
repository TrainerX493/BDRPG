fn drive(h: &mut Harness<'_, Editor>, token: &str) {
    use egui::Modifiers as M;
    match token {
        "A"=>elevation_select_all(h),
        "R"=>elevation_modified_key(h,Key::Home,M::SHIFT),
        "T"=>elevation_keys(h,&[Key::Tab]),
        "ST"=>elevation_modified_key(h,Key::Tab,M::SHIFT),
        "L"=>elevation_keys(h,&[Key::ArrowLeft]),
        "SL"=>elevation_modified_key(h,Key::ArrowLeft,M::SHIFT),
        "SR"=>elevation_modified_key(h,Key::ArrowRight,M::SHIFT),
        "U"=>elevation_keys(h,&[Key::ArrowUp]),
        "D"=>elevation_keys(h,&[Key::ArrowDown]),
        "B"=>elevation_keys(h,&[Key::Backspace]),
        "Enter"=>elevation_keys(h,&[Key::Enter]),
        "Esc"=>elevation_keys(h,&[Key::Escape]),
        "Z"=>elevation_modified_key(h,Key::Z,M::COMMAND|M::CTRL),
        "Y"=>elevation_modified_key(h,Key::Y,M::COMMAND|M::CTRL),
        "Sp"=>elevation_keys(h,&[Key::Space]),
        _ if token.starts_with('p')=>h.input_mut().events.push(egui::Event::Paste(token[1..].to_owned())),
        _=>for c in token.chars(){h.input_mut().events.push(egui::Event::Text(c.to_string()));},
    }
}

fn ends(h:&Harness<'_,Editor>) -> (usize,usize) {
    let id=h.ctx.memory(|m|m.focused()).unwrap();
    let cr=egui::text_edit::TextEditState::load(&h.ctx,id).unwrap().cursor.char_range().unwrap();
    (cr.primary.index.0,cr.secondary.index.0)
}

fn shown(h:&Harness<'_,Editor>) -> String {
    h.get_by_role(Role::SpinButton).accesskit_node().value().unwrap_or_default().replace('−',"-")
}

#[test]
fn indep_sweep() {
    let mut count=0;
    for scale in [1.0,1.5] {
        let root=tempfile::tempdir().unwrap();
        let mut h=elevation_harness(root.path(),scale);
        h.get_by_role(Role::SpinButton).click();h.run();
        assert_eq!(ends(&h),(3,0));
        for t in -120i32..=120 {
            for (dir,d) in [("U",1),("D",-1)] {
                let start=format!("{:.1}",f64::from(t)/10.);
                let end=format!("{:.1}",f64::from((t+d).clamp(-120,120))/10.);
                let n=end.len();
                for (sel,range) in [("A",(n,0)),("R",(0,n)),("",(n,n)),("L",(n-1,n-1)),("SL",(n-1,n))] {
                    drive(&mut h,"A"); drive(&mut h,&start);
                    if !sel.is_empty() {drive(&mut h,sel);}
                    drive(&mut h,dir);
                    h.step();
                    assert_eq!(shown(&h),end,"scale={scale} start={start} sel={sel} dir={dir}");
                    assert_eq!(ends(&h),range,"scale={scale} start={start} sel={sel} dir={dir}");
                    assert_eq!(h.state().session.revision(),0);
                    count+=1;
                }
            }
        }
    }
    println!("SWEEP {count} focused shown, directed edges, revision");
}

#[test]
fn indep_keyboard() {
    use bdrpg::spatial::Cell;
    let mut bad=0;
    for scale in [1.0,1.5] {
        for mode in 0..3 {
            for (initial,seq,target,fill) in [
                ("auto","D 1",10,false),("3","A U 6",60,false),("3","R U p6",60,false),
                ("0.0","R D SR 0.6",-6,true),("0.0","A D p-0.6",-6,true),
                ("9.9","U B 4",104,false),("-9.9","D B 4",-104,false),
                ("-10.0","R U D 1",10,false),("10.0","R D U p-0.6",-6,true),
                ("1.9","U B 4",24,false),("11.9","U U D U",120,false),("-11.9","D D U D",-120,false),
                ("1.29","D A 0.5 U T",6,false),("3.1","U T",32,false),("3.1","A 6 T",60,false),
                ("3.1","U A 6.0 T",60,false),("3.1","T U",31,false),("3.1","U Enter",32,false),
                ("3.1","R 6.0 U T",61,false),("3.1","U A p6 D U T 9",60,false),
                ("3.1","R p-0.5 D ST U",-6,true),("3.1","ST U",31,false),("3.1","U ST",32,false),
                ("3.1","R 6 ST",60,false),("3.1","U A 6.0 ST",60,false),
                ("3.1","U T D",32,false),("3.1","U T 9",32,false),
                ("3.1","A 1.29 U",999,false),("3.1","A -12.1 U",999,false),
                ("3.1","U A 1.29 T",998,false),("3.1","A 12.1 ST",998,false),
                ("3.1","U T T",997,false),("3.1","A 6 ST ST",997,false),
                ("3.1","U Enter T",997,false),("3.1","A 6 Enter T",997,false),
                ("3.1","A x Enter T",997,false),("3.1","U Enter ST",997,false),
                ("3.1","A 6 Enter ST",997,false),("3.1","A x Enter ST",997,false),
                ("3.1","A x T T",997,false),("3.1","A x ST ST",997,false),("3.1","U Esc",997,false),("3.1","U A 6 T Esc",997,false),
                ("3.1","U Z Y T",997,false),("3.1","A 6 U Z Y T",997,false),
                ("3.1","U T Sp",997,false),("3.1","U T Enter",997,false),
            ] {
                let root=tempfile::tempdir().unwrap();
                let mut h=elevation_harness(root.path(),scale);
                if fill {
                    let s=&mut h.state_mut().session;
                    s.elevation=Elevation::from_tenths(-6).unwrap();
                    for (x,z) in [(-1,1),(0,1),(1,1),(-1,0),(1,0),(-1,-1),(0,-1),(1,-1)] {
                        s.begin_stroke((x as f32+0.5,z as f32+0.5)); assert!(s.finish_stroke().unwrap());
                    }
                    s.elevation=Elevation::from_level(0);
                    s.tool=Tool::Fill;
                    h.run();
                }
                h.get_by_role(Role::SpinButton).click();h.run();
                if initial!="auto" {drive(&mut h,initial);h.run();}
                let rev=h.state().session.revision();
                let was=h.state().session.map().dungeon().exterior_walls();
                let pos=tile_center(&h,0,0);
                for token in seq.split_whitespace() {
                    drive(&mut h,token);
                    if mode==2 {h.run();}
                }
                if mode==1 {h.run();}
                let display=if mode==0 {"batched".to_owned()}else{shown(&h)};
                let focus=if mode!=0 {h.get_by_role(Role::SpinButton).is_focused()}else{false};
                let dest=if mode!=0 {h.get_by_label("Exterior walls").is_focused()}else{false};
                elevation_button(&mut h,pos,true);
                if mode==2 {h.step();}
                elevation_button(&mut h,pos,false);h.run();
                let s=&mut h.state_mut().session;
                let diff=s.revision()-rev;
                let switched=was!=s.map().dungeon().exterior_walls();
                let actual=s.map().dungeon().floors().iter().find(|(_,cell)|cell.x==0&&cell.z==0).map(|(id,cell)|(id.0,cell.level.tenths()));
                println!("ROW {scale} m{mode} {initial} [{seq}] want={target} shown={display} focus={focus} dest={dest} walls_changed={switched} height={} actual={actual:?} delta={diff}",s.elevation.tenths());
                if target==999 || target==998&&mode==0 {assert!(actual.is_none()&&diff==0);}
                if target>=997 {continue;}
                if actual!=Some((if fill{9}else{1},target)){bad+=1;continue;}
                assert_eq!(diff,1);assert_eq!(s.elevation.tenths(),target);
                let cell=Cell{x:0,z:0,level:Elevation::from_tenths(target).unwrap()};
                let id=s.map().dungeon().at(cell).unwrap();
                assert!(s.undo());assert_eq!(s.revision(),rev);
                assert!(s.map().dungeon().at(cell).is_none());
                assert!(s.redo());assert_eq!(s.revision(),rev+1);
                assert_eq!(s.map().dungeon().at(cell),Some(id));
            }
        }
    }
    assert_eq!(bad,0);
}
