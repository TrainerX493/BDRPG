import os,tempfile,subprocess as sp,hashlib
from pathlib import Path
cwd=Path.cwd()
build=cwd/'desktop/target/release/build'
with tempfile.TemporaryDirectory(prefix="probe-pr64-r1b-",dir=cwd/'target') as td:
 d=Path(td)
 os.environ["TMPDIR"]=str(d)
 src=d/'probe.rs'
 src.write_bytes(Path(__file__).with_name('reinspect.rs').read_bytes())
 print("source",hashlib.sha256(src.read_bytes()).hexdigest(),flush=True)
 args=["rustc","--edition","2021","-C","opt-level=1","--cap-lints","allow",str(src),"-o",str(d/'run')]
 for out in sorted(build.glob('*/*/out')): args+=['-L','dependency='+str(out)]
 for name in ('bdrpg','editor_model','bevy','bevy_egui'):
  lib=max((build/name.replace('_','-') if name=='editor_model' else build/name).glob('*/*/lib'+name+'*.rlib'),key=lambda f:f.stat().st_mtime_ns)
  args+=['--extern',name+'='+str(lib)]
 for kind in ["new","old"]:
  work=d/kind
  work.mkdir()
  file=cwd/'desktop/src/canvas.rs'
  if kind=='old':
   file=d/'old.rs'
   file.write_bytes(sp.check_output(['git','show','f54eedc556f7d84c7fe8248620c20d021b7ed5ba:desktop/src/canvas.rs']))
  os.environ['PROBE_CANVAS']=str(file)
  assert sp.run(args).returncode==0
  print(kind,"executable",hashlib.sha256((d/'run').read_bytes()).hexdigest(),flush=True)
  sp.run([cwd/'target/debug/examples/demo_project',work/'abbey'],check=True)
  sp.run([d/'run',work,kind],check=True)
