from pathlib import Path
import subprocess,sys,os,json,hashlib,re,shutil
d=Path(__file__).parent
trial=Path.cwd()
names=[line for line in (d.parent/'review-i155-transfer/regression-tests.txt').read_text().splitlines() if line.startswith('preview')]
cases={'contact':[6,7,8,9,11,12],'unknown':[0,3,8,10,12,13,14],'floor':[14],'stale':[2],'other':[2],'pick':[1],'frame':[1],'paste':[4],'marquee':[5],'misdirect':[4],'probe':[]}
assert len(names)==15
cases['obstruction']=cases['contact']+cases['floor']
cases['gestures']=cases['paste']+cases['marquee']
cases['unknown']=[0,10,13,14]
cases['fallback']=[3]
original=(d.parent/'review-i155-cd58a29-full/scope.log').read_text()
assert all('test '+n+' ... ok' in original for n in names)
for case in sys.argv[1:]:
    wt=trial.parent/('review-i155-cd58a29-'+('r2-' if case=='obstruction' else 'r3-')+case)
    if case=='obstruction':
        patch=(d.parent/'review-i155-cd58a29-r2/obstruction.patch').read_bytes()
        assert hashlib.sha256(patch).hexdigest()=='56cc0505c90239481ade15615ff92e304ef2b6e7f3d86cb15ad151239093c0a9'
        with (d/'obstruction.patch').open('xb') as f:f.write(patch)
    for step in (['seed'] if case=='obstruction' else ['mutate','seed']):
        if step=='seed' and case!='obstruction':
            check='systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 cargo check --all-targets --locked --offline'.split()
            subprocess.run([sys.executable,d/'guard.py',case+'-check',json.dumps(check)],cwd=wt/'desktop',check=True)
        subprocess.run([sys.executable,d/'guard.py',case+'-'+step,json.dumps([sys.executable,str(d/(step+'.py')),case])],check=True)
    command='systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- rustup run 1.100.1 cargo test --locked --offline --release'.split()
    command+=['--','--nocapture','--test-threads=1']
    command+=['literal_probe'] if case.startswith('probe') else [names[i] for i in cases[case]]
    log=d/(case+'.log')
    r=subprocess.run([sys.executable,d/'guard.py',case,json.dumps(command)],cwd=wt/'desktop')
    s=log.read_text()
    if 'disk stop' in (d/'progress.txt').read_text():sys.exit(1)
    assert 'Finished `release` profile [optimized]' in s and 'Compiling bdrpg-editor ' in s and 'Running unittests' in s,case
    assert all('Compiling '+crate+' v' in s for crate in ['bdrpg','editor-model','bdrpg-editor'])
    assert r.returncode in (0,101) and 'test result:' in s
    records=[]
    for ix in cases[case]:
        n=names[ix]
        match=re.search(r"thread '"+re.escape(n)+r"' .*?panicked at ([^\n]+):\n(.*?)(?:\nFAILED|\n\n)",s,re.S)
        row={'name':n,'clean':next(line for line in original.splitlines() if 'test '+n+' ... ok' in line),'failure':match[2] if match else None,'location':match[1] if match else None,'survived':('test '+n+' ... ok') in s}
        records.append(row)
        print(case,n,row['location'],row['failure'],flush=True)
    sha=lambda file:hashlib.sha256(file.read_bytes()).hexdigest()
    exe=next(f for f in (wt/'desktop/target/release/build/bdrpg-editor').glob('*/out/bdrpg_editor-*') if os.access(f,os.X_OK))
    receipt={'case':case,'command':command,'exit':r.returncode,'patch':sha(d/(case+'.patch')),'log':sha(log),'binary':sha(exe),'source':subprocess.check_output(['git','-C',wt,'rev-parse','HEAD']).decode().strip(),'tests':records}
    pending=d/(case+'.pending')
    pending.write_text(json.dumps(receipt,indent=2)+'\n')
    pending.replace(d/(case+'.receipt.json'))
    assert all(x['failure'] and not x['survived'] for x in records)
    print('sha256',hashlib.sha256(log.read_bytes()).hexdigest(),flush=True)
    assert (wt/'desktop/target').is_dir()
    assert shutil.disk_usage(d).free>10*2**30
