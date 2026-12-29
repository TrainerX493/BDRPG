import gate, json, re
from gate import *
from base import binary,prior,old,sha
from collections import Counter
def record(msg):
    s=datetime.datetime.now(datetime.UTC).isoformat(timespec='seconds')+' '+str(msg)
    with (D/'resume-progress.txt').open('a') as f:
        print(s,file=f,flush=True)
        os.fsync(f.fileno())
    print(s,flush=True)
gate.record=record
app=root/'desktop/target/release/bdrpg-editor'
fixture=D/'project/project.json'
routing=root.parent/'review-i395-e52c3371-routing'
tests=sum([(D/f'{n}-tests.txt').read_text().splitlines() for n in ['new','extended']],[])
def verify(p,hash):
    p=pathlib.Path(p)
    assert digest(p)==hash,p
    record(f'{p} {hash} {p.stat().st_size} bytes')
def live(gib):
    check(gib)
    data=json.loads(get('gh','api','repos/TrainerX493/BDRPG/pulls/396','--jq','[.draft,.state,.user.login,.head.ref,.head.sha,.base.sha,.body|.]'))
    assert data[:6]==[True,'open','TrainerX493','codex/i395-geometry-navigation',head,master] and 'Second Lead manages' in data[-1],data[:6]
    record('draft TrainerX493 Second Lead '+data[3])
    assert get('rustup','run','1.100.1','rustc','-V').startswith('rustc 1.100.1 ')
    assert os.getenv('CARGO_BUILD_JOBS')=='4' and os.getenv('CARGO_NET_OFFLINE')=='true'
    assert not any(k.startswith('CARGO_') and k not in ['CARGO_HOME','CARGO_BUILD_JOBS','CARGO_NET_OFFLINE'] for k in os.environ)
def control(name,patch,hash):
    path=root.parent/('review-i395-e52c3371-'+name)
    assert get('git','-C',path,'rev-parse','HEAD')==trial
    assert not get('git','-C',path,'ls-files','--others','--exclude-standard')
    p=D/(name+'.patch')
    verify(p,patch)
    assert sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])==p.read_bytes()
    b,=[b for b in path.glob('desktop/target/release/build/bdrpg-editor/*/out/bdrpg_editor-*') if os.access(b,os.X_OK)]
    verify(b,hash)
    assert trial.encode() in b.read_bytes() and b.stat().st_nlink==1
    return b
def route():
    b=control('routing','db413feac2b4a7d3e7a779f0fcddf4877303ed6e469b145bd80435a8d8605818','8237e3242b4e9652395a28e2c71f48efb877bec349c972130a7dd9687b57d11d')
    assert b.stat().st_size==116195504
    return b
def inputs():
    for b,rev,h in [(app,trial,'f79c07accb65761fa99ed13e15319fc9714c113a6c7115e344e12d915083dce6'),(binary,sha,'e628e3d20d9140bca33810051a3291ad634f4f5e57b30fd267d752b5a349c7d8')]:
        verify(b,h)
        assert rev.encode() in b.read_bytes()
        assert any('BDRPG_COMMIT='+rev in p.read_text() and 'BDRPG_DIRTY=false' in p.read_text() for p in b.parent.glob('build/bdrpg-editor/*/run/stdout'))
    assert not get('git','-C',old,'status','--porcelain') and get('git','-C',old,'rev-parse','HEAD')==sha
    diff=get('git','diff','--name-status',sha,master).splitlines()
    assert len(diff)==442 and all(all(x.startswith('docs/reviews/') for x in l.split('\t')[1:]) for l in diff)
    def libs(b):return {pathlib.Path(s).resolve() for s in get('ldd',b).split() if s.startswith('/')}
    lib=libs(binary)
    assert lib==libs(app)
    for line in (prior/'base.log').read_text().splitlines()[-13:]:
        path,checksum=line.split()
        if path.startswith('/'):
            verify(path,checksum)
            lib.remove(pathlib.Path(path))
        else:
            for repo in [old,root,routing]:
                assert digest(repo/path)==checksum
            record(path+' '+checksum)
    assert not lib
    for p in [fixture,prior/'project/project.json']:
        verify(p,'79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819')
    assert digest(D/'fixture.rs')==digest(prior/'fixture.rs')
    assert 'release exit=0' in (prior/'progress.txt').read_text() and digest(binary) in (prior/'binary.log').read_text()
    record('442 docs/reviews only, runtime and build inputs match, synthetic fixture verified')
def audit():
    live(.6)
    inputs()
    verify(D/'routing-build.log','3c8e25d8c406dc67e0516bd6044f3fb5bb220bb75e7bb64369abe277943abcff')
    verify(D/'release-units.sha256','d9a66d4aad03ba13622063c332070db89ea3c38b0fd0b100493d7f00cc043a3f')
    route()
    control('projected','905e4a0daa3ba75902b18100eb3b9e4ef671d6d8f14209eb057138fd7ba2f8c9','7d9b69eb3c47009b525aaf9de93b373b22ec1bd5ed6ef27d4e7547a5902660b7')
    assert len(tests)==12
    for i,t in enumerate(tests,1):
        assert (D/'verify.log').read_text().splitlines().count('test '+t+' ... ok')==1,t
        if i<=5 or i==9:
            log=(D/f'projected-{i:02}.log').read_text()
            assert 'test '+t+' ... FAILED' in log and '1 failed' in log
    for p in ['verify.log','progress.txt','review-report.md','manager-parked.md','prompt.txt','new-tests.txt','extended-tests.txt','release.log','probe2.log','native.py','wheel.py','long.py']:
        record(p+' '+digest(D/p))
    units=(D/'release-units.sha256').read_text().splitlines()
    assert len(units)==4426
    for line in units:
        hash,rel=line.split()
        a,b=[repo/'desktop/target/release/build'/rel for repo in [root,routing]]
        assert not a.is_symlink() and not b.is_symlink() and a.stat().st_ino!=b.stat().st_ino and a.stat().st_nlink==b.stat().st_nlink==1
        assert digest(a)==hash==digest(b),rel
    record('4426 matched registry files, distinct private inodes; prior 12 positives and six projected negatives checked')
def seal():
    live(.6)
    b=route()
    run('resume-routing-warm',guard+cargo+['test','--release','--locked','--offline','--no-run'],routing/'desktop')
    assert b==route()
    assert 'Finished ' in (D/'resume-routing-warm.log').read_text()
def rows():
    for i in [6,7,8,10,11,12]:
        check(.04)
        b=route()
        t=tests[i-1]
        label=f'routing-{i:02}'
        run(label,guard+['timeout','45',str(b),'--exact',t,'--nocapture'],routing/'desktop',101)
        out=(D/(label+'.log')).read_text()
        assert '1 failed' in out and 'test '+t+' ... FAILED' in out
        record(label+' '+out.split('panicked at ')[1].split('note: run with')[0][:400])
if __name__=='__main__':
    for item in sys.argv[1:]:globals()[item]()
