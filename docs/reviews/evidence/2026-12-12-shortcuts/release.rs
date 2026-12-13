use bevy::input::keyboard::{Key as K,KeyCode as C,KeyboardInput};
use ButtonState::{Pressed as P, Released as R};
let key=|key_code,logical_key,state,repeat|WindowEvent::KeyboardInput(KeyboardInput{window,key_code,logical_key,state,repeat,text:None});
let digit=|state,s:&str,repeat|key(C::Digit1,K::Character(s.into()),state,repeat);
let shift=|v|key(C::ShiftLeft,K::Shift,v,false);
let ctrl=|v|key(C::ControlLeft,K::Control,v,false);
let ctrl_y=||[ctrl(P),key(C::KeyY,K::Character("y".into()),P,false),key(C::KeyY,K::Character("y".into()),R,false),ctrl(R)];
let get=|a:&App|{
 let s=&a.world().resource::<Editor>().session;
 (s.revision(),s.unsaved(),s.stroke().is_some(),s.can_undo(),s.can_redo(),s.map().dungeon().floors().keys().map(|id|id.0).collect::<Vec<_>>())
};
let setup=|app:&mut App,setting:&str|{
 let t=tempfile::tempdir().unwrap();
 let mut e=editor(t.path());
 let path=t.path().join("shortcuts.conf");
 fs::write(&path,setting).unwrap();
 e.keymap=Keymap::from_path(Ok(path),e.session.directory());
 assert!(e.keymap.path.is_ok());
 let s=&mut e.session;
 for x in [0.5,3.5]{s.begin_stroke((x,0.5));assert!(s.finish_stroke().unwrap());}
 assert!(s.undo());s.save().unwrap();
 e.canvas.set_view(crate::canvas::View::new(egui::vec2(0.5,0.5),80.));
 app.world_mut().insert_resource(e);
 frame(app,&[focus(false),focus(true)]);frame(app,&[]);
 t
};
let mut missed=0;
for changed in [false,true] {
 for split in [false,true] {
  let _dir=setup(&mut app,"Undo=1\n");
  let old=get(&app);let original=app.world().resource::<Editor>().session.map().dungeon().clone();
  assert_eq!(old,(1,false,false,true,true,vec![1]));
  let mut sequence=vec![digit(P,"1",false)];
  if changed {sequence.extend([shift(P),digit(R,"!",false),shift(R)]);}
  else {sequence.extend([digit(R,"1",false),shift(P),shift(R)]);}
  if split{for event in sequence{frame(&mut app,&[event]);}}else{frame(&mut app,&sequence);}
  assert_eq!(get(&app).0,0);frame(&mut app,&ctrl_y());assert_eq!(get(&app),old);
  frame(&mut app,&[moved(790.),down(),moved(846.)]);assert!(get(&app).2);
  frame(&mut app,&[digit(P,"1",false),digit(R,"1",false)]);
  let pending=get(&app).2;
  frame(&mut app,&[up()]);let result=get(&app);
  println!("R1b Undo=1 changed={changed} split={split} stroke_still_active={pending} after_release={result:?}");
  if result!=old || app.world().resource::<Editor>().session.map().dungeon()!=&original{missed+=1;}
 }
}
let _dir=setup(&mut app,"Erase=1\n");
frame(&mut app,&[shift(P),digit(P,"!",false)]);
assert_eq!(app.world().resource::<Editor>().session.tool,Tool::Floor);
frame(&mut app,&[shift(R),digit(P,"1",true),digit(R,"1",false)]);
let tool=app.world().resource::<Editor>().session.tool;
println!("R1b Erase=1 auto-repeat after Shift was released: {tool:?}");
assert_eq!((missed,tool),(0,Tool::Floor),"physical key repeat and release must not start another binding or consume a fresh press");
