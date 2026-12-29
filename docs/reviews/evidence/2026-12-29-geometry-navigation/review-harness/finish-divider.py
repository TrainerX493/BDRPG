from resume import *
record('narrow.py exited 143 with no build exit recorded. divider-build.log stopped at local compiles, journal scope consumed 38.518s, 2.2G peak. No reason recorded, no active process, quota and disk positive. WORKFLOW interrupted check single retry same specimen.')
name="divider"
path=root.parent/'review-i395-e52c3371-divider'
dest=path/"desktop/target"
check(.8)
assert get('git','-C',path,'rev-parse','HEAD')==trial
assert sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])==(D/'divider.patch').read_bytes()
assert digest(D/'divider.patch')=='c89dd4d814ded6cf719d421a87f61baab65edb0d80fac15a1015105056dbc182'
run('divider-retry',guard+cargo+['test','--release','--locked','--offline','--no-run'],path/'desktop')
exec((D/'narrow.py').read_text().split("log=(D/(name+'-build.log')).read_text()")[1].replace("assert all('Compiling '+dep+' v0.1.0 ('+str(path) in log for dep in ['bdrpg','editor-model','bdrpg-editor'])","").replace('compiled {log.count("Compiling ")}','retry'))
