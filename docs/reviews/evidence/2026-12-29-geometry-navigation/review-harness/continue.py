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
 'projected':([0,1,8],[
    (ortho,'let (depth, along) = self.interpolate(b, b, t, 0.);','let (depth, along) = self.interpolate(b, b, 0., 0.);'),
    (ortho,'self.line(p, q, paint);','if p.on_screen(self.image.size) && q.on_screen(self.image.size) { self.line(p, q, paint); }'),
    (ortho,'cell_metres * 0.25','cell_metres * 0.375'),
    (ortho,'let color = match material {','let color = match material { Material::Other(c) if c == super::DOOR => super::WALL,'),
    (ortho,'(anchor[a] - size[a] as f64 * 0.5) * (self.span - span)', '(anchor[a] - size[a] as f64 * 0.5) * 0.5 * (self.span - span)'),
    (geom,'        input\n            .events\n            .retain(|event| !matches!(event, Event::MouseWheel { .. }));','        if !outside { input.events.retain(|event| !matches!(event, Event::MouseWheel { .. })); }')]),
 'routing':([10,11,5,6,7,9],[
    (geom,'.add_enabled(allowed, Button::new("Fit"))','.add_enabled(allowed, Button::new("Fit").min_size(egui::vec2(if ui.max_rect().width() < 180. { 210. } else { 0. }, 0.)))'),
    (geom,'if inside\n            && !outside\n            && owner.allowed','if inside\n            && !outside'),
    (geom,'let allowed = allowed\n            && focused','let allowed = (allowed || wheel_owned)\n            && focused'),
    (geom,'ctx.drag_started_id() == Some(current) && ctx.drag_stopped_id().is_none()', 'allowed && ctx.drag_started_id() == Some(current) && ctx.drag_stopped_id().is_none()'),
    (panel,'geometry.invalidate();\n                    geometry.cancel_navigation();','geometry.fit();'),
    (geom,'camera.pan(raster, delta(previous, pos))','camera.pan(raster, delta(pos, previous))'),
    (geom,'        input\n            .events\n            .retain(|event| !matches!(event, Event::MouseWheel { .. }));','        if self.captured.is_none() { input.events.retain(|event| !matches!(event, Event::MouseWheel { .. })); }')])
}
def prepare(name,changes):
    path=root.parent/('review-i395-e52c3371-'+name)
    assert not path.exists()
    run(name+'-checkout',['git','worktree','add','--detach',str(path),trial])
    assert get('git','-C',path,'rev-parse','HEAD')==trial and not get('git','-C',path,'status','--porcelain')
    for file,old,new in changes:
        p=path/file
        src=p.read_text()
        assert src.count(old)==(2 if old.startswith("camera.pan") else 1),(file,old,src.count(old))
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
    if name=='projected':
        path=root.parent/('review-i395-e52c3371-'+name)
        exe,=[p for p in path.glob('desktop/target/release/build/bdrpg-editor/*/out/bdrpg_editor-*') if os.access(p,os.X_OK)]
        assert sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])==(D/(name+'.patch')).read_bytes()
        assert digest(exe) in (D/'progress.txt').read_text()
    else:
        path=prepare(name,changes)
    if name!='projected':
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
        run(label,guard+['timeout','45',str(exe),'--exact',t,'--nocapture'],path/'desktop',101)
        out=(D/(label+'.log')).read_text()
        assert '1 failed' in out and 'test '+t+' ... FAILED' in out
        msg=out.split('panicked at ')[1].split('note: run with')[0]
        record(f'{label} {t} '+msg[:240])
if __name__=='__main__':
    for name in sys.argv[1:]:
        specimen(name,*specs[name])
        check(.01)

