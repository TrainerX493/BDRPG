from gate import *
check(.2)
src=root/'desktop/src/preview'
dest=D/'v2/preview'
dest.mkdir(parents=True)
shutil.copyfile(D/"probe.rs",dest.parent/"probe.rs")
shutil.copyfile(src/'scene.rs',dest/'scene.rs')
shutil.copytree(src/'scene',dest/'scene')
o=dest/'scene/orthographic.rs'
with o.open('a') as f:
    f.write('\n'+(D/'survey2.rs').read_text())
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
run('probe2-compile',cmd+['probe.rs','-o','survey2'],dest.parent)
record('survey executable '+digest(dest.parent/'survey2'))
check(.01)
run('probe2',guard+['./survey2'],dest.parent)
check(.01)
