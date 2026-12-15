from pathlib import Path
import subprocess as sp, hashlib as hs, json,sys,re
root=Path(sys.argv[1])
for tag,pin in [('r5','1f85bb138a3dc1066eb10262e133642300a46e57')]:
    folder=root/tag/'asset'
    manifest=folder/'proof-hashes.json'
    files=json.loads(manifest.read_bytes())['contents_sha256']
    raw=sp.check_output(['git','ls-tree','-r',pin+':pr-111']).decode().splitlines()
    git={s[1]:s[0].split()[-1] for s in (row.split('\t') for row in raw)}
    assert set(files)|{'proof-hashes.json'}==set(git)=={str(p.relative_to(folder)) for p in folder.rglob('*') if p.is_file()}
    for name,oid in git.items():
        b=(folder/name).read_bytes()
        assert hs.sha1(f'blob {len(b)}\0'.encode()+b).hexdigest()==oid
        if name!='proof-hashes.json':assert hs.sha256(b).hexdigest()==files[name]
    body=(root/tag/'body.md').read_text()
    print(tag,'verified',len(git),'blobs',len(files),'manifest entries',hs.sha256(manifest.read_bytes()).hexdigest(),len(list(folder.glob('*/report.html'))),'reports',len(list(folder.glob('*/after/*.png'))),'pairs',body.count(pin),'pin occurrences')
    print('body',hs.sha256(body.encode()).hexdigest())
for row in (root/'review-evidence/r1d/independent-ui/native.sha256').read_text().splitlines():
    h,name=row.split(maxsplit=1)
    assert hs.sha256((root/'r5/asset/r1d-ui-original'/name).read_bytes()).hexdigest()==h
print('R1d native preserved')
