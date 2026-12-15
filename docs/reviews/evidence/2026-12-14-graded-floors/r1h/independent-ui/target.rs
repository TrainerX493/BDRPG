#[test]
fn grade_h_edges_and_erase() {
    use bdrpg::spatial::Cell;
    for scale in [1.,1.5] {
        for tool in [Tool::Erase,Tool::Door,Tool::Wall,Tool::Opening,Tool::Clear] {
            let root=tempfile::tempdir().unwrap();
            let mut h=g_app(root.path(),1366./scale,768./scale,scale,Tool::Floor,0,0,24.);
            let s=&mut h.state_mut().session;
            for tick in [4,6,14,15] {
                s.elevation=Elevation::from_tenths(tick).unwrap();
                s.tool=Tool::Floor;
                s.begin_stroke((0.5,0.5));
                assert!(s.finish_stroke().unwrap());
                if tick==6 || tick==14 && tool==Tool::Clear {
                    s.tool=Tool::Wall;
                    s.begin_stroke((0.98,0.5));
                    assert!(s.finish_stroke().unwrap());
                }
            }
            s.elevation=Elevation::from_tenths(5).unwrap();
            s.tool=tool;
            let seed=Cell{x:0,z:0,level:Elevation::from_tenths(14).unwrap()};
            let original=s.map().dungeon().clone();
            let rev=s.revision();
            h.step();h.run();
            g_split(&mut h,if scale==1. {351.} else {242.});
            g_pan(&mut h);
            begin_elevation_input(&mut h,"1.4");h.run();
            let (frame,view)=h.state().canvas.drawn.unwrap();
            let at=view.to_screen(frame,egui::pos2(0.962,0.514));
            h.hover_at(at);h.run();
            h.input_mut().events.push(egui::Event::MouseWheel{phase:egui::TouchPhase::Move,unit:egui::MouseWheelUnit::Point,delta:vec2(0.,77.),modifiers:egui::Modifiers::NONE});
            h.run();
            let (f,v)=h.state().canvas.drawn.unwrap();
            let q=v.to_world(f,at);
            assert!(v.zoom>view.zoom);
            assert!(q.distance(egui::pos2(0.962,0.514))<0.001);
            let s=&h.state().session;
            let before=s.map().dungeon();
            let preview=s.preview_stroke_at((q.x,q.y),seed.level).unwrap();
            assert!(s.would_change_at((q.x,q.y),seed.level));
            assert_eq!(s.elevation.tenths(),5);
            assert_eq!(before,&original);
            assert_eq!(s.revision(),rev);
            assert!(s.stroke().is_none());
            let edge=seed.edge(bdrpg::spatial::Side::East);
            if tool==Tool::Erase {assert_eq!(preview.cells(),&[(0,0)]);}
            else {assert_eq!(preview.edges(),&[edge]);}
            elevation_button(&mut h,at,true);h.run();
            let stroke=h.state().session.stroke().unwrap();
            assert_eq!(stroke.cells(),preview.cells());assert_eq!(stroke.edges(),preview.edges());
            elevation_button(&mut h,at,false);h.run();
            let s=&mut h.state_mut().session;
            let d=s.map().dungeon().clone();
            assert_eq!(s.revision(),rev+1);assert_eq!(s.elevation,seed.level);
            for (id,cell) in original.floors().iter(){
                assert_eq!(d.at(*cell),if tool==Tool::Erase&&*cell==seed{None}else{Some(*id)});
            }
            for (side,boundary) in original.boundaries().iter(){
                if *side!=edge {assert_eq!(d.boundaries().get(side),Some(boundary));}
            }
            assert_eq!(d.boundaries().contains_key(&edge),!matches!(tool,Tool::Clear|Tool::Erase));
            assert!(s.undo());assert_eq!(s.map().dungeon().boundaries(),original.boundaries());
            assert_eq!(s.map().dungeon().floors(),original.floors());
            assert!(s.redo());assert_eq!(s.map().dungeon(),&d);
            println!("EXACT {scale} {tool:?} preview/pressed/released at {:.6},{:.6} zoom {:.3} rev {rev}->{}",q.x,q.y,v.zoom,s.revision());
        }
    }
}

#[test]
fn grade_h_capacity() {
    use bdrpg::{dungeon::{Dungeon, Edit, NodeId},spatial::Cell,project::Project};
    let root=tempfile::tempdir().unwrap();
    let mut p=Project::default();
    let m=Dungeon::default().edited(&[Edit::Paint(NodeId(u64::MAX-1),Cell::new(3,3,0))]).unwrap();
    p.add_map("Cap".into(),m).unwrap();
    p.save(root.path()).unwrap();
    let mut s=editor_model::Session::open(root.path(),None).unwrap();
    s.brush_size=editor_model::BrushSize::Two;
    s.tool=Tool::Floor;s.set_smooth_paint_default(true);
    let e=Elevation::from_tenths(8).unwrap();
    let q=(0.5,0.5);
    let state=s.map().dungeon().clone();
    let before=s.preview_stroke_at(q,e).unwrap();
    let predicted=s.would_change_at(q,e);
    assert_eq!(s.map().dungeon(),&state);assert_eq!(s.elevation.tenths(),0);
    s.elevation=e;s.begin_stroke(q);
    let actual=s.finish_stroke();
    println!("CAPACITY wide={{proposed:{:?},exhausted:{},would_change_at:{predicted},result:{actual:?},revision:{}}}",before.cells(),before.out_of_ids(),s.revision());
    assert!(actual.is_err());assert_eq!(s.map().dungeon(),&state);assert!(!s.unsaved());assert!(!s.can_undo());
    s.brush_size=editor_model::BrushSize::One;
    assert!(s.would_change_at(q,e));s.begin_stroke(q);assert!(s.finish_stroke().unwrap());
    assert!(s.map().dungeon().smooth_uphill(NodeId(u64::MAX)));
    println!("CAPACITY one=accepted last id, Smooth=true");
}

#[test]
fn grade_h_repeat_navigation(){
    for scale in [1.,1.5] {
        for mode in ["workspace","integer"] {
            for input in ["T T Sp","T T Enter","T T|Sp","T T|Enter","T|T|Sp","T|T|Enter","T|T Sp","T Sp","Sp T","Enter T","T|ST|Sp"] {
                let root=tempfile::tempdir().unwrap();
                let mut h=Harness::builder().with_size(vec2(1366.,768.)/scale)
                    .with_pixels_per_point(scale).build_ui_state(
                    move |ui, editor:&mut Editor| {
                        crate::shortcuts::route(ui.ctx(),editor);
                        if mode=="workspace" {show(ui,editor);return;}
                        ui.horizontal(|ui|{
                            let s=&mut editor.session;
                            let mut v=s.elevation.whole_level().unwrap();
                            ui.add(egui::DragValue::new(&mut v).range(EDITABLE_ELEVATIONS).clamp_existing_to_range(false));
                            s.elevation=Elevation::from_level(v);
                            let mut exterior=s.map().dungeon().exterior_walls();
                            if ui.checkbox(&mut exterior,"Exterior walls").changed(){s.set_exterior_walls(exterior).unwrap();}
                            let mut smooth=s.smooth_paint_default();
                            if ui.checkbox(&mut smooth,NEW_FLOORS).changed(){s.set_smooth_paint_default(smooth);}
                        });
                    },crate::shortcuts::tests::editor(root.path())
                );
                h.state_mut().session.elevation=Elevation::from_level(3);
                h.run();h.step();h.run();
                h.get_by_role(Role::SpinButton).click();h.run();
                let was=h.state().session.map().dungeon().exterior_walls();
                let mut destinations=vec![];
                for batch in input.split('|') {
                    h.input_mut().events.extend(crate::input::raw_keys(batch));h.run();
                    destinations.push(if h.get_by_label("Exterior walls").is_focused() {"walls"} else if h.get_by_label(NEW_FLOORS).is_focused() {"brush"} else if h.get_by_role(Role::SpinButton).is_focused() {"height"} else {"other"});
                }
                let s=&h.state().session;
                let wall_change=s.map().dungeon().exterior_walls()!=was;
                println!("NAV {scale} {mode} [{input}] dest={destinations:?} walls_changed={wall_change} brush={} level={} rev={}",s.smooth_paint_default(),s.elevation,s.revision());
                if wall_change {
                    let s=&mut h.state_mut().session;
                    assert!(s.undo());assert_eq!(s.map().dungeon().exterior_walls(),was);
                    assert!(s.redo());assert_ne!(s.map().dungeon().exterior_walls(),was);
                }
            }
        }
    }
}

#[test]
fn grade_h_edges_pick_and_cycle() {
    use bdrpg::dungeon::NodeId;
    use crate::inspect::Target;
    for scale in [1.,1.5] {
        for (kind,draft,second) in [("initial","0.5",2),("manual","1.4",4),("fit","0.5",2),("overview","1.4",4)] {
            let root=tempfile::tempdir().unwrap();
            let mut h=g_app(root.path(),1366./scale,768./scale,scale,Tool::Floor,0,0,if kind=="manual"{24.}else{0.});
            let s=&mut h.state_mut().session;
            for (x,tick) in [(0,0),(0,4),(0,14),(0,15),(if kind=="overview"{600}else{16},14)] {
                s.elevation=Elevation::from_tenths(tick).unwrap();
                s.begin_stroke((x as f32+0.5,0.5));assert!(s.finish_stroke().unwrap());
            }
            s.elevation=Elevation::from_level(0);
            let rev=s.revision();
            let original=s.map().dungeon().clone();
            h.step();h.run();
            h.get_by_label("Outliner").click();h.run();
            if kind=="fit"||kind=="overview" {
                h.state_mut().session.elevation=Elevation::from_tenths(14).unwrap();
                h.state_mut().canvas.frame_map();h.step();h.run();
                h.state_mut().session.elevation=Elevation::from_level(0);h.step();h.run();
            }
            let (r,v)=h.state().canvas.drawn.unwrap();
            let at=tile_center(&h,0,0);
            begin_elevation_input(&mut h,draft);h.run();
            h.hover_at(at);h.run();h.step();h.run();
            let (frame,view)=h.state().canvas.drawn.unwrap();
            assert_eq!(v.to_world(r,at),view.to_world(frame,at));
            let e=h.state();
            assert!(e.canvas.inspection.current(&e.session).is_none());
            assert_eq!(e.session.elevation.tenths(),0);
            for id in [3,second] {
                elevation_button(&mut h,at,true);h.run();
                elevation_button(&mut h,at,false);h.run();
                let e=h.state();
                let (f,cam)=e.canvas.drawn.unwrap();
                let actual=e.canvas.inspection.current(&e.session);
                println!("PICK {scale} {kind} typed={draft} zoom={:.5} before={:?} after={:?} expected={id} actual={actual:?} height={} rev={}",v.zoom,v.to_world(r,at),cam.to_world(f,at),e.session.elevation,e.session.revision());
                assert_eq!(actual,Some(Target::Tile(NodeId(id))));
                assert_eq!(e.session.elevation,draft.parse().unwrap());
                assert_eq!(e.session.map().dungeon(),&original);
                assert_eq!(e.session.revision(),rev);
            }
        }
    }
}
