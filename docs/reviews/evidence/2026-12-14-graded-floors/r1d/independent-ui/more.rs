#[test]
fn check_r1d_more() {
    use egui::{Event,Modifiers};
    for scale in [1.,1.5] {
        for (text,seq,ticks) in [
            ("3.1","A 6 T",60),("3.1","U T",32),("3.1","T U",31),("3.1","U Enter",32),("3.1","U A 6.0 T",60),("3.1","A 6.0 U T",61),
            ("3.1","H U 6",60),("3","H U 6",60),("0.0","H D 1",10),("9.9","H U 1",10),
            ("10.0","H D 6",60),("10.0","A D 6",60),("10.0","D B 6",96),
            ("-0.1","H U 1",10),("-0.1","A U 1",10),("-0.1","U B 4",4),
            ("-9.9","H D 1",10),("-10.0","H U 1",10),("-10.0","A U 1",10),("-10.0","U B 4",-94),
            ("9.9","U A 1",10),("0.0","D A 1",10),("9.9","U B 4 U",105),("0.0","D B 4 D",-5),
            ("9.9","A U D 1",10),("10.0","A D U 1",10),("1.9","U B 4",24),
        ] {
            for run in [0,1,2] {
                let root=tempfile::tempdir().unwrap();
                let mut h=elevation_harness(root.path(),scale);
                begin_elevation_input(&mut h,text);
                h.run();
                for tok in seq.split(' ') {
                    match tok {
                        "U"=>elevation_keys(&mut h,&[Key::ArrowUp]),
                        "D"=>elevation_keys(&mut h,&[Key::ArrowDown]),
                        "B"=>elevation_keys(&mut h,&[Key::Backspace]),
                        "T"=>elevation_keys(&mut h,&[Key::Tab]),
                        "Enter"=>elevation_keys(&mut h,&[Key::Enter]),
                        "A"=>elevation_select_all(&mut h),
                        "H"=>for pressed in [true,false] {h.input_mut().events.push(Event::Key{key:Key::Home,pressed,repeat:false,physical_key:Some(Key::Home),modifiers:Modifiers::SHIFT});},
                        _=>for c in tok.chars(){
                            h.input_mut().events.push(Event::Text(c.to_string()));
                            let key=match c {'0'=>Key::Num0,'1'=>Key::Num1,'4'=>Key::Num4,'6'=>Key::Num6,'.'=>Key::Period,_=>panic!()};
                            for pressed in [true,false] {h.input_mut().events.push(Event::Key{key,pressed,repeat:false,physical_key:Some(key),modifiers:Modifiers::NONE});}
                        },
                    }
                    if run==2 {h.run();}
                }
                if run==1 {h.run();}
                let shown=if run>0 {h.get_by_role(Role::SpinButton).accesskit_node().value().map(|s|s.replace('−',"-")).unwrap_or_default()} else {"batched".to_owned()};
                let pos=tile_center(&h,0,0);
                elevation_button(&mut h,pos,true);
                if run==2 {h.step();}
                elevation_button(&mut h,pos,false);
                h.run();
                let s=&mut h.state_mut().session;
                let actual=s.map().dungeon().floors().iter().next().map(|(i,c)|(i.0,c.level.tenths()));
                let rev=s.revision();
                let edit=s.elevation.tenths();
                let ok=actual==Some((1,ticks)) && rev==1 && edit==ticks;
                assert_eq!(s.tool,Tool::Floor);
                if let Some((i,n))=actual {
                    assert!(s.undo() && s.map().dungeon().floors().is_empty());
                    assert!(s.redo() && s.map().dungeon().floors().iter().any(|(k,c)|k.0==i&&c.level.tenths()==n));
                }
                println!("MORE scale={scale} run={run} draft={text} keys=[{seq}] shown={shown:?} height={edit} tile={actual:?} rev=0>{rev} ticks={ticks} agree={ok}");
            }
        }
    }
}
#[test]
fn check_r1d_more_open() {
    for scale in [1.,1.5] {
        for run in 0..3 {
            for seq in ["Down","Up","type","type-up"] {
                let root=tempfile::tempdir().unwrap();
                let mut h=elevation_harness(root.path(),scale);
                let center=h.get_by_role(Role::SpinButton).rect().center();
                h.input_mut().events.push(egui::Event::PointerMoved(center));h.run();
                elevation_button(&mut h,center,true);
                if run>0 {h.step();}
                h.input_mut().events.push(egui::Event::PointerButton{pos:center,button:egui::PointerButton::Primary,pressed:false,modifiers:egui::Modifiers::NONE});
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
                println!("HOVER scale={scale} run={run} keys={seq} shown={shown:?} floors={:?}",h.state().session.map().dungeon().floors());
            }
        }
    }
}
