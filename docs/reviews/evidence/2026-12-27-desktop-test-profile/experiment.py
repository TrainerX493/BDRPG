import os,sys,time,datetime as dt,re,subprocess as sp,json,hashlib,signal,resource,threading
from pathlib import Path
p=Path(os.environ['SLOT'])
rid=sys.argv[1]
side,kind,*args,m=rid.split('-')
out=p/side
pin='1.100.1'
env=os.environ.copy()
assert not any(e in env for e in ['RUST_TEST_THREADS','BDRPG_REMOTE','RUSTFLAGS','CARGO_PROFILE_TEST_OPT_LEVEL'])
assert Path.cwd()==Path(os.environ['WT']+'-'+side)/'desktop'
assert Path(env['CARGO_TARGET_DIR'])==out/'target'
cg=Path('/sys/fs/cgroup'+Path('/proc/self/cgroup').read_text().strip().split(':')[-1])
def c(f):return (cg/f).read_text().strip()
assert c("memory.max")=="6442450944" and c("memory.swap.max")=="0"
others=[s for s in sp.check_output(['ps','-eo','comm='],text=True).splitlines() if re.match('^(cargo($|-)|rustc$|rustup$|rust-analyzer|bdrpg_editor|bdrpg-editor|clippy-driver|verify.sh|verify-desktop)',s)]
assert not others,others
stop=float((p/'clock').read_text())+5395
def utc():return dt.datetime.now(dt.timezone.utc).isoformat(timespec='milliseconds')
def mem():return int(re.search(r'MemAvailable:\s+(\d+)',Path('/proc/meminfo').read_text())[1])//1024
def sha(f):return hashlib.sha256(f.read_bytes()).hexdigest()
def clean(s):
 for a in 'PABQ':s=s.replace(env['WT']+'-'+a,'$WT-'+a)
 return s.replace(str(p),'$SLOT').replace(str(Path.home()),'$HOME')
def checkhead():
 assert sp.check_output(['git','rev-parse','HEAD'],text=True).strip()=='820464361b12afaa02ce9c1643847831160bc22f'
 if side not in ('P','Q'):assert not sp.check_output(['git','--no-optional-locks','status','--porcelain'])
 assert sha(Path('Cargo.lock'))=='53c3399424b46e2dd389e542f3a71de5d7973530d0dcd2411a839644aa90299e'
checkhead()
cmd=['rustup','run',pin,'cargo']
if side in ('B','Q'):cmd+=['--config',str(p/'B/test.toml')]
if kind=='fmt':cmd+=['fmt','--','--check']
else:
 cmd+=['check' if kind=='check' else 'test','--locked','--offline','--jobs','4']
 if m=='R':cmd+=['--features','remote']
 if kind=='check':cmd+=['--all-targets']
 if kind in ['prep','warm']:cmd+=['--no-run']
 if kind=='list':cmd+=['--','--list']
 names=json.loads((p/'shortlist.json').read_text())['exact'][1:3]
 if kind=='exact':cmd+=['--','--exact',names[int(args[0])-2]]
 if side in ('P','Q') and kind in ['full','exact']:
  env['BDRPG_MEASURE_DIR']=str(out/rid)
  (out/rid).mkdir()
ident=out/(m+'.id')
if kind not in ('prep','fmt','check'):
 record=json.loads(ident.read_text())
 exe=out/record['path']
 assert [exe.stat().st_ino,exe.stat().st_size,exe.stat().st_mtime_ns]==record['stat']
log=out/(rid+'.log')
times=out/(rid+'.events')
row=dict(id=rid,start=utc(),cmd=clean(' '.join(cmd)),free_mib=mem(),load1=os.getloadavg()[0],cpus=len(os.sched_getaffinity(0)),cpu_max=c("cpu.max"),memmax=c('memory.max'),swap=c('memory.swap.max'))
print('START',rid,utc(),round(stop-time.monotonic()),'s left',flush=True)
def timeout(sig,frame):
 row['timeout']=True
 try:os.killpg(child.pid,signal.SIGTERM)
 except ProcessLookupError:pass
if side=='B' and kind=='prep':
 from flags import monitor
 close_monitor=monitor(cg,out,rid)
else:
 close_monitor=lambda: None
buf=[]
with log.open('x') as f:
 signal.signal(signal.SIGALRM,timeout)
 assert stop-time.monotonic()>5
 start=time.monotonic_ns()
 row['unix_ns']=time.time_ns()
 child=sp.Popen(cmd,stdout=sp.PIPE,stderr=sp.STDOUT,start_new_session=True,env=env)
 signal.setitimer(signal.ITIMER_REAL,stop-time.monotonic()-1)
 for raw in child.stdout:
  stamp=time.monotonic_ns()-start
  line=clean(raw.decode(errors='replace'))
  f.write(line)
  if line.startswith(('test ','running ','     Running ','    Finished ')):buf.append([stamp,line.strip()])
 _,status,u=os.wait4(child.pid,0)
 elapsed=time.monotonic_ns()-start
 row['end_unix_ns']=time.time_ns()
 child.returncode=os.waitstatus_to_exitcode(status)
 signal.setitimer(signal.ITIMER_REAL,0)
close_monitor()
times.write_text(''.join(f'{t}\t{s}\n' for t,s in buf))
s=log.read_text()
row.update(end=utc(),wall=elapsed/1e9,cpu=u.ru_utime+u.ru_stime,rss=u.ru_maxrss,peak=int(c('memory.peak')),oom=int(re.search(r'(?m)^oom_kill (\d+)',c('memory.events'))[1]),exit=child.returncode,sha=sha(log),eventsha=sha(times),compiles=s.count('Compiling '),finished=re.findall(r'Finished .*?profile .*? in ([^\n]+)',s),results=re.findall(r'test result: .*',s))
with (p/'runs.jsonl').open('a') as f:print(json.dumps(row),file=f)
print('END',rid,utc(),round(row['wall'],3),row['exit'],row['finished'],row['results'],flush=True)
if child.returncode:print(s[-1700:]);sys.exit(1)
assert not row.get('timeout') and row['oom']==0
if kind in ('fmt','check'):sys.exit()
if kind=='prep':
 match=re.findall(r'Executable unittests .*? \((.+)\)',s)
 assert len(match)==1,match
 exe=Path(match[0].replace('$SLOT',str(p))).resolve()
 assert exe.is_relative_to(out/'target/debug') and exe.is_file() and exe.stat().st_nlink==1 and exe.name.startswith('bdrpg_editor-')
 ident.write_text(json.dumps(dict(path=str(exe.relative_to(out)),sha=sha(exe),stat=[exe.stat().st_ino,exe.stat().st_size,exe.stat().st_mtime_ns])))
 sys.exit()
assert not row['compiles'] and exe.name in s
inv=(p/(m+'.names')).read_text().splitlines()
if kind=='list':assert re.findall(r'(?m)^(\S+): test$',s)==inv
if kind in ('full','exact'):
 expected=inv if kind=='full' else [cmd[-1]]
 assert len(row['results'])==1 and f'ok. {len(expected)} passed; 0 failed; 0 ignored; 0 measured; {len(inv)-len(expected)} filtered out;' in s
 assert sorted(re.findall(r'(?m)^test (\S+) \.\.\. ok$',s))==sorted(expected)
 if side in ('P','Q'):
  for key in [2,3] if kind=='full' else [int(args[0])]:
   assert len((out/rid/str(key)).read_text().splitlines())==81

