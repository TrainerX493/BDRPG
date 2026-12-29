#[test]
fn independent_raw_gestures(){
    use crate::{Editor,canvas::View};
    use bdrpg::{spatial::{Cell,Elevation},dungeon::{NodeId,Dungeon,Edit,Finish}};
    for moved in [false,true] {
        for initial in [true,false] {
            let root=tempfile::tempdir().unwrap();
            let mut editor=crate::shortcuts::tests::editor(root.path());
            let cell=|x,h| Cell{x,z:0,level:Elevation::from_tenths(h).unwrap()};
            let map=Dungeon::default().edited(&[
                Edit::Paint(NodeId(52),cell(-1,50)),Edit::Paint(NodeId(5),cell(0,51)),
                Edit::SetFinish(NodeId(52),NodeId(5),Finish::Step),
                Edit::SetStart(Some(NodeId(5))) ]).unwrap();
            std::fs::create_dir(root.path().join("raw")).unwrap();
            editor.session=crate::authored_fixture::open(&root.path().join("raw"),&map);
            editor.session.elevation=cell(-1,50).level;
            editor.session.set_finish_only(initial);
            editor.session.set_smooth_paint_default(true);
            editor.canvas.set_view(View::new(egui::vec2(0.,0.5),70.));
            let mut h=EditorInputHarness::new(editor);
            let w=h.window();
            h.step_at(0.2,vec![]);
            h.step_at(0.3,vec![]);
            let (frame,view)=h.world().resource::<Editor>().canvas.drawn.unwrap();
            let at=view.to_screen(frame,egui::pos2(-0.07,0.29));
            let end=view.to_screen(frame,egui::pos2(-0.07,0.78));
            let field_id=h.world().resource::<Editor>().number_fields[0];
            let context=h.context();
            let field=h.world_mut().get_mut::<bevy_egui::EguiContext>(context).unwrap().get_mut()
                .read_response(field_id).unwrap().interact_rect.center();
            h.step_at(0.4,vec![raw_move(w,field),raw_primary(w,true),raw_primary(w,false)]);
            h.step_at(0.42,vec![]);
            for t in [0.46,0.5,0.54] {
                let tab=raw_key(w,KeyCode::Tab,Key::Tab);
                let mut rel=tab.clone();
                if let WindowEvent::KeyboardInput(input)=&mut rel { input.state=ButtonState::Released; }
                h.step_at(t,vec![tab,rel]);
            }
            let focus=|h:&mut EditorInputHarness|h.world_mut().get_mut::<bevy_egui::EguiContext>(context).unwrap().get_mut().memory(|mem|mem.focused());
            let focused=focus(&mut h).unwrap();
            let bounds=h.world_mut().get_mut::<bevy_egui::EguiContext>(context).unwrap().get_mut().read_response(focused).unwrap().rect;
            assert!(bounds.contains(h.position("Finish only")));
            h.step_at(0.6,vec![raw_move(w,at),raw_primary(w,true)]);
            if moved { h.step_at(0.63,vec![raw_move(w,end)]); }
            assert_eq!(focus(&mut h),Some(focused));
            assert!(h.world().resource::<Editor>().session.stroke().is_some());
            let space=raw_key(w,KeyCode::Space,Key::Space);
            h.step_at(0.67,vec![space,raw_primary(w,false)]);
            let after=focus(&mut h);
            let s=&h.world().resource::<Editor>().session;
            println!("initial={initial} moved={moved} focus={after:?} mode={} rev={} {:?}",s.finish_only(),s.revision(),s.map().dungeon().records());
            assert_eq!(s.finish_only(),initial^moved);
            assert!(s.stroke().is_none());
            assert_eq!(s.revision(),u64::from(!moved));
            let mut expected=map.records();
            if !moved {expected.finishes[0].2=Finish::Ramp;}
            assert_eq!(s.map().dungeon().records(),expected);
        }
    }
}
#[test]
fn independent_raw_edge_ownership(){
    use crate::{Editor,canvas::View};
    use bdrpg::{spatial::{Cell,Elevation},dungeon::{NodeId,Dungeon,Edit,Finish}};
    let root=tempfile::tempdir().unwrap();
    let mut editor=crate::shortcuts::tests::editor(root.path());
    let cell=|x,h| Cell{x,z:1,level:Elevation::from_tenths(h).unwrap()};
    let map=Dungeon::default().edited(&[
        Edit::Paint(NodeId(72),cell(2,-50)),Edit::Paint(NodeId(17),cell(3,-49)),
        Edit::SetStart(Some(NodeId(17))) ]).unwrap();
    std::fs::create_dir(root.path().join("raw")).unwrap();
            editor.session=crate::authored_fixture::open(&root.path().join("raw"),&map);
    editor.session.elevation=cell(2,-50).level;
    editor.session.set_finish_only(true);
    editor.session.set_smooth_paint_default(true);
    editor.canvas.set_view(View::new(egui::vec2(3.,1.5),72.));
    let mut h=EditorInputHarness::new(editor);
    let w=h.window();
    h.step_at(0.2,vec![]);
    h.step_at(0.3,vec![]);
    let (frame,view)=h.world().resource::<Editor>().canvas.drawn.unwrap();
    let at=view.to_screen(frame,egui::pos2(2.92,1.5));
    h.step_at(0.4,vec![raw_move(w,at),raw_primary(w,true)]);
    assert!(h.world().resource::<Editor>().session.stroke().is_some());
    h.step_at(0.5,vec![raw_secondary(w,true),raw_primary(w,false),raw_secondary(w,false)]);
    let s=&h.world().resource::<Editor>().session;
    assert!(s.stroke().is_none());
    assert_eq!(s.map().dungeon().records(),map.records());
    assert_eq!(s.revision(),0);
    h.step_at(0.6,vec![]);
    h.step_at(0.7,vec![raw_move(w,at),raw_primary(w,true),raw_primary(w,false)]);
    let s=&h.world().resource::<Editor>().session;
    let mut expected=map.records();
    expected.finishes.push((NodeId(17),NodeId(72),Finish::Ramp));
    assert_eq!(s.map().dungeon().records(),expected);
    assert_eq!(s.revision(),1);
    println!("right cancels; fresh brush at signed half: {:?}",expected);
}
