"""Check the deterministic records from the former independent tests."""
from pathlib import Path
import re
import sys

old = Path(sys.argv[1])
raw = Path(sys.argv[2]).read_text()
assert 'test result: ok. 10 passed;' in raw
raw = re.sub(r'^test workspace::tests::\w+ \.\.\. ', '', raw, flags=re.M)
rows = raw.splitlines()

def select(tag, lines):
    return [line.rstrip() for line in lines if line.startswith(tag+' ')]

packets = select('PACKET', rows)
direct = select('BOUND', rows)
adapter = select('ADAPTER', rows)
prior = (old/'adapter.txt').read_text().splitlines()
assert packets == select('PACKET', prior) and len(packets) == 17
assert len(adapter) == 272
assert adapter == [line.replace('BOUND ', 'ADAPTER ', 1) for line in direct]
print('17 original packets; 272 direct and Bevy adapter observations agree.')
previous = select('ADAPTER', prior)
assert len(previous) == len(adapter)
changed = [(a,b) for a,b in zip(previous,adapter) if a != b]
assert len(changed) == 44
assert all((' workspace ' in a or ' e ' in a) and 'split=false' in a for a,b in changed)
assert all('changed=false rev=0' in b for a,b in changed)
print('44 changed observations per delivery method: only grouped candidate field and workspace.')
print('Earlier field and integer comparison rows unchanged.')
for line in adapter:
    if ' workspace ' not in line:
        continue
    seq = line.split('[')[1].split(']')[0]
    target = {
        'U T':31, 'T U':30, 'U Enter':31, 'Enter T':30, 'U Enter T':31,
        'A 6 Enter T':60, 'U T Enter':31, 'U T T':31, 'A 6 T T':60,
        'A x T T':0, 'Sp T':30, 'T Sp':30, 'U Sp T':31, 'A 6 Sp T':60,
        'A Sp T':0, 'A Sp ST':0, 'A Sp U T':0,
    }[seq]
    activated = seq in ['T Sp','U T Enter']
    assert f'height={target} edit=false' in line and line.endswith(
        f'changed={str(activated).lower()} rev={int(activated)}'), line
print('68/68 workspace observations matched the expected height, setting and revision per delivery method.')
old_widget = (old/'widget.txt').read_text().splitlines()
for label,n in [('R1D',246),('MORE',162),('OPEN',24),('HOVER',24),('case',96),('R1c',1),('R1c:',1),('SWEEP',1)]:
    matches = select(label, rows)
    assert len(matches)==n and matches==select(label,old_widget), label
    print(f'{label.rstrip(":")}: {n} unchanged rows')
bad = [line for line in select('R1D', rows) if 'agree=false' in line]
assert len(bad)==8 and all('keys=[< ' in line for line in bad)
assert all('agree=true' in line for line in select('MORE', rows))
assert all('matches=true' in line for line in select('case', rows))
assert 'R1c: 160 exact floor cases' in rows
assert 'SWEEP 4820 focused shown, directed edges, revision' in rows
print('R1D still 238/246; the 8 pointer-first mixes are not passes. MORE 162/162.')
obs = select('ROW',rows)
original = select('ROW',old_widget)
assert len(obs)==len(original)==282
diff = [(a,b) for a,b in zip(original,obs) if a != b]
assert all('want=997' in a and 'want=997' in b for a,b in diff)
print(f'ROW: 282 observations, {len(diff)} exploratory changes; no change in asserted rows.')
for a,b in changed+diff:
    if ' e ' not in a:
        print('old '+a)
        print('new '+b)
