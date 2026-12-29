from gate import *
check(.2)
src=root/'desktop/src/preview'
dest=D/'preview'
dest.mkdir()
shutil.copyfile(src/'scene.rs',dest/'scene.rs')
shutil.copytree(src/'scene',dest/'scene')
o=dest/'scene/orthographic.rs'
with o.open('a') as f:
    f.write('\n'+(D/'survey.rs').read_text())
with (dest/'scene.rs').open('a') as f:
    f.write('\npub use orthographic::survey;\n')
for p in sorted(dest.rglob('*.rs')):
    record(f'{p.relative_to(D)} original {digest(src/p.relative_to(dest))} specimen {digest(p)}')
deps=root/'desktop/target/release/build'
cmd=guard+['rustup','run','1.100.1','rustc','--edition=2021','-C','opt-level=2']
for out in sorted(deps.glob('*/*/out')):
    cmd+=['-L','dependency='+str(out)]
for dep in ['bevy_egui','bdrpg']:
    lib,=deps.glob(dep+'/*/out/lib'+dep+'*.rlib')
    record(f'{lib} {digest(lib)}')
    cmd+=['--extern',dep+'='+str(lib)]
run('probe-compile',cmd+['probe.rs','-o','survey'],D)
record('survey executable '+digest(D/'survey'))
check(.01)
run('probe',guard+['./survey'],D)
check(.01)
