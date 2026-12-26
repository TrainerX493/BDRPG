use bdrpg::project::Project;
fn main(){
 for s in ["row","oldrow","legacy","partial"] {
  let p=std::path::PathBuf::from(std::env::var_os("W").unwrap()).join("inputs").join(s);
  let r=Project::open(&p);
  println!("{s} {:?}",r.as_ref().err());
  assert_eq!(r.is_ok(),s!="partial");
 }
}
