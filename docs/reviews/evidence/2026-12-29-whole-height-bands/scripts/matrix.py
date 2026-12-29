from review import *
inventory=json.loads((o/'inventory.json').read_text())
matrix={n:dict(source=f,clean=[test for test in tests() if test.endswith('::'+n)][0],controls=[]) for n,f in inventory.items()}
for root in sorted(o.iterdir()):
    if not (root/'change.patch').exists() or root.name=='probe':continue
    result=json.loads((root/'result.json').read_text())
    log=(o/(root.name+'-run.log')).read_text()
    for n in result['failed']:
        name=n.split('::')[-1]
        if name not in matrix:continue
        assert n+' ... ok' in (o/'focused.log').read_text()
        m=re.search(r"thread '"+re.escape(n)+r"' .*?panicked at (src/[^\n]+):\n(.*?)\n(?:note:|FAILED|\n)",log,re.S)
        assert m,n
        assert 'assertion' in m[2] or 'No nodes found' in m[2] or m[2].startswith(('fixture --compare','["Active ·')),m[2][:200]
        matrix[name]['controls'].append(dict(specimen=root.name,patch=sha(root/'change.patch'),location=m[1],assertion=m[2][:450]))
for n,item in matrix.items():
    print(n[:34],','.join(k['specimen'] for k in item['controls']))
assert all(item['controls'] for item in matrix.values())
(o/'matrix.json').write_text(json.dumps(matrix,indent=2))
g.log(o,f'Assertion matrix {len(matrix)} affected tests, {sum(len(x["controls"]) for x in matrix.values())} failures, sha256 {sha(o/"matrix.json")}')
