    #[test]
    fn extra91_visibility_and_misses() {
        use egui::{Event,PointerButton::Primary};
        let root = find_fixture();
        let file = root.path().join("project.json");
        let before=std::fs::read(&file).unwrap();
        let light = |c:egui::Color32|{
            let f=|n:u8|{
                let v=f64::from(n)/255.;
                if v<=0.04045 {v/12.92} else {((v+0.055)/1.055).powf(2.4)}
            }; 0.2126*f(c.r())+0.7152*f(c.g())+0.0722*f(c.b())
        };
        for scale in [1.,1.5] {
            for theme in [egui::Theme::Dark,egui::Theme::Light] {
                for size in [egui::vec2(1280.,720.), egui::vec2(1366.,768.)] {
                    let mut h = workspace(Session::open(root.path(),None).unwrap(),scale);
                    h.ctx.set_theme(theme); h.set_size(size/scale); h.run();
                    h.get_by_label("Tile Space #2   (1, 0)").click();h.run();
                    let field=h.get_by_role(Role::TextInput).rect();
                    let title=h.get_by_label("Open map 1 · Archive").rect().center();
                    let check=|h:&Harness<'_,Editor>, expected:&str, focused:bool|{
                        let rect=h.get_by_role(Role::TextInput).rect();
                        assert_eq!(h.ctx.text_edit_focused(),focused);
                        let bg=h.ctx.global_style().visuals.text_edit_bg_color();
                        let (shape,clip)=h.output().shapes.iter().find_map(|s| match &s.shape {
                            egui::Shape::Text(t) if t.galley.text()==expected && rect.intersects(t.visual_bounding_rect()) => Some((t,s.clip_rect)), _=>None
                        }).unwrap_or_else(||panic!("no {expected:?} in {rect:?}"));
                        let mut ink=shape.override_text_color.unwrap_or_else(||shape.galley.job.sections[0].format.color);
                        if ink==egui::Color32::PLACEHOLDER {ink=shape.fallback_color;}
                        let (a,b)=(light(ink),light(bg));
                        let contrast=(a.max(b)+0.05)/(a.min(b)+0.05);
                        let bounds=shape.visual_bounding_rect();
                        println!("visual scale={scale} size={size:?} theme={theme:?} focused={focused} text={expected:?} bounds={bounds:?} clip={clip:?} field={rect:?} contrast={contrast:.3} ink={ink:?} bg={bg:?}");
                        assert!(!shape.galley.elided && clip.expand(1.).contains_rect(bounds) && rect.expand(1.).contains_rect(bounds));
                        assert!(contrast>=4.5);
                        assert_eq!(h.state().session.tool, Tool::Floor);
                        assert!(h.state().canvas.inspection.picking);
                        assert_eq!(current(h), Some(Target::Tile(NodeId(2))));
                        assert!(!h.state().session.unsaved());
                        assert_eq!(h.state().session.revision(),0);
                    };
                    check(&h,"Find by ID",false);
                    batch(&mut h, click_events(field.center(),Primary));
                    check(&h,"Find by ID",true);
                    batch(&mut h, [Event::Paste("#0012".into())]);
                    check(&h,"#0012",true);
                    assert_eq!(find(&h),"#0012");
                    assert!(listed(&h, "Tile Space #12   (3, 0)"));
                    assert!(!listed(&h, "Tile Space #21   (4, 0)"));
                    batch(&mut h, click_events(title,Primary));
                    check(&h,"#0012",false);
                    h.get_by_role_and_label(Role::Button,"×").click(); h.run();
                    assert_eq!(find(&h),"");
                    let pos=h.get_by_role(Role::TextInput).rect().center();
                    h.input_mut().events.extend(click_events(pos,Primary).into_iter().chain([Event::Paste("999".into())]));
                    h.step();
                    let immediately:Vec<String>=h.output().shapes.iter().filter_map(|s| match &s.shape{
                        egui::Shape::Text(t) if field.intersects(t.visual_bounding_rect()) => Some(t.galley.text().to_string()), _=>None
                    }).collect();
                    println!("immediate scale={scale} theme={theme:?} passes={} query={:?} glyphs={immediately:?} repaint={}",h.output().platform_output.num_completed_passes,find(&h),h.ctx.has_requested_repaint());
                    assert_eq!(find(&h),"999");
                    assert_eq!(immediately, ["999"]);
                    assert!(h.state().inventory.as_ref().unwrap().rows.is_empty());
                    h.run();
                    check(&h,"999", true);
                    assert!(shown(&h, "No object on this map has ID 999. Tile Space #2 stays selected but is hidden."));
                    batch(&mut h, click_events(title,Primary));
                    check(&h,"999",false);
                    assert_eq!(std::fs::read(&file).unwrap(),before);
                }
            }
        }
    }

    #[test]
    fn extra91_normal_editing_and_selection() {
        use egui::{Event,Key,Modifiers,PointerButton::Primary};
        let root = find_fixture();
        for scale in [1.,1.5] {
            let mut h=workspace(Session::open(root.path(), None).unwrap(),scale);
            h.get_by_label("Tile Space #2   (1, 0)").click();h.run();
            let field=h.get_by_role(Role::TextInput).rect();
            let c=field.center();
            let position=egui::pos2(field.left()+9.,c.y);
            batch(&mut h, click_events(c,Primary).into_iter().chain([Event::Paste("912".into())]));
            assert_eq!(find(&h),"912");
            let nav=|key|[true,false].map(|pressed|Event::Key{key,physical_key:Some(key),pressed,repeat:false,modifiers:Modifiers::NONE});
            batch(&mut h, nav(Key::Home).into_iter().chain(nav(Key::ArrowRight)).chain(nav(Key::Backspace)));
            assert_eq!(find(&h),"12");
            assert!(listed(&h,"Tile Space #12   (3, 0)"));
            batch(&mut h, nav(Key::End).into_iter().chain(nav(Key::ArrowLeft)).chain(key_events(Key::Num8,"8")));
            assert_eq!(find(&h),"182");
            for i in [0,1] {
                let t=h.ctx.input(|i|i.time)+1.;
                h.input_mut().time=Some(t);
                h.input_mut().events.extend(click_events(position,Primary));
                h.step();
                h.input_mut().time=Some(t+0.120);
                h.input_mut().events.extend(click_events(position,Primary));
                if i==0 {h.input_mut().events.extend(key_events(Key::Num2,"2"));}
                h.step();
                if i==1 {batch(&mut h,key_events(Key::Num8,"8"));}
                assert_eq!(find(&h), if i==0 {"2"} else {"8"},"{scale} {i}");
            }
            let q=find(&h);
            assert_eq!(current(&h),Some(Target::Tile(NodeId(2))));
            assert!(h.state().canvas.inspection.picking);
            assert_eq!(h.state().session.revision(),0);
            println!("natural scale={scale}: 912 -> 12 -> 182 -> 2 -> {q} after Home/Right/Backspace, End/Left/8, same-batch double-click and later typing");
        }
    }

    #[test]
    fn extra91_fractional_controls() {
        use egui::{Event,PointerButton::Primary};
        for scale in [1.,1.5] {
            let root = tempfile::tempdir().unwrap();
            let mut session = Session::create(root.path()).unwrap();
            for (z,ticks) in [(0,0),(-1,6),(-2,12)] {
                session.elevation=Elevation::from_tenths(ticks).unwrap();
                session.begin_stroke((0.5,z as f32+0.5));
                assert!(session.finish_stroke().unwrap());
            }
            session.set_smooth_uphill(NodeId(2),true).unwrap();
            let before=session.revision();
            let mut h=workspace(session,scale);
            h.get_by_label("Tile Space #2   (0, -1)").click();h.run();
            let field=h.get_by_role(Role::TextInput).rect().center();
            batch(&mut h,click_events(field,Primary).into_iter().chain([Event::Paste("#02".into())]));
            assert_eq!(find(&h),"#02");
            assert!(listed(&h,"Tile Space #2   (0, -1)"));
            assert!(shown(&h,"Elev. 0.6 · 1 of 1 Tile Space"));
            assert!(shown(&h,"Ramp North to #3"));
            h.get_by_value("Cell (0, -1)\nElevation 0.6 · 0.15 m");
            assert_eq!(h.state().session.elevation.tenths(),12);
            assert_eq!(h.state().session.revision(),before);
            assert_eq!(current(&h),Some(Target::Tile(NodeId(2))));
            assert_eq!(h.state().session.map().dungeon().smooth_uphill_tiles().collect::<Vec<_>>(),[NodeId(2)]);
            println!("graded scale={scale}: #02->#2 @0.6, Smooth uphill to #3, brush=1.2, rev={before}");
        }
    }
