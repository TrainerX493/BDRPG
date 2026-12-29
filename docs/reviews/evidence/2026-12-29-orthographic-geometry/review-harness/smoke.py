from gate import *
import json
check(.4)
assert sp.run(['pgrep','-x','sway|bdrpg-editor']).returncode==1
assert digest(root/'desktop/target/release/bdrpg-editor')==(D/'binary.log').read_text().split()[0]
assert digest(D/'project/project.json')=='79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819'
run('smoke',guard+['tools/native-check.py','desktop/target/release/bdrpg-editor',str(D/'project'),str(D/'smoke')])
status=json.loads((D/'smoke/result.json').read_text())
assert status['status']=='passed' and status['reason'] is None
record('Final stock native smoke '+str(status))
