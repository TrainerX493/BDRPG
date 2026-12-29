from controls import *
from native import *
from collections import Counter
def summarize():
    results=[]
    for n,t in zip(['m01-incident','m02-fallback','m03-level','m04-door','m05-axis','m06-shape','m07-extent','m08b-fill','d09-scope','d10-invalid','d11-hover','d12-replace','d13-focus'],tests):
        log=(O/(n+'.log')).read_text()
        clean=(O/('desktop-tests.log' if n.startswith('d') else 'model-tests.log')).read_text()
        assert t+' ... ok' in clean and 'exit 0' in clean
        assert 'Finished `test` profile' in log and t+' ... ' in log and 'exit 101' in log and '1 failed' in log
        line=re.search('panicked at (.*):([0-9]+):[0-9]+:\n(.*)',log)
        assert line and 'unwrap()' not in line[3]
        path=H/('desktop' if n.startswith('d') else '')/line[1]
        assertion=path.read_text().splitlines()[int(line[2])-1]
        assert 'assert' in assertion
        results.append(dict(name=t,control=n,location=str(path.relative_to(H))+':'+line[2],assertion=assertion.strip(),observed=line[3],patch=sha(O/(n+'.patch')),log=sha(O/(n+'.log'))))
    (O/'controls.json').write_text(json.dumps(results,indent=2))
    record('13 independent controls verified '+sha(O/'controls.json'))
def check_routes():
    signatures={}
    samples={}
    results={}
    for n in ['base-step','base-ramp','trial-step','trial-ramp','restored','reopened']:
        root=O/('tour-'+n)
        take=root/'take'
        trace=[json.loads(t) for t in (take/'trace.jsonl').read_text().splitlines()]
        assert len(trace)==64
        meta=json.loads((take/'0000.json').read_text())
        assert meta['dirty']==False and meta['commit']==(base if n.startswith('base') else trial)
        data=json.loads((root/'route-assertion.json').read_text())
        signatures[n]=[(t['actor']['node'],t['edge'],t['verdict'],t['collision'],t['cause'],t['permission']) for t in trace]
        samples[n]=[t['camera']['eye_m'] for t in trace]
        assert signatures[n]==signatures['base-step']
        results[n]={'commit':meta['commit'],'renderer':meta['renderer'],'camera':meta['camera'],'map_sha':sha(root/'project/project.json'),'overlays':meta['overlays'],'trace_sha':sha(take/'trace.jsonl'),'left':samples[n][9:19],'right':samples[n][45:55],'vertical':data['right_vertical_segments'],'diagonal':data['right_diagonal_segments']}
        print(n,results[n]['vertical'],results[n]['diagonal'],results[n]['trace_sha'])
    assert samples['trial-step']==samples['base-step']==samples['restored']
    assert samples['trial-ramp']==samples['reopened']
    assert samples['trial-step']!=samples['trial-ramp']
    (O/'route-summary.json').write_text(json.dumps(results,indent=2))
    record('matched route signatures, positions and replay '+sha(O/'route-summary.json'))
def hashes():
    guard()
    listed=[]
    for file in sorted(O.iterdir()):
        if file.name in ['events.jsonl','stderr.log','prompt.txt','final.txt','SHA256SUMS','debug','root']:continue
        if file.is_file():listed.append(file)
        elif file.name.startswith(('cal-','base-','trial-','tour-','wrong','unsupported','reopen','standard','native-scaffold','steps','saved-ramp')):
            listed.extend(p for p in sorted(file.rglob('*')) if p.is_file() and not p.is_symlink() and 'home' not in p.relative_to(O).parts and '__pycache__' not in p.parts)
    listed.extend((O/'independent/src/crates/editor-model/fixtures').glob('*/project.json'))
    for p in [T,B]:
        listed.append(editor(p))
        listed.extend(p/f for f in ['tools/build-desktop.sh','tools/verify-desktop.sh','tools/native-check.py','tools/record-tour.py','desktop/Cargo.lock','Cargo.lock','rust-toolchain.toml'])
    data=''.join(f'{sha(p)}  {os.path.relpath(p,O)}\n' for p in listed)
    (O/'SHA256SUMS').write_text(data)
    print(len(listed),sha(O/'SHA256SUMS'))
if __name__=='__main__':
    for command in sys.argv[1:]:globals()[command]()
