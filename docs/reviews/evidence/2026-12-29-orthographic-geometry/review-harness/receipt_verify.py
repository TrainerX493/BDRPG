from gate import *
b=root/'desktop/target/release/bdrpg-editor'
log=(D/'release.log').read_text()
assert 'Finished `release` profile' in log and 'release exit=0' in (D/'progress.txt').read_text()
assert trial.encode() in b.read_bytes()
receipt=f'{digest(b)} size={b.stat().st_size} compiled={log.count("Compiling ")}\n'+get('ldd',str(b))+'\n'+get('du','-sh','desktop/target')+'\n'
for p in b.parent.glob('build/bdrpg-editor/*/run/stdout'):
    receipt+=p.read_text()
assert 'BDRPG_COMMIT='+trial in receipt and 'BDRPG_DIRTY=false' in receipt
assert not (D/'binary.log').exists()
tmp=D/'binary.tmp'
tmp.write_text(receipt)
tmp.replace(D/'binary.log')
record(receipt)
check(1.5)
run('verify',guard+['rustup','run','1.100.1','tools/verify-desktop.sh'])
log=(D/'verify.log').read_text().splitlines()
for t in (D/'new-tests.txt').read_text().splitlines(): assert sum(l.endswith('test '+t+' ... ok') for l in log)==1,t
record('stock release 12/12 named + '+str([l for l in log if 'test result:' in l]))
