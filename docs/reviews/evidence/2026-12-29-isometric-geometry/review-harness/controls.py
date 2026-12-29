from gate import *
import tomllib, re, json
tests=(D/'new-tests.txt').read_text().splitlines()
ortho='desktop/src/preview/scene/orthographic.rs'
panel='desktop/src/preview/panel.rs'
geom='desktop/src/preview/panel/geometry.rs'
commands='desktop/src/preview/panel/commands.rs'
workspace='desktop/src/workspace.rs'
tests+=(D/'extended-tests.txt').read_text().splitlines()

specs={
 'projected':([0,1,3],[
    (ortho,'if view == OrthographicView::Isometric {','if false && view == OrthographicView::Isometric {'),
    (ortho,'if depth > self.depth[i] {','if self.fit.view == OrthographicView::Isometric {\n            if self.depth[i] != f64::NEG_INFINITY && depth >= self.depth[i] { return; }\n        }\n        if self.fit.view == OrthographicView::Isometric || depth > self.depth[i] {'),
    (ortho,'min: camera.center,','min: if view == OrthographicView::Isometric { [0.; 2] } else { camera.center },')]),
 'panel':([4,5,6,7,8],[
    (geom,'allowed,\n                            Button::new("Iso").selected(direction == OrthographicView::Isometric),','true,\n                            Button::new("Iso").selected(direction == OrthographicView::Isometric)\n                                .min_size(egui::vec2(if ui.max_rect().width() < 180. { 220. } else { 0. }, 0.)),'),
    (geom,'if allowed && ui.is_enabled() {\n                            match owned_click(', 'if allowed && ui.is_enabled() && iso.clicked_by(egui::PointerButton::Primary) {\n                            Some(Action::Isometric)\n                        } else if allowed && ui.is_enabled() {\n                            match owned_click('),
    (geom,'if id == iso.id && direction != OrthographicView::Isometric =>','if id == iso.id =>'),
    (panel,'geometry.invalidate();\n                    geometry.cancel_navigation();','if geometry.direction == super::scene::OrthographicView::Isometric { geometry.fit(); }\n                    geometry.invalidate();\n                    geometry.cancel_navigation();')]),
 'ramp':([2],[
    (ortho,'faces(block, profile, |points| {','let profile = if view == OrthographicView::Isometric && matches!(profile, Some(Profile::Surface(..))) { None } else { profile };\n        faces(block, profile, |points| {')]),
 'probe':([9],[(ortho,'use super::{','use super::{')])
}
tests.append('preview::scene::orthographic::independent_east_door_oblique_ray_grid')
def prepare(name,changes):
    path=root.parent/('review-i397-5c75337d-'+name)
    assert not path.exists()
    run(name+'-checkout',['git','worktree','add','--detach',str(path),trial])
    assert get('git','-C',path,'rev-parse','HEAD')==trial and not get('git','-C',path,'status','--porcelain')
    if name.startswith('probe'):
        f=path/ortho
        f.write_text(f.read_text()+(D/'probe.rs').read_text())
        changes=[]
    for file,old,new in changes:
        p=path/file
        src=p.read_text()
        assert src.count(old)==1,(file,old,src.count(old))
        p.write_text(src.replace(old,new))
    patch=sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])
    (D/(name+'.patch')).write_bytes(patch)
    record(f'{name} patch {digest(D/(name+".patch"))}')
    return path
def seed(path,name):
    source=root/'desktop/target/release/build'
    target=path/'desktop/target'
    assert (target/'CACHEDIR.TAG').is_file() and (target/'debug').is_dir()
    dest=target/'release/build'
    assert not dest.exists()
    assert not (root/'desktop/target').is_symlink() and not target.is_symlink()
    for f in ['Cargo.toml','Cargo.lock','desktop/Cargo.toml','desktop/Cargo.lock','desktop/.cargo/config.toml','crates/editor-model/Cargo.toml','rust-toolchain.toml']:
        assert digest(root/f)==digest(path/f)
    lock=tomllib.loads((root/'desktop/Cargo.lock').read_text())
    registry={p['name'] for p in lock['package'] if p.get('source','').startswith('registry+') and 'checksum' in p}
    local={p['name'] for p in lock['package'] if 'source' not in p}
    assert local=={'bdrpg','editor-model','bdrpg-editor'}
    files=[]
    for crate in sorted(source.iterdir()):
        if crate.name in local: continue
        assert crate.name in registry and not crate.is_symlink() and crate.is_dir(),crate
        for item in sorted(crate.rglob('*')):
            assert not item.is_symlink(),item
            if item.is_file():
                assert item.stat().st_nlink==1,item
                files.append(item.relative_to(source))
            else: assert item.is_dir()
    assert files
    manifest=D/'release-units.sha256'
    if not manifest.exists():
        manifest.write_text(''.join(f'{digest(source/f)}  {f}\n' for f in files))
    assert len(manifest.read_text().splitlines())==len(files)
    for f,entry in zip(files,manifest.read_text().splitlines()): assert entry==f'{digest(source/f)}  {f}'
    dest.mkdir(parents=True)
    for crate in sorted(source.iterdir()):
        if crate.name in registry:
            sp.run(['cp','-a','--reflink=always',crate,dest],check=True)
    for f in files:
        assert digest(source/f)==digest(dest/f)
        a,b=(source/f).stat(),(dest/f).stat()
        assert a.st_ino!=b.st_ino and a.st_size==b.st_size and a.st_mtime_ns==b.st_mtime_ns and b.st_nlink==1,f
    record(f'{name} reflink {len(files)} registry files {sum((dest/f).stat().st_size for f in files)} bytes, manifest {digest(manifest)}')
def specimen(name,ids,changes):
    check(.7)
    path=prepare(name,changes)
    dest=path/'desktop/target'
    assert not dest.exists()
    run(name+'-init',guard+cargo+['check','--locked','--offline','-p','bdrpg','--lib','--target-dir',str(dest)],path)
    check(.6)
    seed(path,name)
    check(.6)
    run(name+'-build',guard+cargo+['test','--release','--locked','--offline','--no-run'],path/'desktop')
    log=(D/(name+'-build.log')).read_text()
    for dep in ['bdrpg','editor-model','bdrpg-editor']:
        assert 'Compiling '+dep+' v0.1.0 ('+str(path) in log,dep
    bins=list(dest.glob('release/build/bdrpg-editor/*/out/bdrpg_editor-*'))
    exe,=[p for p in bins if os.access(p,os.X_OK)]
    assert trial.encode() in exe.read_bytes()
    assert sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])==(D/(name+'.patch')).read_bytes()
    record(f'{name} executable {exe} {digest(exe)} {exe.stat().st_size} bytes compiled {log.count("Compiling ")}')
    assert digest(exe)!=digest(next((root/'desktop/target/release/build/bdrpg-editor').glob('*/out/bdrpg_editor-*')))
    for index in ids:
        check(.04)
        assert digest(exe) in (D/'progress.txt').read_text()
        t=tests[index]
        label=f'{name}-{index+1:02}'
        run(label,guard+['timeout','45',str(exe),'--exact',t,'--nocapture'],path/'desktop',0 if name.startswith('probe') else 101)
        out=(D/(label+'.log')).read_text()
        if name.startswith('probe'):
            assert '1 passed' in out and 'test '+t+' ... ok' in out
            record(out)
            continue
        assert '1 failed' in out and 'test '+t+' ... FAILED' in out
        msg=out.split('panicked at ')[1].split('note: run with')[0]
        record(f'{label} {t} '+msg[:430])
if __name__=='__main__':
    for name in sys.argv[1:]:
        specimen(name,*specs[name])
        check(.01)

