from native import *
from PIL import Image
def joined(kind,key):
    roots=[runs/(kind+'-'+role+'-'+key) for role in ['base','trial']]
    size,scale=key.split('-s')
    scale=float(scale)
    names=sorted(f.name for f in roots[0].glob('*.png'))
    sections=[]
    for root in roots:
        basis=json.loads((runs/(('grouped' if key=='1366x768-s1' else 'normal')+'-'+root.name.split('-')[1]+'-'+key)/'basis.json').read_text())
        ax,ay=basis['anchor_px']
        top=(round(300*scale),round(21*scale),round(508*scale),round(48*scale))
        area=(ax-round(64*scale),ay-round(18*scale),ax+round(64*scale),ay+round(162*scale))
        frames=[]
        for name in names:
            with Image.open(root/name) as frame:
                a=frame.crop(top)
                b=frame.crop(area)
                px=Image.new('RGB',(a.width,a.height+b.height))
                px.paste(a)
                px.paste(b,((a.width-b.width)//2,a.height))
                frames.append(px)
        sections.append(frames)
    width,height=sections[0][0].size
    out=Image.new('RGB',(width*len(names),height*2))
    for j,row in enumerate(sections):
        for i,pic in enumerate(row):out.paste(pic,(i*width,j*height))
    out.save(runs/(kind+'-'+key+'-inspection.png'))
    print(key, names)
def menu(key):
    sections=[Image.open(runs/key/f) for f in sorted(p.name for p in (runs/key).glob('*.png'))]
    frames=[s.crop((195,60,925,380)) for s in sections]
    out=Image.new('RGB',(730*2,320*((len(frames)+1)//2)))
    for i,pic in enumerate(frames):out.paste(pic,(730*(i%2),320*(i//2)))
    out.save(runs/(key+'-inspection.png'))
if __name__=='__main__':
    if sys.argv[1]=='menu':menu(sys.argv[2])
    else:joined(*sys.argv[1:])
