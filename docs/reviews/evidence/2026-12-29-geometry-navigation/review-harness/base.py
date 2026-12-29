from gate import *
import json
prior=D.parent/'review-i393-49bea9ff-full'
old=root.parent/'review-i393-49bea9ff-trial'
sha='c03094893d09de3c11d201a1580bfcc394285140'
binary=old/'desktop/target/release/bdrpg-editor'
def baseline():
    assert get('git','-C',old,'rev-parse','HEAD')==sha and not get('git','-C',old,'status','--porcelain')
    assert digest(binary)=='e628e3d20d9140bca33810051a3291ad634f4f5e57b30fd267d752b5a349c7d8'
    assert sha.encode() in binary.read_bytes()
    diff=get('git','diff','--name-status',sha,master).splitlines()
    assert len(diff)==442 and all(all(x.startswith('docs/reviews/') for x in l.split('\t')[1:]) for l in diff)
    lines=[get('git','-C',old,'log','-1','--format=%H %P %T'),digest(binary)]
    for file in ['release.log','binary.log','progress.txt','base.log','fixture.rs']:
        lines.append(file+' '+digest(prior/file))
    assert 'release exit=0' in (prior/'progress.txt').read_text() and sha in (prior/'progress.txt').read_text()
    assert 'tools/build-desktop.sh' in (prior/'progress.txt').read_text()
    assert (prior/'release.log').read_text().count('Compiling ')==443
    assert 'rustc 1.100.1' in (prior/'release.log').read_text()
    assert digest(binary) in (prior/'binary.log').read_text()
    build=next(binary.parent.glob('build/bdrpg-editor/*/run/stdout')).read_text()
    assert 'BDRPG_COMMIT='+sha in build and 'BDRPG_DIRTY=false' in build
    lines.append(build)
    def libs(b):
        return {pathlib.Path(s).resolve() for s in get('ldd',b).split() if s.startswith('/')}
    lib=libs(binary)
    assert lib==libs(root/'desktop/target/release/bdrpg-editor')
    for line in (prior/'base.log').read_text().splitlines()[-13:]:
        path,checksum=line.split()
        if path.startswith('/'):
            assert digest(path)==checksum
            lib.remove(pathlib.Path(path))
        else:
            assert digest(old/path)==checksum==digest(root/path)
        lines.append(line)
    assert not lib
    p=prior/'project/project.json'
    assert digest(p)=='79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819'
    assert [m['name'] for m in json.loads(p.read_text())['maps']]==['Hall','Loft','Empty','Deck']
    (D/'project').mkdir()
    shutil.copyfile(p,D/'project/project.json')
    shutil.copyfile(prior/'fixture.rs',D/'fixture.rs')
    (D/'base-diff.txt').write_text('\n'.join(diff)+'\n')
    (D/'base.log').write_text('\n'.join(lines)+'\n')
    record('baseline validated '+sha+' clean embedded original commit; 442 docs/reviews paths, runtime library hashes matched; '+digest(binary)+' fixture '+digest(p))
if __name__=='__main__':
    check(.01)
    baseline()
