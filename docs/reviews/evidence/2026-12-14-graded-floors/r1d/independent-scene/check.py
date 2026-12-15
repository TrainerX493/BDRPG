from pathlib import Path
import sys, json, hashlib, zlib,re
from PIL import Image, ImageChops
a=Path(sys.argv[1])
run=Path(sys.argv[2])
sha=lambda b:hashlib.sha256(b).hexdigest()
head="73958d1ac9c7d2cc64c04b100cf22e28165a8de9"
pin="f79e6db28991926675b06968ef21c87769b61904"
h=json.loads((a/"proof-hashes.json").read_bytes())
assert h["trial"]["commit"]==head
assert sha((a/"proof-hashes.json").read_bytes())=="9290b938286a682248f8b2c4b35cb5a9b5af262ddcf372e893da3a1604d1fc05"
checks=h["contents_sha256"]
for name,digest in checks.items():
    assert sha((a/name).read_bytes())==digest, name
assert len(checks)==346
print("asset hashes",len(checks))
for folder in ("slope","steps","side"):
    tour=run/(folder+"-run")
    rows=[json.loads(x) for x in (tour/"trace.jsonl").read_bytes().splitlines()]
    for n,row in enumerate(rows):
        sc=json.loads((tour/f"{n:04}.json").read_bytes())
        assert sc["preview_3d"]["sample"]==row
        assert sc["commit"]==head and not sc["dirty"]
        assert sc["size"]==[1366,768] and sc["scale"]==1.5
        assert sc["png_crc32"]==zlib.crc32((tour/f"{n:04}.png").read_bytes())
    print(folder,"clean, matched samples and CRCs",len(rows))
record=json.loads((a/"replay-fixture/copy-tour-trace.json").read_text())
assert sha(('\n'.join(record["line_strings"])+'\n').encode())==record["original_jsonl_sha256"]==h["copy"]["raw_trace_sha256"]
sequence=[]
for i,s in enumerate(record["line_strings"]):
    row=json.loads(s)
    x,y,z=row["camera"]["eye_m"]
    foot=lambda z:0.075*max(0,min(4,1-z+0.25))
    node=row["actor"]["node"]
    if not i%9:sequence.append(node)
    assert abs(y-1.65-foot(z))<1e-12
    assert abs(row["actor"]["center_m"][1]-foot(3-2*node))<1e-12
assert sequence==[1,2,2,2,3,2,1]
print("supplied copy: support matches all",i+1,"settled",sequence)
folder=a/"shared-edge"
samples=json.loads((folder/"samples.json").read_bytes())
assert samples==h["sc_1_native"]
for key,sizes in samples.items():
    size="standard" if key=="regular" else "diagnostic"
    for frame,batch in sizes.items():
        suffix={"0000":"centered-normal-eye","0003":"left-oblique","0021":"right-oblique"}[frame]
        pair=[Image.open(folder/k/(size+"-"+suffix+".png")).convert("RGB") for k in ("before","after")]
        delta=ImageChops.difference(*pair)
        changed=sum(v!= (0,0,0) for v in delta.getdata())
        print(size,frame,"changed",changed,"bbox",delta.getbbox())
        if frame!="0000":assert changed==0
        for item in batch["mapped_samples"]:
            for x,label in zip(pair,["before","after"]):
                px=x.getpixel(tuple(item["projected_device_pixel"]))
                assert list(px)==item[label+"_rgb"]
                crop=x.crop(item["crop"]).resize((104,104),Image.Resampling.NEAREST)
                ref=Image.open(folder/item[label+"_nearest_8x_png"]).convert("RGB")
                assert not ImageChops.difference(crop,ref).getbbox()
print("native crops verified",36)
