#[test]
fn adapter() {
    for scale in [1.0,1.5] {
        for split in [false,true] {
            for seq in ["U T","T U","U Enter","Enter T","U Enter T","A 6 Enter T","U T Enter","U T T","A 6 T T","A x T T","Sp T","T Sp","U Sp T","A 6 Sp T","A Sp T","A Sp ST","A Sp U T"] {
                for version in ["workspace","e","d","base"] {
                    let root=tempfile::tempdir().unwrap();
                    let mut h=Harness::builder().with_size(vec2(1366.,768.)/scale)
                        .with_pixels_per_point(scale).build_ui_state(
                        move |ui, editor:&mut Editor| {
                            crate::shortcuts::route(ui.ctx(),editor);
                            if version=="workspace" {show(ui,editor);return;}
                            ui.horizontal(|ui|{
                                let session=&mut editor.session;
                                ui.label("Elevation");
                                match version {
                                    "base"=>{
                                        let mut level=session.elevation.whole_level().unwrap();
                                        let field=ui.add(egui::DragValue::new(&mut level).range(EDITABLE_ELEVATIONS).clamp_existing_to_range(false));
                                        if field.changed(){level=level.clamp(*EDITABLE_ELEVATIONS.start(),*EDITABLE_ELEVATIONS.end());}
                                        session.elevation=Elevation::from_level(level);
                                    }
                                    "d"=>{super::r1d::field(ui,&mut session.elevation,&mut editor.message,false);}
                                    "e"=>{super::elevation::field(ui,&mut session.elevation,&mut editor.message,false);}
                                    _=>unreachable!()
                                }
                                ui.separator();
                                let mut exterior=session.map().dungeon().exterior_walls();
                                if ui.checkbox(&mut exterior,"Exterior walls").changed() {session.set_exterior_walls(exterior).unwrap();}
                            });
                        },crate::shortcuts::tests::editor(root.path())
                    );
                    h.run();
                    h.get_by_role(Role::SpinButton).click();h.run();
                    h.input_mut().events.extend(crate::input::raw_keys("3"));
                    h.run();
                    assert_eq!(shown(&h),"3");
                    assert!(h.get_by_role(Role::SpinButton).is_focused());
                    let was=h.state().session.map().dungeon().exterior_walls();
                    let batch=crate::input::raw_keys(seq);
                    if scale==1. && version=="workspace" && !split {println!("PACKET [{seq}] {batch:?}");}
                    if split {
                        for token in seq.split_whitespace(){
                            h.input_mut().events.extend(crate::input::raw_keys(token));h.run();
                        }
                    } else {
                        h.input_mut().events.extend(batch);h.run();
                    }
                    let session=&h.state().session;
                    let walls=session.map().dungeon().exterior_walls();
                    assert!(session.map().dungeon().floors().is_empty());
                    let height=session.elevation.tenths();
                    let rev=session.revision();
                    let focus=h.get_by_label("Exterior walls").is_focused();
                    let edit=h.get_by_role(Role::SpinButton).is_focused();
                    let changed=was!=walls;
                    println!("ADAPTER {scale} {version} split={split} [{seq}] height={height} edit={edit} checkbox={focus} changed={changed} rev={rev}");
                    if changed {
                        let s=&mut h.state_mut().session;
                        assert!(s.undo());assert_eq!(s.map().dungeon().exterior_walls(),was);
                        assert!(s.redo());assert_eq!(s.map().dungeon().exterior_walls(),walls);
                    }
                }
            }
        }
    }
}
