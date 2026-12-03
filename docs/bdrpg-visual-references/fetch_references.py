#!/usr/bin/env python3
"""Optional: download third-party reference images for private research."""
import csv, pathlib, urllib.request
root=pathlib.Path(__file__).resolve().parent
out=root/'images';out.mkdir(exist_ok=True)
failed=0
for row in csv.DictReader((root/'sources.csv').open(newline='',encoding='utf-8')):
    dest=out/(row['id']+'.'+row['extension'])
    if dest.exists(): print('SKIP',dest.name);continue
    try:
        req=urllib.request.Request(row['image_url'],headers={'User-Agent':'BDRPG-reference-download/1.0','Referer':row['source_page']})
        with urllib.request.urlopen(req,timeout=20) as response:
            data=response.read(20_000_001)
        if len(data)>20_000_000 or not (data.startswith((b'\x89PNG\r\n\x1a\n',b'\xff\xd8\xff',b'GIF87a',b'GIF89a')) or (data.startswith(b'RIFF') and data[8:12]==b'WEBP')): raise ValueError('unexpected image content or size')
        dest.write_bytes(data);print('OK',dest.name)
    except Exception as exc:
        failed+=1;print('FAILED',dest.name,exc,'; source:',row['source_page'])
raise SystemExit(1 if failed else 0)
