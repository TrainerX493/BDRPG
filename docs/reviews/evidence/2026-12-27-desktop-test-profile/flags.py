import time,json,threading
from pathlib import Path

def monitor(cg,out,rid):
 ended=threading.Event()
 def record():
  seen=set()
  with (out/(rid+'.flags')).open('x') as f:
   while not ended.is_set():
    for pid in (cg/'cgroup.procs').read_text().split():
     if pid in seen:continue
     try:
      proc=Path('/proc')/pid
      if (proc/'comm').read_text().strip()!='rustc':continue
      args=(proc/'cmdline').read_bytes().decode().split('\0')
      if '--crate-name' not in args:continue
      name=args[args.index('--crate-name')+1]
      seen.add(pid)
      cats=('opt-level=','debug-assertions=','overflow-checks=','debuginfo=','incremental=')
      print(json.dumps([name,[s for s in args if s.startswith(cats)],'--test' in args]),file=f,flush=True)
     except (FileNotFoundError,ProcessLookupError):pass
    ended.wait(0.12)
 t=threading.Thread(target=record,daemon=True)
 t.start()
 def finish():
  ended.set()
  t.join()
 return finish

