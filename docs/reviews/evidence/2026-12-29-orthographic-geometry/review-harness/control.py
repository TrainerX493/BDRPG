from gate import *
import tomllib, re, json
tests=(D/'new-tests.txt').read_text().splitlines()
ortho='desktop/src/preview/scene/orthographic.rs'
panel='desktop/src/preview/panel.rs'
geom='desktop/src/preview/panel/geometry.rs'
commands='desktop/src/preview/panel/commands.rs'
workspace='desktop/src/workspace.rs'
specs={
 'projection':([0,5,8,10],[
    (ortho,'Self::Front => [x, -y, z]', 'Self::Front => [-x, -y, z]'),
    (ortho,'n > 768','n > 769'),
    (geom,'            .custom_surfaces()\n            .is_empty()', '            .custom_surfaces()\n            .len() <= 1'),
    (panel,'=> !button.interact_rect.contains(*pos),','=> false,')]),
 'grade':([1,2,4],[
    (ortho,'quad(cap(plane));','quad(level(plane.height_at(plane.start)));'),
    (ortho,'quad([bottom[0], bottom[1], top[1], top[0]]);','''if let Some(Profile::Wall { .. }) = profile {
            let flat = level(y1);
            quad([bottom[0], bottom[1], flat[1], flat[0]]);
        } else {
            quad([bottom[0], bottom[1], top[1], top[0]]);
        }'''),
    (ortho,'if !covered {','if !covered && area.abs() < 1e-9 {')]),
 'depth':([3,6,11],[
    (ortho,'if depth > self.depth[i] {','if depth.is_finite() {'),
    (commands,'self.geometry.is_none() && walk.is_none() && from_start(session).is_ok()', 'walk.is_none() && from_start(session).is_ok()'),
    (workspace,'        && !editor.canvas.selecting.pasting()\n        && !editor.canvas.selecting.paste_pressed()', '        && !editor.canvas.selecting.paste_pressed()')]),
 'pixels':([7],[
    (geom,'let texture = render_orthographic(session.compiled(), direction, raster)', '''let first = session.project().maps().values().next().unwrap().dungeon().compile();
            let texture = render_orthographic(&first, direction, raster)''')]),
 'resize':([9],[
    (geom,'let key = ImageKey {','''let raster = self.image.as_ref().map_or(raster, |(key, _)| key.raster);
        let key = ImageKey {''')]),
 'cycle':([6],[(geom,'self.direction = direction.next();','self.direction = direction.next().next();')]),
}
def prepare(name,changes):
    path=root.parent/('review-i393-49bea9ff-'+name)
    assert not path.exists()
    run(name+'-checkout',['git','worktree','add','--detach',str(path),trial])
    assert get('git','-C',path,'rev-parse','HEAD')==trial and not get('git','-C',path,'status','--porcelain')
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
    dest.mkdir(parents=True)
    for crate in sorted(source.iterdir()):
        if crate.name in registry:
            sp.run(['cp','-a','--reflink=always',crate,dest],check=True)
    for f in files:
        a,b=(source/f).stat(),(dest/f).stat()
        assert a.st_ino!=b.st_ino and a.st_size==b.st_size and a.st_mtime_ns==b.st_mtime_ns and b.st_nlink==1,f
    record(f'{name} reflink {len(files)} registry files {sum((dest/f).stat().st_size for f in files)} bytes, manifest {digest(manifest)}')
def specimen(name,ids,changes):
    check(1.4)
    path=prepare(name,changes)
    dest=path/'desktop/target'
    assert not dest.exists()
    run(name+'-init',guard+cargo+['check','--locked','--offline','-p','bdrpg','--lib','--target-dir',str(dest)],path)
    seed(path,name)
    check(1.2)
    run(name+'-build',guard+cargo+['test','--release','--locked','--offline','--no-run'],path/'desktop')
    log=(D/(name+'-build.log')).read_text()
    for dep in ['bdrpg','editor-model','bdrpg-editor']:
        assert 'Compiling '+dep+' v0.1.0 ('+str(path) in log,dep
    bins=list(dest.glob('release/build/bdrpg-editor/*/out/bdrpg_editor-*'))
    exe,=[p for p in bins if os.access(p,os.X_OK)]
    assert trial.encode() in exe.read_bytes()
    assert sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])==(D/(name+'.patch')).read_bytes()
    record(f'{name} executable {exe} {digest(exe)} {exe.stat().st_size} bytes compiled {log.count("Compiling ")}')
    for index in ids:
        t=tests[index]
        label=f'{name}-{index+1:02}'
        run(label,guard+[str(exe),'--exact',t,'--nocapture'],path/'desktop',101)
        out=(D/(label+'.log')).read_text()
        assert '1 failed' in out and 'test '+t+' ... FAILED' in out
        msg=out.split('panicked at ')[1].split('note: run with')[0]
        record(f'{label} {t} '+msg[:240])
if __name__=='__main__':
    for name in sys.argv[1:]: specimen(name,*specs[name])
