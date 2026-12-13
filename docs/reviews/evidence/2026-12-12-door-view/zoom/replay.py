from pathlib import Path
import hashlib, os, subprocess as sp,tempfile
import sys
mode = sys.argv[1] if len(sys.argv)>1 else "wheel"
assert mode in ("wheel","exercise")
rs = Path(__file__).with_name(mode+".rs").read_text()
cwd=Path.cwd()
build=cwd/'desktop/target/release/build'
with tempfile.TemporaryDirectory(dir=cwd/'target',prefix='probe-pr64-') as tmp:
 p=Path(tmp)
 src=p/'exercise.rs'
 src.write_text(rs)
 print('source SHA-256',hashlib.sha256(src.read_bytes()).hexdigest(),flush=True)
 os.environ['REVIEW_ROOT']=str(cwd)
 args=['rustc','--edition','2021','-C','opt-level=1','--cap-lints','allow',str(src),'-o',str(p/'exercise')]
 for path in sorted(build.glob('*/*/out')):
  args+=['-L','dependency='+str(path)]
 for name in ('bdrpg','editor_model','bevy','bevy_egui'):
  lib=max((build/name.replace('_','-') if name=='editor_model' else build/name).glob('*/*/lib'+name+'*.rlib'),key=lambda f:f.stat().st_mtime_ns)
  print(name,lib.relative_to(cwd),flush=True)
  args+=['--extern',name+'='+str(lib)]
 sp.run(args,check=True)
 print('executable SHA-256',hashlib.sha256((p/'exercise').read_bytes()).hexdigest(),flush=True)
 if mode=="exercise":
  demo=cwd/'target/debug/examples/demo_project'
  sp.run([demo,p/'abbey'],check=True)
  abbey=(p/'abbey'/'project.json')
  a=abbey.read_bytes()
  print('fixture',hashlib.sha256(a).hexdigest(),flush=True)
  assert hashlib.sha256(a).hexdigest()=='16759f844e40579b6bae4a74098b7147dae42233415640bc7cc474db10306ffe'
  assert sp.run([demo,p/'abbey']).returncode!=0 and a==abbey.read_bytes()
 sp.run([p/'exercise',p],check=True)
