"""Check eight frozen headless controls against cell geometry, not OCR."""
import sys, json, hashlib
from pathlib import Path
from PIL import Image
root = Path(sys.argv[1])
manifest = json.loads((root/'complete.json').read_text())
assert manifest['pin']['head']=='93214a759533bf41c9a6a41634b189c5d354b4a8' and manifest['source_files_unchanged']
cases = manifest['case_takes']
assert len(cases)==8 and set(cases)==set(manifest['verified_cases'])
count = 0
states = {}
for case, take in sorted(cases.items()):
    assert take in {'r8-pending-primary-inset','r8-pending-primary-exact'}
    base = root.parent/take
    assert json.loads((base/'run.json').read_text())['pin']==manifest['pin']
    capture = [json.loads(line) for line in (base/'input.jsonl').read_text().splitlines()]
    hashes = {x['shot']:x['sha'] for x in capture if 'shot' in x and 'sha' in x}
    launch = next(x for x in capture if x.get('launch')==case)
    assert launch['colors']=='off' and launch['view']=='0.5,0.5,40'
    coords = (630,371,40) if launch['scale']==1 else (668,417,60)
    seed = int(case.startswith('full'))
    expected = {'hover':8+seed,'pressed':9*(1-seed),'after':9*(1-seed),'undo':8+seed,'redo':9*(1-seed)}
    actual = []
    for state,n in expected.items():
        item = f'{case}-{state}'
        path = base/f'{item}.png'
        assert hashlib.sha256(path.read_bytes()).hexdigest()==hashes[item]
        count += 1
        with Image.open(path) as img:
            x,z,pitch=coords
            rgb = [img.getpixel((x+a*pitch-11,z+b*pitch+4))[:3] for a in (-1,0,1) for b in (-1,0,1)]
            assert set(rgb)<={(74,70,62),(24,26,31)}, (case,state,rgb)
            total = rgb.count((74,70,62))
            assert total==n and (rgb[4]==(74,70,62))==(n==9), (case,state,n,total)
            actual.append(total)
            if state=='hover':
                label=img.crop((210 if pitch==40 else 315,img.height-90,670,img.height-40 if pitch==60 else img.height-24))
                assert any(r>210 and g>180 and b<140 for r,g,b in label.convert('RGB').get_flattened_data())
                key = seed,pitch
                frame = label.tobytes()
                assert states.setdefault(key,frame)==frame
    print(case,*actual)
print(count,'verified PNGs; hover, pressed, released, undo, redo. Matched draft/Enter readouts.')
