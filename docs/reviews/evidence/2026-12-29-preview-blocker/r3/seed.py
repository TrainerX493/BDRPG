from pathlib import Path
import hashlib,sys,tomllib,subprocess,os,json,shutil
trial=Path.cwd()
out=Path(__file__).parent
case=sys.argv[1]
wt=trial.parent/('review-i155-cd58a29-'+('r2-' if case=='obstruction' else 'r3-')+case)
def digest(p):
    with p.open('rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
src=trial/'desktop/target/release/build'
dst=wt/'desktop/target/release/build'
target=dst.parent.parent
assert (target/'CACHEDIR.TAG').read_text().startswith('Signature: 8a477f597d28d172789f06886806bc55')
assert (target/'debug').is_dir() and not target.is_symlink()
links={}
for child in target.rglob('*'):
    assert not child.is_symlink()
    if child.is_file() and child.stat().st_nlink>1:
        st=child.stat()
        links.setdefault((st.st_ino,st.st_nlink),[]).append(child)
assert all(len(items)==key[1] for key,items in links.items())
print('Cargo target',target,'internal hardlink groups',len(links))
assert not dst.parent.exists()
assert shutil.disk_usage(trial).free>9*2**30
assert not subprocess.check_output(['git','status','--porcelain'])
assert digest(trial/'desktop/target/release/bdrpg-editor')=='6e9082cca79a06ce6df978c2e110e3118d057b671986befaaa41d328ca479f97'
patch=out/(case+'.patch')
assert subprocess.check_output(['git','-C',wt,'diff','--no-ext-diff','HEAD'])==patch.read_bytes()
print('patch',digest(patch))
assert subprocess.check_output(['git','rev-parse','HEAD'])==subprocess.check_output(['git','-C',wt,'rev-parse','HEAD'])
for f in ['Cargo.lock','Cargo.toml','desktop/.cargo/config.toml','desktop/Cargo.lock','desktop/Cargo.toml','crates/editor-model/Cargo.toml','rust-toolchain.toml']:
    assert digest(trial/f)==digest(wt/f)
    print(f,digest(trial/f))
lock=tomllib.loads((trial/'desktop/Cargo.lock').read_text())
published={p['name'] for p in lock['package'] if p.get('source','').startswith('registry+') and 'checksum' in p}
local={p['name'] for p in lock['package'] if 'source' not in p}
assert local=={'bdrpg','editor-model','bdrpg-editor'}
assert not list(src.rglob('*.symlink'))
files=[]
for p in sorted(src.iterdir()):
    if p.name in local:continue
    assert p.name in published and p.is_dir() and not p.is_symlink(),p
    for child in p.rglob('*'):
        assert not child.is_symlink(),child
        if child.is_file():
            assert child.stat().st_nlink==1,child
            files.append(child.relative_to(src))
assert files
dst.mkdir(parents=True)
for p in sorted(src.iterdir()):
    if p.name in published:
        subprocess.run(['cp','-a','--reflink=always',p,dst],check=True)
manifest=out/'release-units.sha256'
if not manifest.exists():
    manifest.write_text(''.join(f'{digest(src/p)}  {p}\n' for p in files))
assert digest(manifest)=='660ef57bf0d8d67d08e0931f9c7600ff77c522b9a74bcbc6baba960c659d359d'
assert len(files)==len(manifest.read_text().splitlines())
for p in files:
    a,b=(src/p).stat(),(dst/p).stat()
    assert a.st_ino!=b.st_ino and a.st_size==b.st_size and a.st_mtime_ns==b.st_mtime_ns and b.st_nlink==1,p
print(len(files),'third-party files',digest(manifest),sum((dst/p).stat().st_size for p in files),'bytes')
