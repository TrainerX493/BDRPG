"""Verify the frozen synthetic package, optionally against captured input and tour runs."""
from pathlib import Path
from html.parser import HTMLParser
import sys,hashlib,json,re
from urllib.parse import urlsplit,unquote
p=Path(sys.argv[1]).resolve()
pin='72f560a8baf9d688a2df46c9c8addd174a708290db271934b0e695b9c7c2390d'
commit='93214a759533bf41c9a6a41634b189c5d354b4a8'
tree='94fadb1f4444e45d3e0fad0a976aa14d4ef9d8ac'
exe='ef600767ee586d192a50c6aa5579ce8f97c3ceb1d77820b3e4205bba50a2d16a'
def digest(x):
    return hashlib.sha256(x).hexdigest()
def load(path):
    return json.loads(path.read_bytes())
m=p/'proof-hashes.json'
assert digest(m.read_bytes())==pin
h=load(m)
assert h['build']=={'head':commit,'tree':tree,'binary_sha':exe} and h['final']
all_files=[x for x in p.rglob('*') if x.is_file()]
assert all(not x.is_symlink() for x in p.rglob('*'))
assert len(all_files)==692 and sum(x.stat().st_size for x in all_files)==41647588
assert {str(x.relative_to(p)):digest(x.read_bytes()) for x in all_files if x!=m}==h['contents_sha256']
print(pin,'692 files; 41647588 bytes; exact inventory.')
def resolve(where,relative):
    f=urlsplit(relative)
    assert not f.netloc and not f.scheme and not f.path.startswith('/')
    t=(where/unquote(f.path)).resolve()
    assert t.is_relative_to(p) and t.exists(),(where.name,relative)
    return t
def image(where,relative,sha):
    t=resolve(where,relative)
    assert h['contents_sha256'][str(t.relative_to(p))]==sha
    assert t.read_bytes().startswith(bytes.fromhex('89504e470d0a1a0a'))
class Links(HTMLParser):
    def handle_starttag(self,tag,attrs):
        for k,v in attrs:
            if k in ['href','src'] and v:
                resolve(self.folder,v)
                self.seen+=1
html,md,aliases,total,reports=0,0,0,0,0
after={}
for f in sorted(p.glob('*/manifest.json')):
    a=load(f)
    assert commit in a['after'], f.parent.name
    report=f.parent/'report.html'
    parser=Links()
    parser.seen=0
    parser.folder=f.parent
    parser.feed(report.read_text())
    html+=parser.seen
    reports+=1
    for pair in a['pairs']:
        total+=1
        for side in ['before','after']:
            image(f.parent,pair[side],pair[side+'SHA256'])
        after[f.parent.name+'/'+pair['id']]=pair['afterSHA256']
    print(f.parent.name,len(a['pairs']),'pairs')
for f in p.rglob('*.md'):
    for link in re.findall(r'\]\(([^)]+)\)',f.read_text()):
        resolve(f.parent,link)
        md+=1
for f in p.rglob('control-aliases.json'):
    for name,c in load(f).items():
        image(f.parent,c['image'],c['sha256'])
        aliases+=1
assert total==h['matched_pairs']==85 and reports==h['reports']==14 and len(after)==85
print(html,'HTML and',md,'Markdown targets resolved;',aliases,'control mappings verified.')
trace={}
for f in sorted(p.rglob('*-trace.json')):
    d=load(f)
    raw=('\n'.join(d['raw_lines'])+'\n').encode()
    assert digest(raw)==d['source_trace_sha256'] and len(raw.splitlines())==d['frames']
    trace[digest(raw)]=d['frames']
assert sum(trace.values())==585
print(len(trace),'unique traces;',sum(trace.values()),'frames reconstructed byte for byte.')
if len(sys.argv)>2:
    root=Path(sys.argv[2])
    native=set()
    ts=set()
    for name in ('first-click nudge ordered caret caret-controls pending-primary-exact pending-primary-inset pending-colors-on pending-invalid pending-same-band target-validated save-control save-sequence view-bands view-brush-verified grade-1x grade-1-5x side-primary side-1x short-wall legacy wall-contact raster').split():
        folder=root/('r8-'+name)
        a=load(folder/'complete.json') if (folder/'complete.json').is_file() else {}
        assert (a if 'pin' in a else load(folder/'run.json'))['pin']['binary_sha']==exe
        for x in folder.glob('*.png'):
            native.add(digest(x.read_bytes()))
        for t in folder.glob('*/trace.jsonl'):
            ts.add(digest(t.read_bytes()))
            for x in t.parent.glob('*.png'):
                native.add(digest(x.read_bytes()))
    assert set(trace)==ts
    missing=[k for k,v in after.items() if v not in native]
    print(len(after)-len(missing),'after panels matched to run shots or tour images;',len(missing),'not found:',missing)

    assert not missing
