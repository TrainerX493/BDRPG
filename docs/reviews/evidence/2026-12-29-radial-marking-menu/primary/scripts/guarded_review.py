"""UNEXECUTED convenience scaffold, verify/choose commands independently.
Use a fresh review output directory and separate target per specimen. Not test evidence.
"""
import pathlib as p, subprocess as s, os, datetime, shlex, shutil, sys
PIN='1.100.1'
CACHE=p.Path.home()/'.cache/bdrpg'
GUARD=['systemd-run','--user','--scope','-p','MemoryMax=6G','-p','MemorySwapMax=0','--']
def env(target=None,debug=False):
    e=os.environ.copy()
    for k in ('CARGO_TARGET_DIR','CARGO_INCREMENTAL','CARGO_PROFILE_DEV_DEBUG','CARGO_PROFILE_RELEASE_INCREMENTAL','CARGO_PROFILE_RELEASE_OPT_LEVEL','CARGO_PROFILE_RELEASE_CODEGEN_UNITS','RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS'):
        e.pop(k,None)
    e.update(CARGO_HOME=str(CACHE/'cargo'),RUSTUP_HOME=str(CACHE/'rustup'),CARGO_BUILD_JOBS='4',CARGO_NET_OFFLINE='true')
    e['PATH']=e['CARGO_HOME']+'/bin:'+e['PATH']
    if target is not None:e['CARGO_TARGET_DIR']=str(p.Path(target).resolve())
    if debug:e.update(CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0')
    return e
def log(out,msg):
    with open(p.Path(out)/'progress.txt','a') as f:print(datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),msg,file=f)
def slot(out):
    proc=s.run(['pgrep','-ax','cargo|rustc|clippy-driver'],capture_output=True,text=True)
    if proc.returncode!=1:
        log(out,'Busy or process check unavailable: '+proc.stdout+proc.stderr)
        raise SystemExit('Do not overlap Cargo')
def execute(out,label,cmd,cwd,e,guard=False,expect=(0,),check_slot=False):
    out,cwd=p.Path(out),p.Path(cwd)
    if check_slot:slot(out)
    argv=(GUARD if guard else [])+list(cmd)
    log(out,f'{label} cwd={cwd} argv={shlex.join(argv)} start free={shutil.disk_usage(out).free}')
    with open(out/(label+'.log'),'xb') as f:
        rc=s.call(argv,cwd=cwd,env=e,stdout=f,stderr=s.STDOUT)
    log(out,f'{label} exit {rc} free={shutil.disk_usage(out).free}')
    if rc not in expect:raise SystemExit(rc or 2)
    return rc
def cargo(out,label,worktree,target,args,expect=(0,)):
    args=list(args)
    assert args and args[0] in ('fmt','check','clippy','test','clean')
    if args[0]!='fmt':assert '--locked' in args and '--offline' in args
    return execute(out,label,['rustup','run',PIN,'cargo']+args,p.Path(worktree)/'desktop',env(target,True),guard=True,expect=expect,check_slot=True)
def release(out,label,worktree):
    return execute(out,label,['tools/build-desktop.sh'],worktree,env(),check_slot=True)
def verify_desktop(out,label,worktree):
    return execute(out,label,['rustup','run',PIN,'tools/verify-desktop.sh'],worktree,env(),guard=True,check_slot=True)
