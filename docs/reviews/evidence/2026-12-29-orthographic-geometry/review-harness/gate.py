import hashlib, os, pathlib, subprocess as sp, sys, time, shutil, datetime
D=pathlib.Path(__file__).parent
root=pathlib.Path.cwd()
master,head,trial='065d31dfa7b3eae55f0fbb83a0dd055b14f4d2e3 49bea9ff3b14d044bf205791231cc466513537ce c03094893d09de3c11d201a1580bfcc394285140'.split()
def record(msg):
    p=D/'progress.txt'
    t=p.with_suffix('.tmp')
    s=datetime.datetime.now(datetime.UTC).isoformat(timespec='seconds')+' '+str(msg)
    t.write_text((p.read_text() if p.exists() else '')+s+'\n')
    t.replace(p)
    print(s,flush=True)
def get(*args):
    return sp.check_output(args,text=True).strip()
def free():
    return shutil.disk_usage(D).free
def check(gib):
    live=get('git','ls-remote','origin','refs/heads/master','refs/pull/394/merge','refs/pull/394/head')
    assert [l.split()[0] for l in live.splitlines()]==[master,head,trial],live
    assert get('git','log','-1','--format=%H %P %T')==f'{trial} {master} {head} d7194086634c2687321f4cd4aa617ad41d70f07e'
    assert not get('git','status','--porcelain')
    assert sp.run(['pgrep','-x','cargo|rustc|clippy-driver|bdrpg-editor']).returncode==1
    assert free()>(6+gib)*2**30,(free(),gib)
    record(f'refs {live.split()} clean; free {free()} forecast {gib} GiB above 6 GiB floor')
def run(name,cmd,cwd=root,expect=0):
    start=time.monotonic()
    record(f'{name} cwd={cwd} {cmd} free={free()}')
    low=free()
    with (D/(name+'.log')).open('x') as f:
        proc=sp.Popen(cmd,cwd=cwd,stdout=f,stderr=sp.STDOUT)
        while proc.poll() is None:
            low=min(low,free())
            if low<=6*2**30:
                record(f'{name} interrupted disk floor {low}')
                proc.terminate()
                sys.exit(1)
            time.sleep(.5)
    record(f'{name} exit={proc.returncode} duration={time.monotonic()-start:.1f}s minfree={low} free={free()}')
    if proc.returncode!=expect: sys.exit(1)
guard=['systemd-run','--user','--scope','-p','MemoryMax=6G','-p','MemorySwapMax=0','--']
cargo=['rustup','run','1.100.1','cargo']
def digest(path):
    with open(path,'rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
if __name__=='__main__':
    assert 'TMPDIR' not in os.environ
    assert not any(k.startswith('CARGO_') and k not in ['CARGO_HOME','CARGO_BUILD_JOBS','CARGO_NET_OFFLINE'] for k in os.environ)
    tests=(D/'new-tests.txt').read_text().splitlines()
    assert len(set(tests))==12
    for p in sorted(D.glob('ci-*.log')):
        lines=p.read_text().splitlines()
        sha=trial if '-pr.' in p.name else head
        assert any('actions/checkout@' in l and l.endswith(sha) for l in lines)
        assert any('1.100.1-x86_64-unknown-linux-gnu (overridden' in l for l in lines)
        if 'desktop' in p.name:
            for step,count in [('Run cargo test --locked',648),('Run cargo test --locked --features remote',654)]:
                ls=[l for l in lines if l.split('\t')[1]==step]
                assert any(f'test result: ok. {count} passed; 0 failed; 0 ignored' in l for l in ls)
                for t in tests: assert sum(l.endswith('test '+t+' ... ok') for l in ls)==1,t
            for step in ['Run cargo clippy --locked --all-targets -- -D warnings','Run cargo clippy --locked --all-targets --features remote -- -D warnings','Run cargo build --locked']:
                assert any(step in l and 'Finished `dev` profile' in l for l in lines)
        else:
            assert any('verify: all steps passed' in l for l in lines)
            assert any('Run npx playwright test' in l and '3 passed (' in l for l in lines)
        record(f'{p.name} sha256={digest(p)} checkout={sha} pin verified '+('default 648 remote 654 named 12/12 both, dev Clippy both + build' if 'desktop' in p.name else 'verify and 3 Chromium'))
    assert not (root/'desktop/target').exists()
    record(get('rustup','run','1.100.1','rustc','-Vv')+' lock '+digest('desktop/Cargo.lock'))
    check(2.5)
    run('fmt',cargo+['fmt','--','--check'],root/'desktop')
    for name,opts in [('default',[]),('remote',['--features','remote'])]:
        check(2.5 if not opts else 1)
        run(name,guard+['env','CARGO_TARGET_DIR='+str(D/'type')]+cargo+['check','--locked','--offline','--all-targets']+opts,root/'desktop')
    check(4)
    run('release',['tools/build-desktop.sh'])
    b=root/'desktop/target/release/bdrpg-editor'
    log=(D/'release.log').read_text()
    receipt=f'{digest(b)} size={b.stat().st_size} compiled={log.count("Compiling ")}\n'+get('ldd',str(b))+'\n'+get('du','-sh','desktop/target')+'\n'
    assert trial.encode() in b.read_bytes()
    for p in b.parent.glob('build/bdrpg-editor/*/run/stdout'):
        receipt+=p.read_text()
    assert 'BDRPG_COMMIT='+trial in receipt and 'BDRPG_DIRTY=false' in receipt
    (D/'binary.log').write_text(receipt)
    record(receipt)
    check(1.5)
    run('verify',guard+['rustup','run','1.100.1','tools/verify-desktop.sh'])
    log=(D/'verify.log').read_text().splitlines()
    for t in tests: assert sum(l.endswith('test '+t+' ... ok') for l in log)==1,t
    record('stock release 12/12 named + '+str([l for l in log if 'test result:' in l]))

