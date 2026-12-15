fn h_labels(h:&Harness<'_,Editor>) -> Vec<String> {
    h.output().shapes.iter().filter_map(|s| {
        if let egui::Shape::Text(txt)=&s.shape {
            let t=txt.galley.text();
            if t.starts_with("Band ") || t.contains("Fill erases") || t.contains("Empty at") || t.contains(" · Brush ") {
                return Some(format!("{}{}",t,if s.clip_rect.contains_rect(txt.visual_bounding_rect()) {""} else {" [clip]"}))
            }
        }
        None
    }).collect()
}
fn h_map(h:&Harness<'_,Editor>)->Vec<[u8;4]>{
    let mut colors=vec![];
    for z in -1..=1 {
        for x in -1..=1 {
            let at=tile_center(h,x,z);
            let mut color=None;
            for s in &h.output().shapes{
                if let egui::Shape::Mesh(m)=&s.shape {
                    for q in m.vertices.as_chunks::<4>().0 {
                        if egui::Rect::from_two_pos(q[0].pos,q[3].pos).contains(at) {
                            color=Some(q[0].color.to_array());
                        }
                    }
                }
            }
            colors.push(color.unwrap());
        }
    }
    colors
}
#[test]
fn grade_h_first() {
    use bdrpg::spatial::Cell;
    for scale in [1.,1.5] {
        for case in ["square","hole","stack","stack-hole","initial","cancel","invalid","enter","tab","group","long","focus"] {
            let root=tempfile::tempdir().unwrap();
            let initial=case=="initial";
            let mut h=g_app(root.path(),1280./scale,720./scale,scale,Tool::Floor,0,0,if initial {0.}else{40.});
            if matches!(case,"stack"|"stack-hole"|"long"){g_split(&mut h,if scale==1. {273.} else {253.});}
            h.get_by_label(NEW_FLOORS).click();h.run();
            let stack=case.starts_with("stack");
            let hole=case.contains("hole");
            let s=&mut h.state_mut().session;
            let target=Elevation::from_tenths(-117).unwrap();
            let old=Elevation::from_level(0);
            let mut paint=|x:i32,z:i32,ticks:i32|{
                s.elevation=Elevation::from_tenths(ticks).unwrap();
                s.begin_stroke((x as f32+0.5,z as f32+0.5));
                assert!(s.finish_stroke().unwrap());
            };
            if stack {for t in [-114,-116,-118,4,-4,0] {paint(0,0,t);}}
            if initial {paint(0,0,0);paint(18,-2,-117);}
            for z in -1..=1 {for x in -1..=1 {if !(hole&&x==0&&z==0){paint(x,z,-117);}}}
            s.tool=Tool::Fill;s.elevation=old;
            let original=s.map().dungeon().clone();
            let rev=s.revision();let dirty=s.unsaved();
            let next=original.next_node_id().unwrap();
            let seed=Cell{x:0,z:0,level:target};
            h.state_mut().canvas.color_elevations=stack;
            h.step();h.run();
            let (base,cam)=h.state().canvas.drawn.unwrap();
            let at=tile_center(&h,0,0)+vec2(if initial {cam.zoom*0.483} else {0.},0.);
            h.get_by_role(Role::SpinButton).click();h.run();
            let txt=match case {"invalid"=>"-11.77","long"=>"-0000000000000011.7",_=>"-11.7"};
            for c in txt.chars(){h.input_mut().events.push(egui::Event::Text(c.to_string()));if case!="group"{h.run();}}
            if case!="group"{
                h.hover_at(at);h.run();h.step();h.run();
                let (frame,view)=h.state().canvas.drawn.unwrap();
                let s=&h.state().session;
                assert_eq!(s.map().dungeon(),&original);
                assert_eq!((s.revision(),s.unsaved(),s.elevation,s.smooth_paint_default()),(rev,dirty,old,true));
                assert!(s.stroke().is_none());
                assert_eq!(cam.center,view.center);
                assert_eq!(cam.zoom,view.zoom);
                assert_eq!(cam.to_world(base,at),view.to_world(frame,at));
                let labels=h_labels(&h);
                let colors=h_map(&h);
                println!("PREVIEW {scale} {case} {labels:?} seed={:?} edge={:?} rev={rev} at={at:?}",colors[4],colors[0]);
                if case!="invalid"{
                    assert!(labels.iter().any(|x|x=="Band -12"));
                    let caption=if hole{"Empty at -11.7".to_owned()}else{format!("Tile Space #{} at -11.7 · Fill erases",original.at(seed).unwrap().0)};
                    assert!(labels.iter().any(|x|x.contains(&caption)&&!x.contains("[clip]")));
                    for (i,p) in colors.iter().enumerate(){
                        if hole && i==4 && !stack { assert_ne!(p,&colors[0]); }
                        else { assert_eq!(p,&colors[0]); }
                    }
                } else {assert!(!labels.iter().any(|x|x.contains("Fill erases")));}
                match case{
                    "cancel"=>{h.key_press(Key::Escape);h.run();assert!(!h_labels(&h).iter().any(|x|x.contains("Fill erases")));assert_eq!(h.state().session.map().dungeon(),&original);continue;},
                    "focus"=>{h.input_mut().events.push(egui::Event::WindowFocused(false));h.input_mut().focused=false;h.run();assert_eq!(h.state().session.map().dungeon(),&original);assert_eq!(h.state().session.elevation,old);continue;},
                    "enter"=>{h.key_press(Key::Enter);h.run();},
                    "tab"=>{h.key_press(Key::Tab);h.run();assert!(h.get_by_label("Exterior walls").is_focused());},
                    _=>{}
                }
            }
            elevation_button(&mut h,at,true);
            if case!="group"{h.run();}
            elevation_button(&mut h,at,false);h.run();
            let (f,v)=h.state().canvas.drawn.unwrap();
            let s=&mut h.state_mut().session;
            let d=s.map().dungeon().clone();
            println!("COMMIT {scale} {case} height={} world={:?} seed={:?}->{:?} n={}->{} rev={rev}->{}",s.elevation,v.to_world(f,at),original.at(seed),d.at(seed),original.floors().len(),d.floors().len(),s.revision());
            if case=="invalid" { assert_eq!(s.revision(),rev);assert_eq!(d,original);continue; }
            assert_eq!(s.elevation,target);
            assert_eq!(s.revision(),rev+1);
            if hole {assert_eq!(d.at(seed),Some(next));assert!(d.smooth_uphill(next));}
            else {assert_eq!(d.at(seed),None);}
            for (id,cell) in original.floors().iter(){
                if !hole&&cell.level==target&&cell.x.abs()<=1&&cell.z.abs()<=1 {assert_eq!(d.at(*cell),None);}
                else {assert_eq!(d.at(*cell),Some(*id));assert_eq!(d.smooth_uphill(*id),original.smooth_uphill(*id));}
            }
            assert!(s.undo());assert_eq!(s.map().dungeon().floors(),original.floors());assert_eq!(s.revision(),rev);
            assert!(s.redo());assert_eq!(s.map().dungeon(),&d);
        }
    }
}
