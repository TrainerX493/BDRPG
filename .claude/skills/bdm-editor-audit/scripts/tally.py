#!/usr/bin/env python3
"""Count BDM audit rows by expectation and implementation status. No maturity percentage."""
import argparse
import json
import re
from pathlib import Path

STATUS = ('HAVE', 'PARTIAL', 'MISSING', 'N/A')
EXPECT = ('NOW', 'LATER', 'EXCLUDED', 'UNSET')
ROW = re.compile(r'^(HAVE(?: \(off\))?|PARTIAL(?: \+ bug)?|MISSING(?: \+ bug)?|N/A)$')
TOTALS = re.compile(r'^## Totals\s*$', re.M)  # the counter and --write use the same rule


def tally(text):
    counts = {e: {s: 0 for s in STATUS} for e in EXPECT}
    bugs = {e: 0 for e in EXPECT}
    table = False
    n = 0
    for i, line in enumerate(text.splitlines(), 1):
        if TOTALS.match(line):
            break
        if not line.startswith('|'):
            table = False  # any non-row line, blank included, ends the table
            continue
        cells = [s.strip() for s in re.split(r'(?<!\\)\|', line.strip().strip('|'))]
        if cells[:3] == ['term', 'status', 'expectation']:
            if len(cells) != 6:
                raise ValueError(f'line {i}: expected six columns')
            table = True
            continue
        if not table or all(set(c) <= set(' -:') for c in cells):
            continue
        if len(cells) != 6:
            raise ValueError(f'line {i}: expected six columns (escape literal pipes)')
        _, status, expectation, milestone, evidence, _ = cells
        if not ROW.fullmatch(status) or expectation not in EXPECT or not milestone or not evidence:
            raise ValueError(f'line {i}: invalid status, expectation, milestone or evidence')
        base = status.split()[0]
        if (base == 'N/A') != (expectation == 'EXCLUDED'):
            raise ValueError(f'line {i}: N/A and EXCLUDED must pair')
        counts[expectation][base] += 1
        bugs[expectation] += ' + bug' in status
        n += 1
    if not n:
        raise ValueError('no audit rows found')
    return {'counts': counts, 'bugs': bugs, 'total': n}


def markdown(result):
    out = ['## Totals', '', '| expectation | HAVE | PARTIAL | MISSING | N/A | bugs |', '|---|---:|---:|---:|---:|---:|']
    for e in EXPECT:
        out.append('| ' + ' | '.join([e, *(str(result['counts'][e][s]) for s in STATUS), str(result['bugs'][e])]) + ' |')
    out += ['', f"Total checklist rows: {result['total']}. Future requirements are not current gaps."]
    return '\n'.join(out) + '\n'


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('path', type=Path)
    p.add_argument('--write', action='store_true')
    p.add_argument('--json', action='store_true')
    a = p.parse_args()
    text = a.path.read_text(encoding='utf-8')
    try:
        result = tally(text)
    except ValueError as error:
        p.error(str(error))
    output = markdown(result)
    if a.write:
        body = TOTALS.split(text, 1)[0].rstrip()
        a.path.write_text(body + '\n\n' + output, encoding='utf-8')
    print(json.dumps(result, indent=2) if a.json else output, end='\n')


if __name__ == '__main__':
    main()
