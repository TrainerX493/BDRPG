from gate import *
from progress import report
for name,args in [('continue',['projected','routing']),('long',[]),('launch',['before-a','after-a','before-b','after-b','before-c','after-c','before-d','after-d']),('wheel-run',[])]:
    record('begin '+name)
    p=sp.run([sys.executable,str(D/(name+'.py'))]+args,stdout=(D/(name+'-final.log')).open('x'),stderr=sp.STDOUT)
    record(f'{name} stage exit={p.returncode}')
    report()
    if p.returncode:sys.exit(p.returncode)
