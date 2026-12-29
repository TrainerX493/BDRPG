from resume import *
check(.15)
assert not (D/'list.rs').exists() and not (D/'list-project').exists()
exec((D/'long.py').read_text().split('check(.1)\n')[1])
m=json.loads((D/'list-project/project.json').read_text())['maps']
assert len(m)==49 and m[:4]==json.loads(fixture.read_text())['maps']
