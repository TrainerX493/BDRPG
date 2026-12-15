import hashlib,json,sys
from pathlib import Path
from subprocess import check_output

def blobs(root,pin,base):
    files = {str(path.relative_to(root)):path for path in root.rglob('*') if path.is_file()}
    rows = check_output(['git','ls-tree','-r',pin+':'+base],text=True)
    git = {entry.split('\t')[1]:entry.split()[2] for entry in rows.splitlines()}
    assert files.keys() == git.keys(), (files.keys()^git.keys())
    for name, path in files.items():
        data = path.read_bytes()
        assert hashlib.sha1(b'blob %d\0'%len(data)+data).hexdigest()==git[name],name
    print(pin,base,len(files),'blobs matched')
    contents=json.loads((root/'proof-hashes.json').read_text())['contents_sha256']
    assert set(contents)==set(files)-{'proof-hashes.json'}
    for name,sha in contents.items():
        assert hashlib.sha256(files[name].read_bytes()).hexdigest()==sha,name
    print(len(contents),'listed SHA256 entries matched')

def trace(root):
    saved = json.loads((root/'replay-fixture/copy-tour-trace.json').read_text())
    lines=saved['line_strings']
    digest=hashlib.sha256(('\n'.join(lines)+'\n').encode()).hexdigest()
    assert digest==saved['original_jsonl_sha256'] and len(lines)==55
    actor_ids=(1,2,2,2,3,2,1)
    delta=[]
    for num,line in enumerate(lines):
        frame=json.loads(line)
        assert frame['frame']==num
        actor=frame['actor']
        node=actor_ids[(num+8)//9]
        assert actor['node']==node
        x,y,z=actor['center_m']
        assert (x,z)==(1.,3.-2*node)
        def support(z):return min(0.3,max(0.,0.075*(1.25-z)))
        delta.append(abs(y-support(z)))
        xx,yy,zz=frame['camera']['eye_m']
        assert xx==1. and -3.<=zz<=1.
        if num%9==0:
            assert zz==z
        delta.append(abs(yy-1.65-support(zz)))
    assert max(delta)<1e-14
    print('copy trace',digest,'actor stops',actor_ids,'max support error (m)',max(delta))

if __name__=='__main__':
    r=Path(sys.argv[1])
    blobs(r,'9cd3ec06b4815c4616c8fa468f91f7f4886279ab','pr-111')
    trace(r)
    if len(sys.argv)>2:
        blobs(Path(sys.argv[2]),'7f0ab37d5ad5e443a1184f64739165073f565b09','pr-111')
