        use bevy::input::keyboard::{Key as K, KeyCode as C, KeyboardInput};
        use ButtonState::{Pressed as Down, Released as Up};
        let key = |code, logical, state| WindowEvent::KeyboardInput(KeyboardInput {
            key_code:code, logical_key: logical, state, window, repeat:false, text:None
        });
        let right = |state| WindowEvent::MouseButtonInput(MouseButtonInput {
            button:MouseButton::Right, state, window
        });
        let mv = |x,y| WindowEvent::CursorMoved(CursorMoved {
            position: Vec2::new(x,y), window, delta:None
        });
        let mut e=app.world_mut().resource_mut::<Editor>();
        let conf=root.path().join("keys");
        fs::write(&conf,"Quick Tool Palette=J\n").unwrap();
        e.keymap=Keymap::from_path(Ok(conf),e.session.directory());
        e.canvas.set_view(crate::canvas::View::new(egui::vec2(0.5,0.5),64.));
        let s=&mut e.session;
        for x in [0.5,1.5] {
            s.begin_stroke((x,0.5));
            assert!(s.finish_stroke().unwrap());
        }
        assert!(s.undo() && s.can_redo());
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
        frame(&mut app,&[mv(mid.x-120.,mid.y)]);
        if opener=="J" {
            let j=K::Character("j".into());
            frame(&mut app,&[key(C::KeyJ,j.clone(),Down), key(C::KeyJ,j,Up)]);
        } else {
            frame(&mut app,&[right(Down)]);
            frame(&mut app,&[right(Up)]);
        }
        frame(&mut app,&[]);
        assert!(app.world().resource::<Editor>().canvas.palette_open());
        let r=ctx.memory(|m|m.area_rect("quick_tools")).unwrap();
        let c=r.center();
        let mut send=|events:&[WindowEvent]|frame(&mut app,events);
        let press=[mv(c.x,c.y-46.),down()];
        let esc=[key(C::Escape,K::Escape,Down), key(C::Escape,K::Escape,Up)];
        let (point,trail)=match case {
            "outside" => (mv(c.x,r.top()-2.),mv(c.x,r.top()+10.)),
            "neighbor" => (mv(c.x-34.,c.y-46.),mv(c.x-26.,c.y-46.)),
            "toolbar" => (mv(429.,map.top()+2.),mv(429.,38.)),
            _ => (mv(c.x,c.y-46.),mv(c.x,c.y-46.)),
        };
        match (case,split) {
            ("escape",true)=>{send(&press);send(&esc);send(&[up()]);}
            ("escape",false)=>{send(&press);send(&[esc[0].clone(),esc[1].clone(),up()]);}
            ("pick",_)=>{send(&press);send(&[up()]);}
            (_,true)=>{send(&[point,down(),up()]);send(&[trail]);}
            (_,false)=>send(&[point,down(),up(),trail]),
        };
        send(&[]);
        let e=app.world().resource::<Editor>();
        let s=&e.session;
        let expected=if case=="pick" {Tool::Erase} else {Tool::Floor};
        let changed=walls!=s.map().dungeon().exterior_walls();
        let ok=!e.canvas.palette_open() && s.tool==expected && !changed &&
            s.revision()==1 && s.can_redo() && !s.unsaved() && s.stroke().is_none();
        let before=(s.tool,s.revision(),s.can_redo(),changed);
        frame(&mut app,&[mv(mid.x,mid.y),down(),up()]);
        let s=&app.world().resource::<Editor>().session;
        let count=s.map().dungeon().floors().len();
        assert_eq!(fs::read(&disk).unwrap(),bytes);
        let ok=ok && count==if case=="pick" {0} else {1};
        println!("case {scale}x {opener} {case} split={split} (tool,rev,redo,walls_changed)={before:?} floors_after_fresh={count} ok={ok}");
        if !ok { bad+=1; }
