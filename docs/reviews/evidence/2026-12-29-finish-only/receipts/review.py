import sys, os, subprocess as sp, pathlib, datetime, shutil, hashlib, tomllib, re, shlex, time, json
P=pathlib.Path
O=P(__file__).resolve().parent
C=O.parent
H=C/'worktrees/review-i334-f7b7866a-primary'
B=C/'worktrees/review-i334-f7b7866a-base'
T=C/'worktrees/review-i334-f7b7866a-trial'
D=O/'debug'
R=O/'root'
G='systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 --'.split()
rust='rustup run 1.100.1 cargo'.split()
base='005b4cf9f46a5f7132a005a1939452ed368b5b4e'
head='f7b7866a92fd077ee574c5138a5aa59690548ab6'
trial='0a0fb1a94e50767bae321ae9aee9954897c6733b'
tree='d552eebf78df8374eb6169190735937c07f16cb8'
def record(s):
    with (O/'progress.txt').open('a') as f: print(datetime.datetime.now().isoformat(),s,file=f,flush=True)
def guard():
    procs=sp.check_output(['ps','-eo','comm='],text=True).splitlines()
    active=set(procs)&{'cargo','rustc','clippy-driver'}
    free=shutil.disk_usage(O).free
    record(f'guard free={free} active={active}')
    if active or free<6*1024**3: raise SystemExit('STOP guard '+str(active)+' '+str(free))
def run(name,cmd,cwd=H,target=None,expected=0):
    guard()
    args=shlex.split(cmd) if isinstance(cmd,str) else list(map(str,cmd))
    env=os.environ.copy()
    if target: env['CARGO_TARGET_DIR']=str(target)
    desc=f'{cwd} target={target} {shlex.join(args)}'
    record(name+' '+desc)
    path=O/(name+'.log')
    with path.open('x') as f:
        print(desc,file=f,flush=True)
        status=sp.run(args,cwd=cwd,env=env,stdout=f,stderr=sp.STDOUT).returncode
        print('exit',status,file=f)
    record(f'{name} exit={status} free={shutil.disk_usage(O).free} sha256={sha(path)}')
    if expected!=status: raise SystemExit(f'{name} exit {status}')
    return path.read_text()
def sha(p): return hashlib.file_digest(P(p).open('rb'),'sha256').hexdigest()
def refs(name):
    s=run(name,'git ls-remote origin refs/heads/master refs/pull/389/head refs/pull/389/merge')
    assert s.splitlines()[1:-1]==[base+'\trefs/heads/master',head+'\trefs/pull/389/head',trial+'\trefs/pull/389/merge']
    assert sp.check_output(['git','log','-1','--format=%H %T %P',trial],cwd=H,text=True).strip()==f'{trial} {tree} {base} {head}'
def check(name,cwd,rev):
    s=run(name+'-rev','git log -1 --format="%H %T %P"',cwd)
    assert s.splitlines()[1].split()[0]==rev
    if rev!=base: assert s.splitlines()[1].split()[1]==tree
    assert len(run(name+'-status','git status --porcelain=v1',cwd).splitlines())==2
def seed(name,src,dest):
    guard()
    packages={p['name'] for p in tomllib.loads((H/'desktop/Cargo.lock').read_text())['package'] if p.get('source','').startswith('registry+')}
    assert not packages&{'bdrpg','editor-model','bdrpg-editor'}
    dirs=sorted(p for p in src.iterdir() if p.name in packages)
    assert len(dirs)>300
    dest.mkdir(parents=True)
    for p in dirs:
        assert p.is_dir() and not p.is_symlink()
        assert not any(q.is_symlink() or (q.is_file() and q.stat().st_nlink!=1) for q in p.rglob('*')),p
    run(name,['cp','-a','--reflink=always',*dirs,dest])
    assert sorted(d.name for d in dest.iterdir())==[d.name for d in dirs]
    for d in dest.iterdir():
        assert not any(q.is_symlink() or (q.is_file() and q.stat().st_nlink!=1) for q in d.rglob('*')),d
    record(f'{name} {len(dirs)} registry dirs, no links')
def cargo(name,cmd,desktop=False,target=None,cwd=H,expected=0):
    return run(name,G+rust+cmd.split(),cwd/'desktop' if desktop else cwd,target or (D if desktop else R),expected)
def preflight():
    refs('refs-start')
    check('head-start',H,head)
    run('rust','rustup run 1.100.1 rustc -Vv')
    run('fixture-sha','sha256sum -c SHA256SUMS',O/'native-scaffold')
    run('seed-inputs','git diff --exit-code 72ccd552 HEAD -- Cargo.lock desktop/Cargo.lock rust-toolchain.toml Cargo.toml desktop/Cargo.toml')
    for name,desktop in [('root',False),('desktop',True)]:
        cargo(name+'-fmt','fmt '+('' if desktop else '--all ')+'-- --check',desktop)
    for p in ['bdrpg','editor-model']:
        cargo(p+'-check','check --locked --offline -p '+p+' --all-targets')
    cargo('model-tests','test --locked --offline -p editor-model --test session')
    seed('debug-seed',C/'review-i333-72ccd552-full/debug/debug/build',D/'debug/build')
    for mode,extra in [('default',''),('remote',' --features remote')]:
        cargo('desktop-check-'+mode,'check --locked --offline --all-targets'+extra,True)
    os.environ.update(CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0')
    record('desktop tests use CI dev debug=0 incremental=0')
    cargo('desktop-tests','test --locked --offline finish_only',True)
if __name__=='__main__': globals()[sys.argv[1]]()
