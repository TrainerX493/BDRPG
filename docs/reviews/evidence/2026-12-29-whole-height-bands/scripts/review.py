import guarded_review as g, pathlib as p, subprocess as s, os, json, hashlib, shutil, re, sys, difflib, io, tarfile
o=p.Path(__file__).resolve().parent
w=g.CACHE/'worktrees/review-i329-e36f118e-primary'
d=o/'debug-target'
b='35529d274d14f47d0219c3b05956bdbf97dd29a4'
t='92196f963261cfbfe3acf29f0712be478b8b310e'
head='e36f118eb2cff81fa65ed2c50603a561a6ee7310'
def sha(path):
    with path.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
def refs(label):
    g.execute(o,label,['git','ls-remote','origin','refs/heads/master','refs/pull/386/head','refs/pull/386/merge'],w,g.env())
    assert (o/(label+'.log')).read_text().split()==[b,'refs/heads/master',head,'refs/pull/386/head',t,'refs/pull/386/merge']
    assert not s.check_output(['git','status','--porcelain'],cwd=w)
    assert s.check_output(['git','show','-s','--format=%P %T',t],cwd=w,text=True).split()==[b,head,'05340c9a23ed06dfd1f140af204771d452b21d4d']
def tests():
    return [x[:-6] for x in (o/'list.log').read_text().splitlines() if x.endswith(': test')]
def focus():
    names=json.loads((o/'inventory.json').read_text())
    listed=tests()
    assert all(sum(n.endswith('::'+k) for n in listed)==1 for k in names)
    guards=r'workspace::tests::(pending|compare|selection)::|workspace::elevation::tests::|dialogs::wall_height::tests::|paint_elevation|brush_precision|brush_drag|brush_focus|elevation_stepper|floor_same|floor_native_and_deferred|native_floor_preedit|floor_focused|numeric_draft::|::inspect::|^inspect::|^compare::|^canvas::|^capture::'
    focus=[n for n in listed if n.split('::')[-1] in names or re.search(guards+'|^dialogs::wall_height::|^input::|^focus_keys::',n)]
    (o/'focused.names').write_text('\n'.join(focus)+'\n')
    g.cargo(o,'focused',w,d,['test','--locked','--offline','--','--exact','--test-threads=2']+focus)
    passed=re.findall(r'^test (.*) \.\.\. ok$',(o/'focused.log').read_text(),re.M)
    assert sorted(passed)==sorted(focus)
    g.log(o,f'All {len(focus)} focused tests including {len(names)} inventory tests passed')
def clone(label,src,dest):
    assert not dest.exists() and not src.is_symlink()
    assert not any(x.is_symlink() for x in src.rglob('*'))
    g.execute(o,label,['cp','-a','--reflink=always',str(src),str(dest)],w,g.env())
    assert (src/'build').stat().st_ino!=(dest/'build').stat().st_ino
def specimen(name,edits,filters,probe=False,resume=False):
    g.slot(o)
    root=o/name
    src=root/'src'
    dest=root/'target'
    if not resume:
        src.mkdir(parents=True)
        prepare(name,edits,src,root,dest,probe)
    else:
        assert (dest/'debug/build').stat().st_ino!=(d/'debug/build').stat().st_ino
        g.log(o,name+' resumed after clone verification corrected for Cargo build layout')
    finish(name,src,dest,root,filters,probe)
def prepare(name,edits,src,root,dest,probe):
    g.execute(o,name+'-archive',['git','archive','--format=tar','-o',str(root/'tree.tar'),head,'Cargo.toml','Cargo.lock','rust-toolchain.toml','src','crates','fixtures','desktop'],w,g.env())
    with tarfile.open(root/'tree.tar') as f:f.extractall(src,filter='data')
    g.log(o,name+' tree.tar '+sha(root/'tree.tar'))
    patch=''
    for file,changes in edits.items():
        path=src/'desktop/src'/file
        before=after=path.read_text()
        for old,new in changes:
            assert after.count(old)==1,(name,file,old,after.count(old))
            after=after.replace(old,new)
        path.write_text(after)
        patch+=''.join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),'a/desktop/src/'+file,'b/desktop/src/'+file))
    (root/'change.patch').write_text(patch)
    g.log(o,name+' '+('setup only' if probe else 'control')+' patch '+sha(root/'change.patch'))
    dest.mkdir()
    clone(name+'-seed',d/'debug',dest/'debug')
def finish(name,src,dest,root,filters,probe):
    g.cargo(o,name+'-clean',src,dest,['clean','--offline','--locked','-p','bdrpg-editor'])
    g.cargo(o,name+'-build',src,dest,['test','--offline','--locked','--no-run'])
    log=(o/(name+'-build.log')).read_text()
    assert 'Compiling bdrpg-editor' in log
    bin=p.Path(re.search(r'Executable unittests src/main.rs \(([^)]+)\)',log)[1])
    assert bin.is_relative_to(dest)
    g.log(o,name+' test executable '+sha(bin))
    target=[n for n in tests() if any(re.search(f,n) for f in filters)] if not probe else filters
    assert target
    rc=g.execute(o,name+'-run',[str(bin),'--exact','--nocapture','--test-threads=1',*target],src/'desktop',g.env(),guard=True,expect=(0,) if probe else (0,101),check_slot=True)
    output=(o/(name+'-run.log')).read_text()
    assert 'test result:' in output
    failed=output.split('failures:\n')[-1].split('test result:')[0].split() if rc else []
    passed=[n for n in target if n not in failed] if probe and rc==0 else re.findall(r'^test (\S+) \.\.\. ok',output,re.M)
    assert len(failed)+len(passed)==len(target),(name,len(failed),len(passed),len(target))
    if not probe:
        assert len(failed)==output.count('panicked at '),name
        g.log(o,name+' intended failure candidates '+str(failed)+' survivors '+str(passed))
    (root/'result.json').write_text(json.dumps(dict(exit=rc,failed=failed,passed=passed,invoked=target,exe_sha=sha(bin)),indent=2))
if __name__=='__main__':focus()
