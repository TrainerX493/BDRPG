from gate import *
import json
name=sys.argv[1]
side,pattern=name.split('-')[:2]
size,scale={'a':('1280x720','1'),'b':('1280x720','1.5'),'c':('1366x768','1'),'d':('1366x768','1.5')}[pattern]
check(0.45)
assert sp.run(['pgrep','-x','sway|bdrpg-editor']).returncode==1
app=(pathlib.Path('<worktrees>/review-i155-cd58a29-trial') if side=='before' else root)/'desktop/target/release/bdrpg-editor'
assert digest(app)==('6e9082cca79a06ce6df978c2e110e3118d057b671986befaaa41d328ca479f97' if side=='before' else (D/'binary.log').read_text().split()[0])
assert digest(D/'project/project.json') in (D/'progress.txt').read_text()
cmd=guard+['tools/native-check.py',str(app),str(D/'project'),str(D/name),'--size',size,'--scale',scale,'--steps',str(D/'native.py'),'--limit','1800','--','--view','0.5,0,28']
run(name,cmd)
data=json.loads((D/name/'result.json').read_text())
assert data['status']=='passed' and data['reason'] is None
record(f'{name} {data}')
