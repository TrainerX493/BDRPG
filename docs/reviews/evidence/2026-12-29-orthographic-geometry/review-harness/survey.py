from control import *
check(1.5)
r=root/'desktop/target/release/build'
libs=list(r.glob('bdrpg/*/out/libbdrpg.rlib'))
lib,=libs
args=guard+['rustup','run','1.100.1','rustc','--edition=2021','--extern','bdrpg='+str(lib),str(D/'fixture.rs'),'-o',str(D/'fixture')]
for path in sorted(r.glob('*/*/out')):
    if any(path.glob('lib*.rlib')) or any(path.glob('lib*.so')):
        args.extend(['-L','dependency='+str(path)])
if not (D/'fixture').exists():
    run('fixture-compile',args)
record('fixture export exit 101 at fixture.rs:53 BeforeReplace ENOENT: Project::save requires existing directory. Creating new empty fixture directory, reusing the same compiled generator.')
(D/'project').mkdir()
run('fixture-export2',[str(D/'fixture'),str(D/'project')])
record('fixture source '+digest(D/'fixture.rs')+' executable '+digest(D/'fixture')+' project.json '+digest(D/'project/project.json'))
name='survey'
path=prepare(name,[])
p=path/ortho
with p.open('a') as out:
    out.write('\n#[cfg(test)]\n#[path = "survey.rs"]\nmod survey;\n')
for src,fn in [('probe.rs','survey.rs'),('project/project.json','survey.json')]:
    new=p.with_name(fn)
    shutil.copyfile(D/src,new)
    sp.run(['git','-C',path,'add','-N',str(new)],check=True)
patch=sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])
(D/(name+'.patch')).write_bytes(patch)
record('survey patch '+digest(D/'survey.patch'))
dest=path/'desktop/target'
run(name+'-init',guard+cargo+['check','--locked','--offline','-p','bdrpg','--lib','--target-dir',str(dest)],path)
seed(path,name)
check(1.2)
run(name+'-test',guard+cargo+['test','--release','--locked','--offline','--','--exact','preview::scene::orthographic::survey::surveyed_hall','--nocapture'],path/'desktop')
log=(D/'survey-test.log').read_text()
assert '1 passed; 0 failed' in log
for dep in ['bdrpg','editor-model','bdrpg-editor']:
    assert 'Compiling '+dep+' v0.1.0 ('+str(path) in log,dep
exe,=[p for p in dest.glob('release/build/bdrpg-editor/*/out/bdrpg_editor-*') if os.access(p,os.X_OK)]
record(f'survey executable {exe} {digest(exe)} {exe.stat().st_size} bytes')
