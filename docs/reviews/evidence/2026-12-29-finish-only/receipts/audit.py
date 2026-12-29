from review import *
tests=[l.split("fn ")[1].split("(")[0] for l in (O/'new-tests.txt').read_text().splitlines()]
for job,rev,desktop in [(162277832108,head,True),(162277852741,trial,True),(162277832183,head,False),(162277852990,trial,False)]:
    path=O/f'ci-{job}.log'
    log=path.read_text()
    lines=log.splitlines()
    actual=next(lines[i+1].split()[-1] for i,l in enumerate(lines) if 'git log -1 --format=%H' in l)
    assert actual==rev and '1.100.1-x86_64-unknown-linux-gnu (overridden' in log
    api=sp.check_output(['gh','api',f'repos/TrainerX493/BDRPG/actions/jobs/{job}'],text=True)
    meta=json.loads(api)
    (O/f'job-{job}.json').write_text(json.dumps({k:meta[k] for k in ['html_url','conclusion','head_sha','steps','run_id']},indent=2))
    assert meta['conclusion']=='success'
    print(meta['html_url'],actual,sha(path))
    steps=[s['name'] for s in meta['steps'] if s['conclusion']=='success']
    if desktop:
        cmds=['cargo fmt --check','cargo clippy --locked --all-targets -- -D warnings','cargo clippy --locked --all-targets --features remote -- -D warnings','cargo build --locked','cargo test --locked','cargo test --locked --features remote']
        for cmd in cmds:
            assert 'Run '+cmd in steps and '##[group]Run '+cmd+'\n' in log
        assert 'CARGO_PROFILE_DEV_DEBUG: 0' in log and 'CARGO_INCREMENTAL: 0' in log
        counts=[l.split('test result: ')[-1] for l in lines if 'test result: ok.' in l]
        assert [int(c.split()[1]) for c in counts]==[630,636]
        print(cmds,counts)
        profiles=[l.split('Finished ')[-1] for l in lines if 'Finished `' in l]
        print(profiles)
    else:
        assert 'verify: all steps passed' in log and 'Run tools/verify.sh' in steps
        assert 'Run npx playwright test' in steps and '3 passed (' in log and 'chromium' in log.lower()
        expected=re.findall('^step "([^"]+)"', (H/'tools/verify.sh').read_text(),re.M)
        actual_steps=[l.split('==> ')[-1] for l in lines if '==> ' in l and 'Run tools/verify.sh' in l]
        assert actual_steps==expected,(actual_steps,expected)
        print(actual_steps)
        for step in ['debug','release']:
            chunk=log.split('==> tests ('+step+')')[1].split('==> ')[0]
            assert all('test '+t+' ... ok' in chunk for t in tests[:8])
            print(step,[l.split('test result: ')[-1] for l in chunk.splitlines() if 'test result: ok' in l])
        print([l.split('Z ')[-1] for l in lines if 'Run npx playwright test' in l and ('passed (' in l or 'chromium' in l)])
    for t in (tests[8:] if desktop else tests[:8]):
        found=[l for l in lines if t+' ... ok' in l]
        assert len(found)==2,(t,found)
        print(*found,sep='\n')
    record(f'CI {job} {actual} verified {sha(path)} {meta["html_url"]}')
