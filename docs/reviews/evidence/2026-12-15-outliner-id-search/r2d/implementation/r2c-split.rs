
    mod probe91 {
        use super::*;
        use egui::{Event, Key, Modifiers as Mods, PointerButton};
        mod archive {
            include!(concat!(env!("CARGO_MANIFEST_DIR"),"/../../fixtures/door_and_shortcut.rs"));
        }

        fn fixture(map: Dungeon) -> tempfile::TempDir {
            let root = tempfile::tempdir().unwrap();
            let mut project = Project::default();
            project.add_map("Archive".into(), map).unwrap();
            project.save(root.path()).unwrap();
            root
        }

        fn focus_click(pos: egui::Pos2) -> Vec<Event> {
            let button = |pressed| Event::PointerButton {
                pos, button: PointerButton::Primary, pressed, modifiers: Mods::NONE
            };
            vec![Event::PointerMoved(pos), button(true), button(false)]
        }

        fn press(events: &mut Vec<Event>, key: Key, text: &str, modifiers: Mods) {
            if !text.is_empty() { events.push(Event::Text(text.to_string())); }
            for pressed in [true, false] {
                events.push(Event::Key {
                    key, physical_key: Some(key), pressed, modifiers, repeat:false
                });
            }
        }

        fn batch(h: &mut Harness<'_, Editor>, events: Vec<Event>) {
            // h.event() gives each message its own frame. Match native RawInput.
            h.input_mut().events.extend(events);
            h.run();
        }

        #[test]
        fn click_and_key() {
            let root = fixture(archive::map());
            let before = std::fs::read(root.path().join("project.json")).unwrap();
            let keys = tempfile::tempdir().unwrap();
            let path = keys.path().join("bindings.txt");
            std::fs::write(&path, "Wall=1\n").unwrap();
            let mut failures = vec![];
            for scale in [1., 1.5] {
                for (key, text, rebind) in [(Key::W, "w", false), (Key::Num1, "1", false), (Key::Num1,"1",true)] {
                    for same in [false,true] {
                        let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                        if rebind {
                            let keymap = Keymap::from_path(Ok(path.clone()),root.path());
                            assert_eq!(keymap.hint(crate::shortcuts::Action::Brush(Tool::Wall)), "1");
                            h.state_mut().keymap = keymap;
                            h.run();
                        }
                        let tile = Target::Tile(NodeId(2));
                        let point = h.get_by_label("Tile Space #2   (1, 1)").rect().center();
                        batch(&mut h,focus_click(point));
                        assert_eq!(current(&h), Some(tile));
                        let pos = h.get_by_role(Role::TextInput).rect().center();
                        batch(&mut h, vec![Event::PointerMoved(pos)]);
                        let tool = h.state().session.tool;
                        assert!(h.state().canvas.inspection.picking);
                        let mut events = focus_click(pos);
                        if !same { batch(&mut h, std::mem::take(&mut events)); }
                        let pre = h.ctx.egui_wants_keyboard_input();
                        press(&mut events,key,text,Mods::NONE);
                        batch(&mut h,events);
                        let s = h.state();
                        let query = find(&h);
                        let post = h.ctx.text_edit_focused();
                        let picked = s.canvas.inspection.picking;
                        println!("scale={scale} key={key:?} wall_on_1={rebind} same_pass={same} pre={pre} post={post} text={query:?} tool={tool:?}->{:?} inspect={picked} revision={} selected={:?}", s.session.tool, s.session.revision(), current(&h));
                        assert_eq!(current(&h), Some(tile));
                        assert_eq!(s.session.revision(), 0);
                        assert!(!s.session.unsaved() && !s.canvas.palette_open());
                        if !same { assert_eq!(query,text); }
                        if !picked || s.session.tool != tool { failures.push((scale,key,rebind,same)); }
                    }
                }
            }
            assert_eq!(std::fs::read(root.path().join("project.json")).unwrap(),before);
            assert!(failures.is_empty(),"shortcut escaped Find by ID: {failures:?}");
        }

        #[test]
        fn established_focus_and_own_id() {
            let root = fixture(archive::map());
            for scale in [1.,1.5] {
                let mut h = workspace(Session::open(root.path(), None).unwrap(), scale);
                let tile = Target::Tile(NodeId(2));
                h.get_by_label("Tile Space #2   (1, 1)").click();
                h.run();
                let point = h.get_by_role(Role::TextInput).rect().center();
                batch(&mut h,focus_click(point));
                let tool = h.state().session.tool;
                let mut keys = Vec::new();
                press(&mut keys,Key::Num3,"#",Mods::SHIFT);
                press(&mut keys,Key::Num0,"0",Mods::NONE);
                press(&mut keys,Key::Num1,"1",Mods::NONE);
                batch(&mut h,keys);
                let rows_now = |h:&Harness<'_,Editor>| h.state().inventory.as_ref().unwrap().rows.iter().filter_map(|row| match row {Row::Item(t)=>Some(*t),_=>None}).collect::<Vec<_>>();
                assert_eq!(find(&h),"#01");
                assert_eq!(rows_now(&h), [Target::Tile(NodeId(1)), Target::Boundary(Cell::new(0,1,0).edge(Side::East), BoundaryId(1)), Target::Link(TransitionId(1)), Target::Start(NodeId(1))]);
                assert!(shown(&h,"4 rows have ID 1. Tile Space #2 stays selected but is hidden."));
                let mut keys = vec![];
                for (key,text) in [(Key::F,"f"),(Key::W,"w"),(Key::P,"p")] {
                    press(&mut keys,key,text,Mods::NONE);
                }
                batch(&mut h,keys);
                assert_eq!(find(&h),"#01fwp");
                assert!(rows_now(&h).is_empty());
                let mut keys = vec![];
                press(&mut keys,Key::A,"ą",Mods::CTRL | Mods::ALT | Mods::COMMAND);
                press(&mut keys,Key::U,"ü",Mods::CTRL | Mods::ALT | Mods::COMMAND);
                press(&mut keys,Key::ArrowLeft,"",Mods::NONE);
                press(&mut keys,Key::ArrowRight,"",Mods::NONE);
                batch(&mut h,keys);
                assert_eq!(find(&h),"#01fwpąü");
                assert!(h.ctx.text_edit_focused());
                let mut keys=vec![];
                press(&mut keys,Key::A,"",Mods::CTRL | Mods::COMMAND);
                keys.push(Event::Paste("18446744073709551616".into()));
                batch(&mut h,keys);
                assert!(shown(&h,"No object on this map has ID 18446744073709551616. Tile Space #2 stays selected but is hidden."));
                assert_eq!(current(&h),Some(tile));
                assert!(h.state().canvas.inspection.picking);
                assert_eq!(h.state().session.tool,tool);
                assert!(!h.state().canvas.palette_open() && !h.state().session.unsaved());
                assert_eq!(h.state().session.revision(),0);
                let clear = h.get_by_role_and_label(Role::Button, "×").rect().center();
                batch(&mut h,focus_click(clear));
                assert_eq!(find(&h),"");
                assert!(!h.ctx.text_edit_focused());
                let mut keys=vec![];
                press(&mut keys,Key::W,"w",Mods::NONE);
                batch(&mut h,keys);
                assert_eq!(h.state().session.tool,Tool::Wall);
                assert_eq!(current(&h),Some(tile));
                assert_eq!(h.state().session.revision(),0);
                println!("scale={scale}: #01 with four namespaces / fwp / AltGr / arrows / overflow / clear / genuine post-focus Wall all matched");
            }
        }

        #[test]
        fn dense_and_exact() {
            let mut edits: Vec<_> = (0..16_384)
                .map(|i| Edit::Paint(NodeId(i as u64 + 1), Cell::new(i % 128, i / 128, 0)))
                .collect();
            edits.push(Edit::SetStart(Some(NodeId(16384))));
            let map = Dungeon::default().edited(&edits).unwrap();
            let mut sample = Vec::new();
            for n in [16, 163, 1638, 16384, 16385, 0, u64::MAX] {
                let now = std::time::Instant::now();
                let filtered = rows(&map,Filter::Id(n));
                sample.push((n,filtered.len(),filtered.capacity(),now.elapsed().as_micros()));
                let got = filtered.iter().filter_map(|row| match row {Row::Item(t)=>Some(*t), _=>None}).collect::<Vec<_>>();
                match n {
                    16384 => assert_eq!(got,[Target::Tile(NodeId(n)),Target::Start(NodeId(n))]),
                    1..=16383 => assert_eq!(got,[Target::Tile(NodeId(n))]),
                    _ => assert!(got.is_empty()),
                }
            }
            println!("128² (id,len,capacity,µs; diagnostic only): {sample:?}; row_bytes={}",std::mem::size_of::<Row>());
            let root = fixture(map);
            let mut h = workspace(Session::open(root.path(),None).unwrap(),1.5);
            h.set_size(egui::vec2(1280.,720.) / 1.5);
            h.run();
            h.get_by_role(Role::TextInput).click();
            h.run();
            batch(&mut h,vec![Event::Paste("16384".into())]);
            let title = "Tile Space #16384   (127, 127)";
            assert!(listed(&h,title) && listed(&h,"Start · Tile Space #16384"));
            h.get_by_role_and_label(Role::Button,title).click();
            h.run();
            assert_eq!(current(&h),Some(Target::Tile(NodeId(16384))));
            h.get_by_role_and_label(Role::Button, "×").click();
            h.run();
            let r = h.get_by_role_and_label(Role::Button,title).rect();
            assert!(r.top() > h.get_by_role(Role::TextInput).rect().bottom() && r.bottom() < h.get_by_label("Brushes").rect().top());
            assert_eq!(current(&h),Some(Target::Tile(NodeId(16384))));
            h.get_by_label("Frame selection").click();
            h.run();
            assert_eq!(h.state().canvas.drawn.unwrap().1.center,egui::vec2(127.5,127.5));
            assert_eq!(h.state().session.revision(),0);
        }

        fn digits() -> Dungeon {
            let mut edits: Vec<_> = (0..50)
                .map(|i| Edit::Paint(NodeId(i as u64 + 1), Cell::new(i % 10, i / 10, 0)))
                .collect();
            edits.push(Edit::SetStart(Some(NodeId(1))));
            Dungeon::default().edited(&edits).unwrap()
        }

        fn typed(h: &mut Harness<'_, Editor>, mut events: Vec<Event>, key: Key, text: &str) {
            press(&mut events,key,text,Mods::NONE);
            batch(h,events);
        }

        fn exact(h:&Harness<'_,Editor>)->Vec<Target> {
            h.state().inventory.as_ref().unwrap().rows.iter().filter_map(|row| match row {Row::Item(t)=>Some(*t),_=>None}).collect::<Vec<_>>()
        }

        #[test]
        fn probe_r2b_two_digits() {
            let root = fixture(digits());
            let before = std::fs::read(root.path().join("project.json")).unwrap();
            let keys = tempfile::tempdir().unwrap();
            let path = keys.path().join("bindings.txt");
            std::fs::write(&path, "Wall=1\n").unwrap();
            let mut wrong = vec![];
            for scale in [1.,1.5] {
                for (same,held,rebind) in [(false,false,false),(false,false,true),(true,false,false),(true,false,true),(true,true,false),(true,true,true)] {
                    let mut h = workspace(Session::open(root.path(),None).unwrap(),scale);
                    if rebind {
                        h.state_mut().keymap = Keymap::from_path(Ok(path.clone()),root.path());
                        assert_eq!(h.state().keymap.hint(crate::shortcuts::Action::Brush(Tool::Wall)), "1");
                        h.run();
                    }
                    h.get_by_label("Tile Space #2   (1, 0)").click();
                    h.run();
                    let pos = h.get_by_role(Role::TextInput).rect().center();
                    batch(&mut h,vec![Event::PointerMoved(pos)]);
                    assert!(!h.ctx.egui_wants_keyboard_input());
                    let mut events = focus_click(pos);
                    let up = if held { events.pop() } else {None};
                    if !same {batch(&mut h,std::mem::take(&mut events));}
                    typed(&mut h,events,Key::Num1,"1");
                    let first = find(&h);
                    assert!(h.ctx.text_edit_focused());
                    if let Some(up) = up {batch(&mut h,vec![up]);}
                    typed(&mut h,vec![],Key::Num2,"2");
                    let final_query=find(&h);
                    let items=exact(&h);
                    println!("scale={scale} same={same} held={held} wall_on_1={rebind} first={first:?} next={final_query:?} rows={items:?} tool={:?} inspect={} selected={:?} revision={}",h.state().session.tool,h.state().canvas.inspection.picking,current(&h),h.state().session.revision());
                    assert_eq!(current(&h),Some(Target::Tile(NodeId(2))));
                    assert_eq!(h.state().session.revision(),0);
                    assert!(!h.state().session.unsaved() && !h.state().canvas.palette_open());
                    if first != "1" || final_query!="12" || items != [Target::Tile(NodeId(12))] || !h.state().canvas.inspection.picking || h.state().session.tool!=Tool::Floor {
                        wrong.push((scale,same,held,rebind,first,final_query));
                    }
                }
            }
            assert_eq!(std::fs::read(root.path().join("project.json")).unwrap(),before);
            assert!(wrong.is_empty(),"typed 1 then 2 should select only 12 in the list, got {wrong:?}");
        }

        #[test]
        fn probe_r2b_boundaries() {
            let root=fixture(archive::map());
            for scale in [1.,1.5] {
                for case in ["nohover","top","bottom","left","right","up1px","down1px","caption","trailinghover","shift","double","menu","secondary","maplist","refocus","keyup","samepaste","established"] {
                    let mut h=workspace(Session::open(root.path(),None).unwrap(),scale);
                    h.set_size(egui::vec2(1280.,720.)/scale);
                    h.run();
                    let r=h.get_by_role(Role::TextInput).rect();
                    let c=r.center();
                    let label=h.get_by_label("Open map 1 · Archive").rect().center();
                    let offset=0.8/scale;
                    if case=="menu" {h.get_by_label("Tile Space #2   (1, 1)").click_secondary();h.run(); assert!(egui::Popup::is_any_open(&h.ctx));}
                    if case=="refocus" || case=="established" {batch(&mut h,focus_click(c));typed(&mut h,vec![],Key::Num2,"2");}
                    if case=="refocus" {batch(&mut h,focus_click(label));}
                    if case=="maplist" {h.get_by_label("Map List").click();h.run();}
                    let before=h.ctx.egui_wants_keyboard_input();
                    let mut es=match case {
                        "top" => focus_click(r.center_top()+egui::vec2(0.,offset)),
                        "bottom" => focus_click(r.center_bottom()-egui::vec2(0.,offset)),
                        "left" => focus_click(r.left_center()+egui::vec2(offset,0.)),
                        "right" => focus_click(r.right_center()-egui::vec2(offset,0.)),
                        "up1px" => focus_click(r.center_top()-egui::vec2(0.,offset)),
                        "down1px" => focus_click(r.center_bottom()+egui::vec2(0.,offset)),
                        "caption" => focus_click(label),
                        "trailinghover" => focus_click(c).into_iter().chain([Event::PointerMoved(label)]).collect(),
                        "double" => focus_click(c).into_iter().chain(focus_click(c)).collect(),
                        "secondary" => focus_click(c).into_iter().map(|mut e| { if let Event::PointerButton{button,..}=&mut e{*button=PointerButton::Secondary;}e}).collect(),
                        "keyup" => std::iter::once(Event::Key{key:Key::Num2,physical_key:None,modifiers:Mods::NONE,repeat:false,pressed:false}).chain(focus_click(c)).collect(),
                        "established" => vec![],
                        _ => focus_click(c)
                    };
                    if case=="shift" {press(&mut es,Key::Num3,"#",Mods::SHIFT);}
                    else if case=="samepaste" {es.push(Event::Paste("#01".into()));}
                    else {press(&mut es,Key::W,"w",Mods::NONE);}
                    batch(&mut h,es);
                    let text=h.state().inventory.as_ref().map(|inventory| inventory.query.clone());
                    let tool=h.state().session.tool;
                    let focus=h.ctx.text_edit_focused();
                    let picking=h.state().canvas.inspection.picking;
                    println!("scale={scale} case={case} pre_focus={before} post_focus={focus} text={text:?} tool={tool:?} inspect={picking} rev={}",h.state().session.revision());
                    assert_eq!(h.state().session.revision(),0);
                    if matches!(case,"nohover"|"top"|"bottom"|"left"|"right"|"keyup"|"samepaste"|"established") {
                        assert!(focus && picking && tool==Tool::Floor,"{case}");
                        assert_eq!(text.as_deref(), Some(match case {"samepaste"=>"#01","established"=>"2w",_=>"w"}));
                    } else if matches!(case,"secondary"|"caption"|"maplist") {
                        assert_eq!(tool,Tool::Wall);
                    }
                }
            }
        }

        #[test]
        fn probe_r2b_long_and_stacked() {
            let root=fixture(stacked());
            for scale in [1.,1.5] {
                let mut h=workspace(Session::open(root.path(),None).unwrap(),scale);
                h.get_by_label("Tile Space #2   (6, -4)").click();
                h.run();
                for (q,count) in [("##8",0),("１８",0),(" # 08 ",2),("0000000000000000000000089",0),("18446744073709551615",0),("18446744073709551616",0),("3",1),("7",1),("8",2),("2",1),("5",1),("91",2),("4",0)] {
                    h.get_by_role(Role::TextInput).click();
                    h.run();
                    batch(&mut h, vec![Event::Paste(q.into())]);
                    let got=exact(&h);
                    let shown=find(&h);
                    println!("scale={scale} paste={q:?} field={shown:?} rows={got:?}");
                    if q.len() <= 24 {
                        assert_eq!(got.len(),count);
                        assert_eq!(shown,q);
                    }
                    match q {
                        "3"=>assert_eq!(got,[Target::Link(TransitionId(3))]),
                        "2"=>assert_eq!(got,[Target::Tile(NodeId(2))]),
                        "5"=>assert_eq!(got,[Target::Link(TransitionId(5))]),
                        "8"=>assert_eq!(got,[Target::Tile(NodeId(8)),Target::Boundary(Cell::new(5,-4,-2).edge(Side::North),BoundaryId(8))]),
                        "7"=>assert_eq!(got,[Target::Boundary(Cell::new(6,-4,-2).edge(Side::West),BoundaryId(7))]),
                        _=>()
                    }
                    assert_eq!(current(&h),Some(Target::Tile(NodeId(2))));
                    assert_eq!(h.state().session.revision(),0);
                    h.get_by_role_and_label(Role::Button,"×").click();
                    h.run();
                    assert_eq!(find(&h),"");
                }
            }
        }

        #[test]
        fn probe_r2b_hints() {
            let root=fixture(archive::map());
            for scale in [1.,1.5] {
                for theme in [egui::Theme::Dark,egui::Theme::Light] {
                    let mut h=workspace(Session::open(root.path(),None).unwrap(),scale);
                    h.ctx.set_theme(theme);
                    h.set_size(egui::vec2(1280.,720.)/scale);
                    h.run();
                    let left=egui::containers::panel::PanelState::load(&h.ctx, "left".into()).unwrap().outer_rect;
                    let start=left.right_center();
                    let end=start-egui::vec2(60.,0.);
                    h.hover_at(start); h.drag_at(start); h.hover_at(end); h.drop_at(end); h.run();
                    let r=h.get_by_role(Role::TextInput).rect();
                    let bg=h.ctx.global_style().visuals.text_edit_bg_color();
                    let normal=h.ctx.global_style().visuals.text_color();
                    let (shape,clip)=h.output().shapes.iter().find_map(|sh| match &sh.shape {
                        egui::Shape::Text(t) if t.galley.text()=="Find by ID" => Some((t,sh.clip_rect)), _=>None
                    }).unwrap();
                    let mut ink=shape.override_text_color.unwrap_or_else(||shape.galley.job.sections[0].format.color);
                    if ink==egui::Color32::PLACEHOLDER {ink=shape.fallback_color;}
                    let bounds=shape.visual_bounding_rect();
                    let light=|c:egui::Color32| {let f=|n:u8|{let x=f64::from(n)/255.;if x<=0.04045{x/12.92}else{((x+0.055)/1.055).powf(2.4)}};0.2126*f(c.r())+0.7152*f(c.g())+0.0722*f(c.b())};
                    let (a,b)=(light(ink),light(bg));
                    let contrast=(a.max(b)+0.05)/(a.min(b)+0.05);
                    println!("scale={scale} theme={theme:?} field={r:?} hint={bounds:?} clip={clip:?} ink={ink:?} normal={normal:?} bg={bg:?} contrast={contrast:.3}");
                    assert!(clip.expand(1.).contains_rect(bounds) && !shape.galley.elided);
                    assert_eq!(ink,normal);
                    assert!(contrast>=4.5);
                    typed(&mut h,focus_click(r.center()),Key::W,"w");
                    assert_eq!(find(&h),"w");
                    assert_eq!(h.state().session.tool,Tool::Floor);
                }
            }
        }

        #[test]
        fn probe_r2b_menu_and_doubleclick() {
            let root=fixture(archive::map());
            let mut failures=vec![];
            for scale in [1.,1.5] {
                for menu in [false,true] {
                    for same in [false,true] {
                        let mut h=workspace(Session::open(root.path(),None).unwrap(),scale);
                        let row="Tile Space #2   (1, 1)";
                        if menu {h.get_by_label(row).click_secondary();} else {h.get_by_label(row).click();}
                        h.run();
                        assert_eq!(egui::Popup::is_any_open(&h.ctx),menu);
                        let field=h.get_by_role(Role::TextInput).rect();
                        let menu_row=h.get_all_by_label("Frame selection").find(|button|button.rect().left()<220.).map(|b|b.rect());
                        if menu {assert!(menu_row.unwrap().top()>field.bottom()+10.);}
                        let mut es=focus_click(field.center());
                        if !menu {es.extend(focus_click(field.center()));}
                        assert!(!h.ctx.egui_wants_keyboard_input());
                        if !same {batch(&mut h,std::mem::take(&mut es));}
                        typed(&mut h,es,Key::W,"w");
                        let focus=h.ctx.text_edit_focused(); let text=find(&h); let tool=h.state().session.tool; let picking=h.state().canvas.inspection.picking;
                        println!("scale={scale} menu={menu} same={same} field={field:?} menu_row={menu_row:?} post_focus={focus} text={text:?} tool={tool:?} inspect={picking} rev={}",h.state().session.revision());
                        assert_eq!(current(&h),Some(Target::Tile(NodeId(2))));
                        assert_eq!(h.state().session.revision(),0);
                        assert!(focus);
                        if text!="w" || tool!=Tool::Floor || !picking {failures.push((scale,menu,same));}
                    }
                }
            }
            assert!(failures.is_empty(),"{failures:?}");
        }

        fn step(h:&mut Harness<'_,Editor>, events:Vec<Event>) {
            h.input_mut().events.extend(events);
            h.step();
        }
        #[test]
        fn r2c_split() {
            let root=fixture(digits());
            let saved=std::fs::read(root.path().join("project.json")).unwrap();
            let mut wrong=vec![];
            for scale in [1.,1.5] {
                for case in ["normal","split","split-held","repeat","click-only","two-frames","held","pressed-a","moved-out","prior"] {
                    let mut h=workspace(Session::open(root.path(),None).unwrap(),scale);
                    let caption=h.get_by_label("Open map 1 · Archive").rect().center();
                    h.get_by_label("Tile Space #2   (1, 0)").click();
                    h.run();
                    let field=h.get_by_role(Role::TextInput).rect();
                    let c=field.center();
                    batch(&mut h,vec![Event::PointerMoved(c)]);
                    let down=focus_click(c)[1].clone();
                    let up=focus_click(c)[2].clone();
                    let mut a=vec![down.clone()];
                    let mut b=vec![up.clone(),down.clone(),up.clone()];
                    let mut d=vec![];
                    let mut earlier=vec![];
                    match case {
                        "normal"=>{a.push(up.clone());b.remove(0);}
                        "split"=>{}
                        "split-held"=>{d.push(b.pop().unwrap());}
                        "repeat"=>{b.insert(1,Event::PointerMoved(c));}
                        "click-only"=>{a.clear(); b.remove(0);}
                        "two-frames"=>{a.clear(); b.insert(0,down.clone());}
                        "held"=>{b=vec![up.clone()];}
                        "pressed-a"=>{press(&mut a,Key::Num1,"1",Mods::NONE);b=vec![up.clone()];}
                        "moved-out"=>{a.clear();b=focus_click(c);b.push(Event::PointerMoved(caption));}
                        "prior"=>{a.clear(); earlier.push(Event::PointerMoved(c));press(&mut earlier,Key::W,"w",Mods::NONE);earlier.extend(focus_click(c));b=earlier;}
                        _=>unreachable!()
                    }
                    let t=h.ctx.input(|i|i.time)+1.;
                    h.input_mut().time=Some(t);
                    step(&mut h,a);
                    let focus_a=h.ctx.text_edit_focused();
                    if !matches!(case,"pressed-a"|"moved-out"|"prior") {
                        b.push(Event::Text("1".into()));
                        b.push(Event::Key{key:Key::Num1,pressed:true,physical_key:Some(Key::Num1),repeat:false,modifiers:Mods::NONE});
                        d.push(Event::Key{key:Key::Num1,pressed:false,physical_key:Some(Key::Num1),repeat:false,modifiers:Mods::NONE});
                    }
                    if case=="moved-out" {press(&mut b,Key::W,"w",Mods::NONE);}
                    h.input_mut().time=Some(t+0.115);
                    step(&mut h,b);
                    let focus_b=h.ctx.text_edit_focused();
                    let after_b=h.state().inventory.as_ref().unwrap().query.clone();
                    h.input_mut().time=Some(t+0.190);
                    step(&mut h,d);
                    let first=h.state().inventory.as_ref().unwrap().query.clone();
                    let mut last=vec![];
                    if !matches!(case,"moved-out"|"prior") {press(&mut last,Key::Num2,"2",Mods::NONE);}
                    h.input_mut().time=Some(t+0.310);
                    batch(&mut h,last);
                    let query=find(&h); let result=exact(&h);
                    let tool=h.state().session.tool;
                    let inspect=h.state().canvas.inspection.picking;
                    println!("scale={scale} stock {case}: focus={focus_a}->{focus_b} B={after_b:?} first={first:?} final={query:?} match={:?} tool={tool:?} inspect={inspect} rev={}",if result.len()==1 {result.first()}else{None},h.state().session.revision());
                    if matches!(case,"moved-out"|"prior") {assert_eq!(tool,Tool::Wall);}
                    else {
                        assert_eq!(tool,Tool::Floor);
                        assert!(inspect);
                        if first!="1" || query!="12" || result!=[Target::Tile(NodeId(12))] {wrong.push((scale,case,first,query));}
                    }
                    assert_eq!(h.state().session.revision(),0);
                    assert!(!h.state().session.unsaved());
                    assert_eq!(current(&h),Some(Target::Tile(NodeId(2))));
                }
            }
            assert_eq!(std::fs::read(root.path().join("project.json")).unwrap(),saved);
            assert!(wrong.is_empty(),"cases for review: {wrong:?}");
        }

        #[test]
        fn r2c_previous_search() {
            let root=tempfile::tempdir().unwrap();
            let mut p=Project::default(); p.add_map("Archive".into(),digits()).unwrap(); p.add_map("Garden".into(),digits()).unwrap(); p.save(root.path()).unwrap();
            for scale in [1.,1.5] {
                for change in ["map","leave","clear","unfocus"] {
                    let mut h=workspace(Session::open(root.path(),None).unwrap(),scale);
                    h.state_mut().open_from_list(MapId(2));
                    h.state_mut().open_from_list(MapId(1));
                    h.run();
                    let c=h.get_by_role(Role::TextInput).rect().center();
                    batch(&mut h,focus_click(c));
                    typed(&mut h,vec![],Key::Num1,"1");
                    typed(&mut h,vec![],Key::Num2,"2");
                    for _ in 0..8 {step(&mut h,vec![]);}
                    assert_eq!(find(&h),"12");
                    match change {
                        "map"=>{h.get_by_label("2 · Garden").click();h.run();assert_eq!(h.state().session.map_id(),MapId(2));}
                        "leave"=>{h.get_by_label("Map List").click();h.run();h.get_by_label("Outliner").click();h.run();}
                        "clear"=>{h.get_all_by_role_and_label(Role::Button,"×").find(|r|r.rect().center().x<230.).unwrap().click();h.run();}
                        _=>{h.get_by_label("Open map 1 · Archive").click();h.run();}
                    }
                    let initial=find(&h);
                    assert_eq!(initial, if change=="unfocus" {"12"} else {""});
                    batch(&mut h,focus_click(c));
                    assert!(h.ctx.text_edit_focused());
                    let mut undo=Vec::new();press(&mut undo,Key::Z,"",Mods::CTRL|Mods::COMMAND);
                    batch(&mut h,undo);
                    println!("scale={scale} change={change} initial={initial:?} focused text undo={:?}",find(&h));
                    assert_eq!(h.state().session.revision(),0);
                }
            }
        }
}
