"""Read pinned native screenshots at the original and oblique join samples. No captures or edits."""
from pathlib import Path
from PIL import Image
import json, sys
p=Path(sys.argv[1])/'shared-edge'
data=json.loads((p/'samples.json').read_bytes())
for layout,kind in [('regular','standard'),('near_one_to_one','diagnostic')]:
    for frame,name in [('0000','centered-normal-eye'),('0003','left-oblique'),('0021','right-oblique')]:
        images={mode:Image.open(p/mode/(kind+'-'+name+'.png')).convert('RGB') for mode in ('before','after')}
        v=data[layout][frame]
        colors=[]
        for point in v['mapped_samples']:
            x,y=point['projected_device_pixel']
            tx,ty=point['centered_texture_sample']
            if frame=='0000':
                l,t,w,h=v['physical_viewport']
                assert x==int(l+(tx+.5)*w/768) and y==int(t+(ty+.5)*h/432)
            for mode,raw in images.items():
                col=raw.getpixel((x,y))
                assert list(col)==point[mode+'_rgb']
                zoom=Image.open(p/point[mode+'_nearest_8x_png']).convert('RGB')
                l,t,r,b=point['crop']
                assert zoom.size==((r-l)*8,(b-t)*8)
                assert all(zoom.getpixel((u,v))==raw.getpixel((l+u//8,t+v//8)) for u in range(zoom.width) for v in range(zoom.height))
            a,b=[im.getpixel((x,y)) for im in images.values()]
            colors.append(f'{tx}:{ty}={a}>{b}')
        print(kind,frame,' '.join(colors))
print('18 matched window positions and 36 complete crops verified; this measures native filtered pixels, NOT raw texels.')
