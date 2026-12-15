fn g_app(root: &std::path::Path, w:f32, height:f32, scale:f32, tool:Tool, old:i16, target:i32, zoom:f32) -> Harness<'static, Editor> {
    let mut ed=crate::shortcuts::tests::editor(root);
    if zoom>0. {
        ed.canvas.set_view(crate::canvas::View::new(vec2(0.5,0.5),zoom));
    } else {
        ed.canvas.switch_map(None);
    }
    let s=&mut ed.session;
    s.elevation=Elevation::from_tenths(target).unwrap();
    if tool==Tool::Fill {
        for (x,z) in [(0.5,-0.5),(1.5,0.5),(0.5,1.5),(-0.5,0.5)] {
            s.begin_stroke((x,z));assert!(s.finish_stroke().unwrap());
        }
    }
    s.tool=tool;
    s.elevation=Elevation::from_level(old);
    let mut h=Harness::builder().with_size(vec2(w,height)).with_pixels_per_point(scale)
        .build_ui_state(|ui,editor|{
            let ctx=ui.ctx();
            crate::shortcuts::route(ctx,editor);
            let mut root=egui::Ui::new(ctx.clone(),"root".into(),
                egui::UiBuilder::new().layer_id(egui::LayerId::background()).max_rect(ctx.viewport_rect()));
            show(&mut root,editor);
        },ed);
    h.run();
    h.step();h.run();
    h
}
fn g_pan(h:&mut Harness<'_,Editor>){
    let initial=h.state().canvas.drawn.unwrap().1;
    let at=tile_center(h,0,0);
    let last=at+vec2(31.,-13.);
    let middle=|pos,pressed|egui::Event::PointerButton{pos,button:egui::PointerButton::Middle,pressed,modifiers:egui::Modifiers::NONE};
    h.hover_at(at);h.run();
    h.input_mut().events.push(middle(at,true));h.run();
    h.hover_at(last);h.run();h.input_mut().events.push(middle(last,false));h.run();
    let panned=h.state().canvas.drawn.unwrap().1;
    assert_ne!(initial.center,panned.center);
    h.input_mut().events.push(egui::Event::MouseWheel{phase:egui::TouchPhase::Move,unit:egui::MouseWheelUnit::Point,delta:vec2(0.,105.),modifiers:egui::Modifiers::NONE});
    h.run();
    assert!(h.state().canvas.drawn.unwrap().1.zoom>panned.zoom);
}
fn g_split(h:&mut Harness<'_,Editor>, x:f32) {
    let a=egui::pos2(208.,278.);
    let b=egui::pos2(x,278.);
    h.hover_at(a);h.run();h.drag_at(a);h.run();h.hover_at(b);h.run();h.drop_at(b);h.run();
    h.step();h.run();
    assert!((h.state().canvas.drawn.unwrap().0.left()-x).abs()<1.);
}
#[test]
fn grade_g_geometry() {
    use bdrpg::spatial::Cell;
    let mut fails=0;
    for scale in [1.,1.5] {
        for tool in [Tool::Floor,Tool::Fill] {
            let floor=tool==Tool::Floor;
            let old_split=if floor {285.}else{273.};
            let threshold=if floor {1252.}else{1264.};
            for (case,w,h,divider,zoom) in [
                ("edge",1220.,720.,0.,40.),
                ("manual",if floor {1205.}else{1217.},720.,0.,12.),
                ("initial",if floor {1205.}else{1217.},720.,0.,0.),
                ("native1280",1280./scale,720./scale,0.,12.),
                ("native1366",1366./scale,768./scale,0.,12.),
                ("pane1280",1280./scale,720./scale,if scale==1.{old_split}else{242.},12.),
                ("pane1366",1366./scale,768./scale,if scale==1.{old_split+86.}else{274.},12.),
                ("pan",1280./scale,720./scale,241.,11.),
                ("tiny",800.,450.,0.,8.),
                ("narrow",800.,450.,233.,12.),
                ("compressed",800.,450.,405.,12.),
                ("widepanel",1280./scale,720./scale,413.,12.),
                ("wrap-1",threshold-1.,720.,0.,12.),
                ("wrap0",threshold,720.,0.,12.),
                ("wrap1",threshold+1.,720.,0.,12.),
                ("wrap2",threshold+2.,720.,0.,12.),
                ("settled",1220.,720.,0.,12.),
                ("long",1250.,720.,0.,12.),
                ("drag",1366./scale,768./scale,257.,26.),
            ] {
                for split in [false,true] {
                    for reverse in [false,true] {
                        let (old,draft,ticks)=if reverse {(-12,"-0.0",0)}
                            else if case=="long" || case=="pan" { (0,"-0000000000000000000000000011.7",-117) }
                            else{(0,"-11.7",-117)};
                        let root=tempfile::tempdir().unwrap();
                        let mut t=g_app(root.path(),w,h,scale,tool,old,ticks,zoom);
                        if divider>0.{g_split(&mut t,divider);}
                        let s=&t.state().session;
                        assert!(!s.smooth_paint_default());
                        let original=s.map().dungeon().clone();
                        let rev=s.revision();
                        t.get_by_label(NEW_FLOORS).click();t.run();
                        assert_eq!(t.state().session.revision(),rev);
                        assert!(t.state().session.smooth_paint_default());
                        if matches!(case,"pan"|"drag"){g_pan(&mut t);}
                        let idle=t.state().canvas.drawn.unwrap();
                        begin_elevation_input(&mut t,draft);
                        if split || matches!(case,"long"|"settled"|"pan"){t.run();}
                        if case=="settled"{t.key_press(Key::Enter);t.run();}
                        let (frame,v)=t.state().canvas.drawn.unwrap();
                        let q=if case=="edge"{if reverse{16.}else{-16.}}else if case=="long"{5.5}else{0.};
                        let at=tile_center(&t,0,0)+vec2(0.,q);
                        if split {t.hover_at(at);t.run();}
                        let (shown,camera)=t.state().canvas.drawn.unwrap();
                        let world=camera.to_world(shown,at);
                        assert_eq!(world.floor(),egui::Pos2::ZERO);
                        assert!(shown.contains(at));
                        elevation_button(&mut t,at,true);
                        if split{t.run();}
                        let pressed=t.state().canvas.drawn.unwrap();
                        let drag=case=="drag"&&floor;
                        let end=if drag{at+vec2(2.*camera.zoom,0.)}else{at};
                        elevation_button(&mut t,end,false);t.run();t.step();t.run();
                        let after=t.state().canvas.drawn.unwrap();
                        let final_world=after.1.to_world(after.0,at);
                        let s=&mut t.state_mut().session;
                        let d=s.map().dungeon().clone();
                        let level=Elevation::from_tenths(ticks).unwrap();
                        let target=Cell{x:0,z:0,level};
                        let retained=original.floors().iter().all(|(id,c)| d.floors().get(id)==Some(c)&&d.smooth_uphill(*id)==original.smooth_uphill(*id));
                        let mut new:Vec<_>=d.floors().iter().filter(|(id,_)| !original.floors().contains_key(*id)).map(|(id,c)|(id.0,c.x,c.z,c.level.tenths(),d.smooth_uphill(*id))).collect();
                        new.sort();
                        let id0=if floor {1}else{5};
                        let expected:Vec<_>=(0..(if drag{3}else{1})).map(|x|(id0+x as u64,x,0,ticks,true)).collect();
                        let stable=frame==idle.0&&frame==shown&&v.zoom==camera.zoom&&world==pressed.1.to_world(pressed.0,at)&&world==final_world;
                        let ok=stable&&s.revision()==rev+1&&s.tool==tool&&retained&&new==expected&&d.at(target).is_some()&&s.elevation==level;
                        println!("PRESS {scale} {tool:?} {case} split={split} {old}->{ticks} frame={shown:?} at={at:?} zoom={:.3} before={world:?} after={final_world:?} new={new:?} retained={retained} stable={stable} rev={rev}->{} ok={ok}",v.zoom,s.revision());
                        if !ok {fails+=1;continue;}
                        assert!(s.undo());assert_eq!(s.revision(),rev);assert_eq!(s.map().dungeon().floors(),original.floors());
                        assert_eq!(s.map().dungeon().smooth_uphill_tiles().count(),0);
                        assert!(s.redo());assert_eq!(s.map().dungeon(),&d);
                    }
                }
            }
        }
    }
    assert_eq!(fails,0);
}
#[test]
fn grade_g_limits(){
    for scale in [1.,1.5] {
        for tool in [Tool::Floor,Tool::Fill] {
            let root=tempfile::tempdir().unwrap();
            let mut t=g_app(root.path(),1280./scale,720./scale,scale,tool,0,6,12.);
            let mut shifts=0;
            for w in (800..915).step_by(2).chain(1245..1272) {
                t.set_size(vec2(w as f32,480.));
                let mut last=None;
                for old in [0,-1,1,9,-10,i16::MAX,i16::MIN,-12] {
                    t.state_mut().session.elevation=Elevation::from_level(old);t.run();t.step();t.run();
                    let f=t.state().canvas.drawn.unwrap().0;
                    let items=(f,t.get_by_role(Role::SpinButton).rect(),t.get_by_label("Exterior walls").rect(),t.get_by_label(NEW_FLOORS).rect());
                    if let Some(prior)=last {if items!=prior {shifts+=1;println!("SHIFT {scale} {tool:?} w={w} old={old} prior={prior:?} now={items:?}");}}
                    last=Some(items);
                }
            }
            println!("STABLE {scale} {tool:?} shifts={shifts}");
            for old in [i16::MIN,i16::MAX] {
                let root=tempfile::tempdir().unwrap();
                let mut t=g_app(root.path(),1366./scale,768./scale,scale,tool,old,6,12.);
                let at=tile_center(&t,0,0);
                let rev=t.state().session.revision();
                elevation_button(&mut t,at,true);elevation_button(&mut t,at,false);t.run();
                assert_eq!(t.state().session.revision(),rev);
                begin_elevation_input(&mut t,"0.6");t.run();t.hover_at(at);t.run();
                elevation_button(&mut t,at,true);t.run();elevation_button(&mut t,at,false);t.run();
                let s=&t.state().session;
                println!("EXTREME {scale} {tool:?} {old}->{} rev={rev}->{} ok={}",s.elevation.tenths(),s.revision(),s.elevation.tenths()==6&&s.revision()==rev+1);
            }
        }
    }
}
#[test]
fn grade_g_keys(){
    for scale in [1.,1.5] {
        for tool in [Tool::Floor,Tool::Fill] {
            for split in [true,false] {
                for (seq,ticks,flip) in [
                    ("Sp T",31,false),("Enter T",31,false),("U Enter T",32,false),("A 6 Enter T",60,false),
                    ("T Sp",31,true),("U ST",32,false),("U T T",32,false),("T Enter",31,true),
                    ("A - 0 . 6 U Enter ST",-5,false),("A 1 . 1 Sp T",11,false),("A - 1 . 6 Sp T",-16,false),
                    ("A 6 U A - 1 . 1 T",-11,false),("A 6 U A - 1 . 1 U T",-10,false),
                    ("Sp T Enter",31,true),("Sp ST",31,false),("A 6 Esc",0,false),("A - Esc",0,false),
                    ("A x T",0,false),("A 1 6 Enter T",0,false),("A 1 1 . 1 1 T",0,false),
                    ("A 1 . 6 U U Enter ST",18,false),("A 6 Enter 1 T",60,false),
                ] {
                    let root=tempfile::tempdir().unwrap();
                    let mut h=g_app(root.path(),1280./scale,720./scale,scale,tool,0,ticks,12.);
                    h.get_by_label(NEW_FLOORS).click();h.run();
                    begin_elevation_input(&mut h,"3.1");h.run();
                    let rev=h.state().session.revision();
                    let exterior=h.state().session.map().dungeon().exterior_walls();
                    let expected_tool=tool;
                    let send=|h:&mut Harness<'_,Editor>,tx:&str|{
                        h.input_mut().events.extend(crate::input::raw_keys(tx));h.run();
                    };
                    if split {for sym in seq.split_whitespace(){send(&mut h,sym);}}else{send(&mut h,seq);}
                    let s=&h.state().session;
                    let changed=s.map().dungeon().exterior_walls()!=exterior;
                    let now=s.revision();
                    let ok=s.smooth_paint_default()&&s.tool==expected_tool&&s.elevation.tenths()==ticks&&now==rev+u64::from(flip)&&changed==flip;
                    println!("KEY {scale} {tool:?} split={split} [{seq}] expected={ticks} got={} rev={rev}->{now} flip={changed} exteriorFocus={} brushFocus={} ok={ok}",s.elevation.tenths(),h.get_by_label("Exterior walls").is_focused(),h.get_by_label(NEW_FLOORS).is_focused());
                    if ticks==0||!ok {continue;}
                    let at=tile_center(&h,0,0);
                    elevation_button(&mut h,at,true);h.run();elevation_button(&mut h,at,false);h.run();
                    let s=&mut h.state_mut().session;
                    let d=s.map().dungeon().clone();
                    let id=d.at(bdrpg::spatial::Cell{x:0,z:0,level:Elevation::from_tenths(ticks).unwrap()}).unwrap();
                    assert_eq!(id.0,if tool==Tool::Fill{5}else{1});assert!(d.smooth_uphill(id));
                    assert_eq!(s.revision(),now+1);assert!(s.undo());assert_eq!(s.revision(),now);
                    assert!(s.redo());assert_eq!(s.map().dungeon(),&d);
                }
            }
            for w in [800.,1280./scale,1366./scale]{
                let root=tempfile::tempdir().unwrap();
                let mut h=g_app(root.path(),w,480.,scale,tool,0,0,12.);
                let rev=h.state().session.revision();
                begin_elevation_input(&mut h,"-1.5");h.run();
                h.key_press(Key::Tab);h.run();assert!(h.get_by_label("Exterior walls").is_focused());
                h.key_press(Key::Tab);h.run();assert!(h.get_by_label(NEW_FLOORS).is_focused());
                h.key_press(Key::Space);h.run();assert!(h.state().session.smooth_paint_default());
                assert_eq!(h.state().session.revision(),rev);
                assert_eq!(h.state().session.elevation.tenths(),-15);
                println!("TAB {scale} {w} {tool:?} sequential exterior -> Smooth activated without revision");
            }
        }
    }
}
#[test]
fn grade_g_absolute(){
    use bdrpg::spatial::Cell;
    for scale in [1.,1.5] {
        for tool in [Tool::Floor,Tool::Fill] {
            for split in [false,true] {
                for (width,divider,px,py,zoom) in [
                    (1220.,0.,600.,355.5,40.),
                    (1280.,if tool==Tool::Floor{285.}else{273.},if tool==Tool::Floor{667.5}else{661.5},371.5,12.),
                ] {
                    let root=tempfile::tempdir().unwrap();
                    let mut t=g_app(root.path(),width,720.,scale,tool,0,-117,zoom);
                    if divider>0. {g_split(&mut t,divider);}
                    begin_elevation_input(&mut t,"-11.7");t.run();
                    let at=egui::pos2(px,py);
                    t.hover_at(at);t.run();
                    let (f,v)=t.state().canvas.drawn.unwrap();
                    let world=v.to_world(f,at);
                    let c=Cell{x:world.x.floor() as i32,z:world.y.floor() as i32,level:Elevation::from_tenths(-117).unwrap()};
                    let pre=t.state().session.map().dungeon().clone();
                    let before=pre.at(c);
                    elevation_button(&mut t,at,true);if split{t.run();}
                    elevation_button(&mut t,at,false);t.run();
                    let (f2,v2)=t.state().canvas.drawn.unwrap();
                    let now=v2.to_world(f2,at);
                    let s=&mut t.state_mut().session;
                    let d=s.map().dungeon().clone();
                    let after=d.at(c);
                    println!("PIXEL {scale} {tool:?} split={split} x={px} y={py} world={world:?}->{now:?} before={before:?} after={after:?}");
                    assert_eq!(world,now);
                    assert_eq!(after.is_some(),before.is_none());
                    assert!(s.undo());assert_eq!(s.map().dungeon().floors(),pre.floors());
                    assert!(s.redo());assert_eq!(s.map().dungeon(),&d);
                }
            }
        }
    }
}
#[test]
fn grade_g_hover(){
    for scale in [1.,1.5] {
        for tool in [Tool::Fill,Tool::Floor] {
            let root=tempfile::tempdir().unwrap();
            let mut t=g_app(root.path(),1280./scale,720./scale,scale,Tool::Floor,0,0,28.);
            let s=&mut t.state_mut().session;
            s.elevation=Elevation::from_tenths(14).unwrap();
            s.begin_stroke((0.5,0.5));assert!(s.finish_stroke().unwrap());
            s.elevation=Elevation::from_tenths(5).unwrap();s.tool=tool;
            t.run();
            begin_elevation_input(&mut t,"1.4");t.run();
            let at=tile_center(&t,0,0);t.hover_at(at);t.run();
            let labels:Vec<_>=t.output().shapes.iter().filter_map(|s|match &s.shape{
                egui::Shape::Text(txt) if txt.galley.text().contains("Empty at")||txt.galley.text()=="1.4"=>Some(txt.galley.text().to_owned()),
                _=>None
            }).collect();
            let pre=t.state().session.map().dungeon().clone();
            elevation_button(&mut t,at,true);t.run();elevation_button(&mut t,at,false);t.run();
            let s=&mut t.state_mut().session;
            let d=s.map().dungeon().clone();
            println!("DRAFT {scale} {tool:?} brush=.5 pending=1.4 hover={labels:?} actual={} count={}->{}",s.elevation,pre.floors().len(),d.floors().len());
            assert_eq!(s.elevation.tenths(),14);
            if tool==Tool::Fill { assert!(d.floors().is_empty());assert!(s.undo());assert_eq!(s.map().dungeon(),&pre); }
            else { assert_eq!(d,pre); }
        }
    }
}
#[test]
fn grade_g_pending_fill(){
    use bdrpg::spatial::Cell;
    for scale in [1.,1.5] {
        for mode in ["settled","pending","invalid","pending-empty","pending-active"]{
            let root=tempfile::tempdir().unwrap();
            let mut t=g_app(root.path(),1280./scale,720./scale,scale,Tool::Floor,0,0,40.);
            let s=&mut t.state_mut().session;
            let new=Elevation::from_tenths(-117).unwrap();
            s.elevation=new;
            for x in -1..=1 {
                for z in -1..=1 {
                    if (x,z)==(0,0)&&mode=="pending-empty"{continue;}
                    s.begin_stroke((x as f32+0.5,z as f32+0.5));
                    assert!(s.finish_stroke().unwrap());
                }
            }
            s.elevation=if mode=="pending-active"{new}else{Elevation::from_level(0)};
            s.tool=Tool::Fill;
            t.state_mut().canvas.color_elevations=false;
            t.run();
            let pre=t.state().session.map().dungeon().clone();
            let at=tile_center(&t,0,0);
            let pixel=|t:&Harness<'_,Editor>|{
                let mut c=vec![];
                for shape in &t.output().shapes{
                    if let egui::Shape::Mesh(mesh)=&shape.shape{
                        for quad in mesh.vertices.as_chunks::<4>().0 {
                            let r=egui::Rect::from_two_pos(quad[0].pos,quad[3].pos);
                            if r.contains(at){c.push(quad[0].color.to_array());}
                        }
                    }
                }
                c
            };
            let old=pixel(&t);
            begin_elevation_input(&mut t,if mode=="invalid"{"-11.77"}else{"-11.7"});t.run();
            if mode=="settled"{t.key_press(Key::Enter);t.run();}
            t.hover_at(at);t.run();t.step();t.run();
            let hover=pixel(&t);
            let labels:Vec<_>=t.output().shapes.iter().filter_map(|s|match &s.shape{
                egui::Shape::Text(txt) if txt.galley.text().contains("Empty at")||txt.galley.text().contains("Band ")||txt.galley.text().contains("11.7")=>Some(txt.galley.text().to_owned()),_=>None
            }).collect();
            let (f,v)=t.state().canvas.drawn.unwrap();
            let before=v.to_world(f,at);
            elevation_button(&mut t,at,true);t.run();elevation_button(&mut t,at,false);t.run();
            let (f2,v2)=t.state().canvas.drawn.unwrap();
            assert_eq!(before,v2.to_world(f2,at));
            let s=&mut t.state_mut().session;
            let post=s.map().dungeon().clone();
            println!("PENDING {scale} {mode} at={at:?} world={before:?} old={old:?} hover={hover:?} labels={labels:?} actual={} count={}->{} center={:?}",s.elevation,pre.floors().len(),post.floors().len(),post.at(Cell{x:0,z:0,level:new}));
            if mode=="invalid"{assert_eq!(pre,post);continue;}
            if mode=="pending-empty"{assert_eq!(post.floors().len(),9);}else{assert!(post.floors().is_empty());}
            assert!(s.undo());assert_eq!(s.map().dungeon().floors(),pre.floors());assert!(s.redo());assert_eq!(s.map().dungeon(),&post);
        }
    }
}
