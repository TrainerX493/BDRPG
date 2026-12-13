// R = right, J = rebound Palette, - = initially closed. E/W/F = Erase/Wall/Floor;
// 0/1 = occupied tiles, m = top of map, t = Exterior walls, d = Erase in Brushes;
// [] = primary, {} = secondary, +/- = focus, ~ = Esc, k/l = Undo/Redo, . = idle.
// A=Edit, U=Undo, V=Redo. opens=c when palette is open; menu=M when egui also has a popup.
// Spaces separate updates (50ms). Each case has a new app and a saved map with both history directions.
let mut failed = Vec::new();
let mut ran = 0;
for scale in [1.0_f32,1.5] {
    for opener in ["R","J","-"] {
        let cases:&[(&str,&str,u64)]=if opener!="-" { &[
    ("m[]U","Floor",2), ("m[]V","Floor",2), ("A[] . U[]","Floor",2),
    ("A[] . A[] . U[]","Floor",1), ("A[] . A[] . V[]","Floor",3)
        ] } else { &[
    ("A[] . 0 . j . m[]U","Floor",2), ("A[] . 0 . j . m[]V","Floor",2),
    ("A[] . 0 . j . m[] U","Floor",2), ("A[] . 0 . j . m[] V","Floor",2),
    ("A[] . 0 . j . m[ ]U","Floor",2), ("A[] . 0 . j . m[ ]V","Floor",2),
    ("A[] . 0 . j . t[]U","Floor",2), ("A[] . 0 . j . t[]V","Floor",2),
    ("A[] . 0 . j . U[ ]","Floor",2), ("A[] . 0 . j . V[ ]","Floor",2),
    ("A[] . 0{ } . m[]U","Floor",2), ("A[] . 0{ } . m[]V","Floor",2),
    ("A[] . 0 . j . ~ U[]","Floor",2), ("A[] . 0 . j . ~ V[]","Floor",2),
    ("A[] . U[]","Floor",1), ("A[] . V[]","Floor",3),
    ("0{ ~ }{ 1 0}","Floor",2), ("0{ -+ }{ 1 0}","Floor",2),
    ("0{ ~ } { 1 0}","Floor",2), ("0{ -+ } { 1 0}","Floor",2),
    ("0{ ~ } { }","open",2), ("0{ -+ } { }","open",2)
        ] };
        for &(stream, expected,rev) in cases {
            let tick = std::cell::Cell::new(0.0);
// <sender>
            use bevy::input::keyboard::{Key as K, KeyCode as C, KeyboardInput};
            use ButtonState::{Pressed as D, Released as U};
            let key = |key_code,logical_key,state| WindowEvent::KeyboardInput(KeyboardInput {
                key_code, logical_key, state, window, repeat:false, text:None
            });
            let right = |state| WindowEvent::MouseButtonInput(MouseButtonInput {
                button:MouseButton::Right,state,window
            });
            let mv=|p:egui::Pos2| WindowEvent::CursorMoved(CursorMoved {
                position: Vec2::new(p.x,p.y), window, delta:None
            });
            let mut e=app.world_mut().resource_mut::<Editor>();
            let conf=root.path().join("keys");
            fs::write(&conf,"Quick Tool Palette=J\nUndo=K\nRedo=L\n").unwrap();
            e.keymap=Keymap::from_path(Ok(conf),e.session.directory());
            assert!(e.keymap.path.is_ok());
            e.canvas.set_view(crate::canvas::View::new(egui::vec2(0.5,0.5),64.));
            let s=&mut e.session;
            for x in [0.5,1.5,2.5] {
                s.begin_stroke((x,0.5));
                assert!(s.finish_stroke().unwrap());
            }
            assert!(s.undo() && s.can_redo() && s.can_undo());
            s.save().unwrap();
            let disk=s.directory().join("project.json");
            let bytes=fs::read(&disk).unwrap();
            let walls=s.map().dungeon().exterior_walls();
            drop(e);
            frame(&mut app,&[focus(true)]);
            frame(&mut app,&[]);
            let ctx=app.world_mut().get_mut::<bevy_egui::EguiContext>(camera).unwrap().get_mut().clone();
            let map=ctx.read_response("map_canvas".into()).unwrap().interact_rect;
            let mid=map.center();
            let anchor=if opener=="R"{map.min+egui::vec2(2.,2.)}else{map.max-egui::vec2(2.,2.)};
            frame(&mut app,&[mv(anchor)]);
            if opener=="R" {
                frame(&mut app,&[right(D)]);
                frame(&mut app,&[right(U)]);
            } else if opener=="J" {
                let j=K::Character("j".into());
                frame(&mut app,&[key(C::KeyJ,j.clone(),D),key(C::KeyJ,j,U)]);
            }
            frame(&mut app,&[]);
            assert_eq!(app.world().resource::<Editor>().canvas.palette_open(),opener!="-");
            if opener!="-" {
                let a=ctx.memory(|m|m.area_rect("quick_tools")).unwrap();
                assert!(map.expand(0.5).contains_rect(a) && a.contains(anchor));
            }
            let c=ctx.memory(|m|m.area_rect("quick_tools")).map_or(anchor,|r|r.center());
            let mut clicks=String::new(); let mut revisions=vec![]; let mut menus=String::new();
            for block in stream.split_whitespace() {
                let mut v=vec![];
                for ch in block.chars() {
                    let event=match ch {
                        '0'=>mv(mid), '1'=>mv(mid+egui::vec2(64.,0.)),
                        'm'=>mv(egui::pos2(429.,map.top()+2.)), 't'=>mv(egui::pos2(429.,38.)),
                        'd'=>mv(egui::pos2(92.,285.)),
                        'X'=>mv(c+egui::vec2(5.,-46.)), 'Y'=>mv(c+egui::vec2(5.,-41.)),
                        'D'=>mv(c+egui::vec2(-60.,0.)), 'O'=>mv(c),
                        'C'=>mv(c+egui::vec2(60.,0.)), 'B'=>mv(c+egui::vec2(-60.,46.)),
                        'A'=>mv(egui::pos2(54.,11.)), 'U'=>mv(egui::pos2(75.,38.)), 'V'=>mv(egui::pos2(75.,58.)),
                        'E'=>mv(c+egui::vec2(0.,-46.)), 'W'=>mv(c+egui::vec2(60.,-46.)),
                        'F'=>mv(c+egui::vec2(-60.,-46.)),
                        '['=>down(),']'=>up(),'{'=>right(D),'}'=>right(U),
                        '-'=>focus(false),'+'=>focus(true),'.'=>continue,
                        _=>{
                            let code=match ch {'j'=>C::KeyJ,'k'=>C::KeyK,'l'=>C::KeyL,'~'=>C::Escape,_=>panic!()};
                            let logical=if ch=='~'{K::Escape}else{K::Character(ch.to_string().into())};
                            v.push(key(code,logical.clone(),D));v.push(key(code,logical,U));
                            continue;
                        }
                    };
                    v.push(event);
                }
                frame(&mut app,&v);
                menus.push(if egui::Popup::is_any_open(&ctx){'M'}else{'-'});
                revisions.push(app.world().resource::<Editor>().session.revision()); clicks.push(if app.world().resource::<Editor>().canvas.palette_open(){'c'}else{'-'});
            }
            frame(&mut app,&[]);
            let e=app.world().resource::<Editor>();
            let s=&e.session;
            let tool=s.tool;
            let open=e.canvas.palette_open();
            let revision=s.revision(); let floors=s.map().dungeon().floors().iter().map(|(id,cell)|(id.0,cell.x,cell.z)).collect::<Vec<_>>(); let dirty=s.unsaved();
            let redo=s.can_redo();
            let expected_tool=match expected {
                "Door" => !open && tool==Tool::Door, "Opening" => !open && tool==Tool::Opening,
                "Clear" => !open && tool==Tool::Clear, "Fill" => !open && tool==Tool::Fill,
                "Floor" => !open && tool==Tool::Floor, "Erase"=>!open && tool==Tool::Erase,
                "still"|"open"=>open && tool==Tool::Floor, "Wall"=>!open && tool==Tool::Wall,
                // Ambiguous double release may be swallowed but may not select an unrelated tool.
                "Wall?"=> tool==Tool::Floor || (tool==Tool::Wall && !open),
                "Floor?"=>tool==Tool::Floor,_=>panic!(),
            };
            let ok=expected_tool && revision==rev && redo==(rev<3) && s.unsaved()==(rev!=2)
                && s.map().dungeon().exterior_walls()==walls && s.stroke().is_none();
            frame(&mut app,&[mv(mid),down(),up()]);
            let s=&app.world().resource::<Editor>().session;
            let missing=s.map().dungeon().at(bdrpg::spatial::Cell::new(0,0,0)).is_none();
            assert_eq!(fs::read(&disk).unwrap(),bytes);
            let ok=ok && (open || (missing == matches!(tool,Tool::Erase|Tool::Fill)));
            ran+=1;
            println!("case {scale}x {opener} {stream:<34} want={expected}:{rev} got={tool:?}:{revision} open={open} redo={redo} opens={clicks} menu={menus} revisions={revisions:?} floors={floors:?} dirty={dirty} missing_after_click={missing} ok={ok}");
            if !ok { failed.push((scale,opener,stream)); }
        }
    }
}
println!("tested={ran}, deviations={}",failed.len());
assert!(failed.is_empty(),"incorrect actions: {failed:?}");
}
