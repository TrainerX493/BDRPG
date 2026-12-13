use bevy::input::keyboard::{Key as BK,KeyCode,KeyboardInput};
use ButtonState::{Pressed,Released};
let k=|key_code,logical_key,state| WindowEvent::KeyboardInput(KeyboardInput {window,key_code,logical_key,state,repeat:false,text:None});
let letter=|ch:&str,code,state| k(code,BK::Character(ch.to_owned().into()),state);
let ctrl=|state| k(KeyCode::ControlLeft,BK::Control,state);
let shift=|state| k(KeyCode::ShiftLeft,BK::Shift,state);
let loss=|| WindowEvent::KeyboardFocusLost(bevy::input::keyboard::KeyboardFocusLost);
let e=||letter("e",KeyCode::KeyE,Pressed);
let er=||letter("e",KeyCode::KeyE,Released);
let f=||letter("f",KeyCode::KeyF,Pressed);
let fr=||letter("f",KeyCode::KeyF,Released);
frame(&mut app,&[focus(true)]);
frame(&mut app,&[moved(640.),down(),up()]);
let get=|app:&App| {let e=app.world().resource::<Editor>();(e.session.revision(),e.session.map().dungeon().floors().len(),e.session.tool,e.session.stroke().is_some(),e.session.unsaved())};
app.world_mut().resource_mut::<Editor>().session.save().unwrap();
assert_eq!(get(&app),(1,1,Tool::Floor,false,false));
let mut count=0;
for ev in [
 vec![down(),e(),er(),up()], vec![down(),up(),e(),er()],vec![e(),er(),down(),up()],
 vec![down(),up(),e(),er(),down(),up()], vec![e(),down(),up(),er()],
 vec![down(),e(),up(),er()], vec![e(),down(),er(),up()]] {
 frame(&mut app,&[f(),fr()]);
 frame(&mut app,&ev);count+=1;
 assert_eq!(get(&app),(1,1,Tool::Erase,false,false));
}
for ev in [vec![e(),er(),down()],vec![down(),e(),er()]] {
 frame(&mut app,&[f(),fr()]);
 frame(&mut app,&ev);frame(&mut app,&[moved(680.),up()]);frame(&mut app,&[moved(640.)]);count+=1;
 assert_eq!(get(&app),(1,1,Tool::Erase,false,false));
}
for ev in [vec![focus(false),focus(true),up()],vec![up(),focus(false),focus(true)],vec![focus(false),up(),focus(true)],vec![loss(),up()],vec![focus(false),loss(),focus(true),up()]] {
 frame(&mut app,&[down()]); assert!(get(&app).3);
 frame(&mut app,&ev);count+=1;
 assert_eq!(get(&app),(1,1,Tool::Erase,false,false));
}
println!("R1 {count} interleaved key, pointer or focus sequences: no stroke or edit");
frame(&mut app,&[down(),up()]);
assert_eq!(get(&app),(2,0,Tool::Erase,false,true));
frame(&mut app,&[ctrl(Pressed),letter("z",KeyCode::KeyZ,Pressed),ctrl(Released),letter("z",KeyCode::KeyZ,Released)]);
assert_eq!(get(&app).0,1);assert_eq!(get(&app).1,1);
let at=|x,y| WindowEvent::CursorMoved(CursorMoved{window,position:Vec2::new(x,y),delta:None});
let click=|app:&mut App,x:f32,y:f32,idle:bool|{
 frame(app,&[at(x,y)]);frame(app,&[]);
 if idle {std::thread::sleep(std::time::Duration::from_millis(880));}
 frame(app,&[down()]);
 std::thread::sleep(std::time::Duration::from_millis(45));
 frame(app,&[up()]);frame(app,&[]);frame(app,&[]);
};
click(&mut app,54.,11.,true);click(&mut app,75.,85.,false);
assert!(matches!(app.world().resource::<Editor>().dialog,Some(Dialog::Shortcuts(_))));
println!("R1 post-idle Edit → Shortcuts opened");
click(&mut app,755.,460.,false);
let palette=|app:&App| {
 if let Some(Dialog::Shortcuts(d))=&app.world().resource::<Editor>().dialog {
  (d.recording.map(|i|d.bindings[i].action),d.error.clone(),d.bindings.last().unwrap().shortcut)
 } else {panic!("dialog not open")}
};
assert_eq!(palette(&app).0,Some(Action::Palette));
frame(&mut app,&[ctrl(Pressed),letter("y",KeyCode::KeyY,Pressed),ctrl(Released),letter("y",KeyCode::KeyY,Released)]);
assert_eq!(palette(&app).0,Some(Action::Palette));
assert!(palette(&app).1.as_ref().unwrap().contains("Alternate redo"));
frame(&mut app,&[k(KeyCode::Escape,BK::Escape,Pressed),k(KeyCode::Escape,BK::Escape,Released)]);
assert_eq!(palette(&app).0,None);assert_eq!(palette(&app).1,None);
frame(&mut app,&[]);frame(&mut app,&[]);
click(&mut app,755.,460.,false);
assert_eq!(palette(&app).0,Some(Action::Palette));
let bind=||[ctrl(Pressed),shift(Pressed),letter("G",KeyCode::KeyG,Pressed),shift(Released),ctrl(Released),letter("g",KeyCode::KeyG,Released)];
frame(&mut app,&bind());
assert_eq!(palette(&app).0,None);assert_eq!(palette(&app).2,parse_shortcut("Ctrl+Shift+G").unwrap());
click(&mut app,430.,512.,false);
assert!(app.world().resource::<Editor>().dialog.is_none());
let mut ed=app.world_mut().resource_mut::<Editor>();
let path=ed.keymap.path.clone().unwrap();
assert!(fs::read_to_string(&path).unwrap().contains("Quick Tool Palette=Ctrl+Shift+G"));
ed.keymap=Keymap::from_path(Ok(path),ed.session.directory());
ed.message=None;
frame(&mut app,&[letter("p",KeyCode::KeyP,Pressed),letter("p",KeyCode::KeyP,Released)]);
assert!(app.world().resource::<Editor>().message.is_none());
frame(&mut app,&bind());
assert!(app.world().resource::<Editor>().message.as_ref().unwrap().contains("Palette"));
println!("R1 conflict owner, Escape, save, reload and palette status passed");
click(&mut app,193.,61.,false);
let name=|app:&App| app.world().resource::<Editor>().renaming.as_ref().unwrap().text.clone();
assert_eq!(name(&app),"New map");
let text=||[e(),er(),f(),fr(),letter("b",KeyCode::KeyB,Pressed),letter("b",KeyCode::KeyB,Released),letter("w",KeyCode::KeyW,Pressed),letter("w",KeyCode::KeyW,Released)];
frame(&mut app,&text());
assert_eq!(name(&app),"efbw");assert_eq!(get(&app).2,Tool::Erase);
frame(&mut app,&bind());
assert_eq!(name(&app),"efbw");
frame(&mut app,&[ctrl(Pressed),letter("a",KeyCode::KeyA,Pressed),letter("a",KeyCode::KeyA,Released),letter("c",KeyCode::KeyC,Pressed),letter("c",KeyCode::KeyC,Released),ctrl(Released)]);
assert_eq!(name(&app),"efbw");
frame(&mut app,&[ctrl(Pressed),letter("q",KeyCode::KeyQ,Pressed),letter("q",KeyCode::KeyQ,Released),ctrl(Released)]);
assert!(!app.world().resource::<Editor>().quit && app.world().resource::<Editor>().dialog.is_none());
frame(&mut app,&[k(KeyCode::Enter,BK::Enter,Pressed),k(KeyCode::Enter,BK::Enter,Released)]);
assert!(app.world().resource::<Editor>().renaming.is_none());
app.world_mut().resource_mut::<Editor>().dialog=Some(Dialog::Path{ purpose:Purpose::Open, text:"".into(),error:None,focus:true });
frame(&mut app,&[]);frame(&mut app,&[]);
frame(&mut app,&text());
assert!(matches!(&app.world().resource::<Editor>().dialog,Some(Dialog::Path{text,..}) if text=="efbw"));
assert_eq!(get(&app).2,Tool::Erase);
println!("R1 rename, Ctrl+A/C, Ctrl+Q and path preserved fields and brush");
let read_path=|app:&App|{
 if let Some(Dialog::Path{text,..})=&app.world().resource::<Editor>().dialog{text.to_owned()}else{panic!("no path")}
};
let alt=|state| k(KeyCode::AltLeft,BK::Alt,state);
let altgr=|state| k(KeyCode::AltRight,BK::AltGraph,state);
frame(&mut app,&[altgr(Pressed),letter("ą",KeyCode::KeyA,Pressed),letter("ą",KeyCode::KeyA,Released),altgr(Released),e(),er()]);
println!("R1 AltGraph+A(ą),E path = {:?}",read_path(&app));
frame(&mut app,&[ctrl(Pressed),altgr(Pressed),letter("ą",KeyCode::KeyA,Pressed),letter("ą",KeyCode::KeyA,Released),altgr(Released),ctrl(Released)]);
println!("R1 Ctrl+AltGraph+A(ą) path = {:?}",read_path(&app));
frame(&mut app,&[e(),er()]);
println!("R1 subsequent E path = {:?}",read_path(&app));
frame(&mut app,&[ctrl(Pressed),alt(Pressed),letter("b",KeyCode::KeyB,Pressed),letter("b",KeyCode::KeyB,Released),alt(Released),ctrl(Released)]);
println!("R1 Ctrl+Alt+B path = {:?}",read_path(&app));
frame(&mut app,&[k(KeyCode::Escape,BK::Escape,Pressed),k(KeyCode::Escape,BK::Escape,Released)]);
frame(&mut app,&[]); frame(&mut app,&[]);
assert!(app.world().resource::<Editor>().dialog.is_none());
let unidentified=|state| k(KeyCode::ShiftLeft,BK::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),state);
let win=|state| k(KeyCode::SuperLeft,BK::Super,state);
for (s,d,u) in [("Ctrl",ctrl(Pressed),ctrl(Released)),("Shift",shift(Pressed),shift(Released)),("Super",win(Pressed),win(Released)),("unidentified Shift",unidentified(Pressed),unidentified(Released))]{
 frame(&mut app,&[f(),fr()]);
 assert_eq!(get(&app).2,Tool::Floor);
 frame(&mut app,&[d,e(),er(),u]);
 println!("R1 {}+E map: {:?}",s,get(&app).2);
}
frame(&mut app,&[f(),fr()]);
frame(&mut app,&[moved(640.),down(),up()]);
let prior=get(&app);
frame(&mut app,&[moved(750.),down(),ctrl(Pressed),letter("z",KeyCode::KeyZ,Pressed),letter("z",KeyCode::KeyZ,Released),ctrl(Released),up()]);
println!("R1 same-update down-Z-up {:?} → {:?}",prior,get(&app));
let record=|app:&App|{
 let s=&app.world().resource::<Editor>().session;
 (s.revision(),s.unsaved(),s.can_redo(),s.map().dungeon().floors().iter().map(|(id,c)|(id.0,c.x,c.z)).collect::<Vec<_>>())
};
for key in ["Ctrl+Z","J","Esc"] {
 for split in [true,false]{
  let tmp=tempfile::tempdir().unwrap();
  let mut ed=editor(tmp.path());
  if key=="J" {
   let path=tmp.path().join("rebound.conf");
   fs::write(&path,"Undo=J\n").unwrap();
   ed.keymap=Keymap::from_path(Ok(path), ed.session.directory());
  }
  app.world_mut().insert_resource(ed);
  frame(&mut app,&[]);frame(&mut app,&[moved(640.),down(),up()]);
  app.world_mut().resource_mut::<Editor>().session.save().unwrap();
  let before=record(&app);
  assert_eq!(before.0,1);
  let mut seq=vec![moved(765.),down(),moved(835.)];
  if split {frame(&mut app,&seq);seq.clear();assert!(get(&app).3);}
  match key {
   "Ctrl+Z"=>seq.extend([ctrl(Pressed),letter("z",KeyCode::KeyZ,Pressed),letter("z",KeyCode::KeyZ,Released),ctrl(Released)]),
   "J"=>seq.extend([letter("j",KeyCode::KeyJ,Pressed),letter("j",KeyCode::KeyJ,Released)]),
   _=>seq.extend([k(KeyCode::Escape,BK::Escape,Pressed),k(KeyCode::Escape,BK::Escape,Released)])
  }
  seq.push(up());frame(&mut app,&seq);frame(&mut app,&[]);
  let after=record(&app);
  println!("R1 before → after (revision, dirty, redo, id/x/z): {key}, split={split}: {:?} → {:?}",before,after);
  if split {assert_eq!(before,after);} else {
   let mut ed=app.world_mut().resource_mut::<Editor>();
   assert!(ed.session.undo());
   println!("R1 one Undo later: {:?}",record(&app));
  }
 }
}
