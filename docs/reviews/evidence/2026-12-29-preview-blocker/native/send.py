from pathlib import Path
import sys, time,json
name,idx,cmd=sys.argv[1:]
d=Path(__file__).parent
folder=d/name
assert (folder/'0-start.png').exists()
assert not (folder/('done-'+idx)).exists()
assert not (d/(name+'.cmd')).exists()
tmp=d/(name+'.pending')
tmp.write_text(json.dumps(json.loads(cmd)))
tmp.rename(d/(name+'.cmd'))
for _ in range(2400):
    result=json.loads((folder/'result.json').read_text())
    if (folder/('done-'+idx)).exists() or result['status']!='interrupted' or result['reason'].startswith('stopped'):
        print(result['status'],result['step'],result['reason'] if result['status']!='interrupted' else '')
        break
    time.sleep(.1)
