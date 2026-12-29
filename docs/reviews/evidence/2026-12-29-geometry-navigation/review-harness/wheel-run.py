from gate import *
import json
check(.15)
app=root/'desktop/target/release/bdrpg-editor'
assert digest(app)==(D/'binary.log').read_text().split()[0]
assert digest(D/'list-project/project.json') in (D/'progress.txt').read_text()
run('wheel',guard+['tools/native-check.py',str(app),str(D/'list-project'),str(D/'wheel'),'--steps',str(D/'wheel.py'),'--','--view','0.5,0,28'])
data=json.loads((D/'wheel/result.json').read_text())
record('wheel '+str(data))
assert data['status']=='passed' and data['reason'] is None
record('wheel saved '+digest(D/'wheel/project/project.json'))
check(.01)
