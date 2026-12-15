"""Check the isolated legacy JSONL pair; no engine, dependencies or file changes."""
from pathlib import Path
import json
import re

tapes = Path(__file__).resolve().parent / 'tapes'

def reorder(line):
    r = json.loads(line, parse_float=lambda n: '@@' + n)
    def keys(item, order):
        assert set(item) == set(order.split())
        return {k:item[k] for k in order.split()}
    r = keys(r, 'frame step sample seed input edge collision cause permission verdict actor camera')
    r['actor'] = keys(r['actor'], 'node center_m')
    r['camera'] = keys(r['camera'], 'eye_m yaw_rad')
    if edge := r['edge']:
        identifier = ('door_id ' if 'door_id' in edge else
                      'transition_id ' if 'transition_id' in edge else '')
        r['edge'] = keys(edge, 'kind ' + identifier + 'from to')
    encoded = re.sub(r'"@@([-0-9eE.+]+)"', r'\1', json.dumps(r, separators=(',',':'))).encode()
    assert json.loads(encoded,parse_float=str) == json.loads(line,parse_float=str)
    return encoded

raw = (tapes/'standard.jsonl').read_bytes()
assert len(raw.splitlines()) == 64
assert b''.join(reorder(line)+b'\n' for line in raw.splitlines()) == (tapes/'insertion.jsonl').read_bytes()
