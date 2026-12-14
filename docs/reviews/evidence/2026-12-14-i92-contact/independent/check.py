from pathlib import Path
import os,shutil,subprocess
root=Path("desktop/target/release/build")
temp=Path(os.environ["TMPDIR"])
test=temp/"desktop/src"
if not test.exists():
    shutil.copytree("desktop/src",test)
    with (test/"preview/panel/tests.rs").open("a") as out:
        out.write('\n#[path="'+str(temp/"independent.rs")+'"] mod independent;\n')
for src in Path("desktop/src").rglob("*.rs"):
    assert (test/src.relative_to("desktop/src")).read_bytes().startswith(src.read_bytes())
libs=list(root.rglob("*.rlib"))
args=["rustc","--edition=2021","--test","--crate-name","independent_review","-C","opt-level=1","-C","debuginfo=0"]
args.extend("-Ldependency="+str(d) for d in sorted({p.parent for p in root.rglob("out/*") if p.suffix in (".rlib",".so",".rmeta")}))
for name in ("bdrpg","editor_model","bevy","bevy_egui","ashpd","image","serde_json","egui_kittest","url","tempfile","crc32fast","blake3"):
    lib=max((p for p in libs if p.name.startswith("lib"+name+"-") or p.name=="lib"+name+".rlib"),key=lambda p:p.stat().st_mtime_ns)
    args.extend(("--extern",f"{name}={lib}"))
os.environ.update(BDRPG_COMMIT=subprocess.check_output(["git","rev-parse","HEAD"],text=True).strip(),BDRPG_DIRTY="false")
subprocess.run([*args,str(test/"main.rs"),"-o",str(temp/"probe")],check=True)
if not (temp/"abbey").exists():
    subprocess.run(["rustc","--edition=2021","--crate-name","demo_project",*args[9:],"examples/demo_project.rs","-o",str(temp/"demo")],check=True)
    subprocess.run([str(temp/"demo"),str(temp/"abbey")],check=True)
subprocess.run([str(temp/"probe"),"::independent::","--nocapture","--test-threads=1"],check=True)
