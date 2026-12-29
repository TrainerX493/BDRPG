from PIL import Image,ImageDraw,ImageFont
from pathlib import Path
import json,sys
pack=Path(sys.argv[1]); p=pack/'routes'
series=[('tour-base-step','Original Step / Step','#687a8b'),('tour-base-ramp','Ordinary Ramp: both / both','#d18a20'),('tour-trial-ramp','Finish only: west Step, east Ramp','#16866d')]
rows={name:[json.loads(line) for line in (p/(name+'.jsonl')).read_text().splitlines()] for name,_,_ in series}
fontp='/usr/share/fonts/liberation/LiberationSans-Regular.ttf'; boldp='/usr/share/fonts/liberation/LiberationSans-Bold.ttf'
font=lambda n,b=False: ImageFont.truetype(boldp if b else fontp,n)
W,H=1400,940; im=Image.new('RGB',(W,H),'#f8fafb');d=ImageDraw.Draw(im)
d.text((54,30),'Only the selected connection changes its finish',font=font(36,True),fill='#182c3a');d.text((54,82),'Actual scripted Preview camera eye height (metres, not stored floor elevation)',font=font(22),fill='#52606f')
for i,(name,label,c) in enumerate(series):
 x=55+i*440;d.line((x,135,x+38,135),fill=c,width=5);d.ellipse((x+15,130,x+25,140),fill=c);d.text((x+47,123),label,font=font(19),fill='#233746')
for k,(st,title) in enumerate([(2,'West #10 → #11'),(3,'West #11 → #10'),(6,'East #10 → #12'),(7,'East #12 → #10')]):
 col=k%2; row=k//2; x=72+col*690; y=184+row*338; w,h=555,235
 d.text((x,y-30),title,font=font(25,True),fill='#182c3a');
 for yy in [1.7,2.,2.3,2.6,2.8]:
  py=y+h-int((yy-1.65)/1.2*h);d.line((x,py,x+w,py),fill='#dce4e9',width=1);d.text((x-43,py-8),f'{yy:.1f}',font=font(16),fill='#596b7a')
 d.line((x,y,x,y+h,x+w,y+h),fill='#8b99a7',width=2)
 for j in range(1,10):
  px=x+(j-1)*w/8;d.line((px,y+h,px,y+h+5),fill='#8b99a7');d.text((px-4,y+h+8),str(j),font=font(15),fill='#596b7a')
 for name,_,c in series:
  a=[r for r in rows[name] if r['step']==st];pts=[(x+(r['sample']-1)*w/8,y+h-(r['camera']['eye_m'][1]-1.65)/1.2*h) for r in a]
  d.line(pts,fill=c,width=4,joint='curve')
  for px,py in pts:d.ellipse((px-4,py-4,px+4,py+4),fill=c)
 d.text((x+w/2-55,y+h+30),'Sample (1–9)',font=font(16),fill='#596b7a')
d.text((55,875),'Same stored heights: #10 0.03, #11 0.31, #12 0.44; same four directed Walk links.',font=font(21,True),fill='#253848');d.text((55,907),'Seed 334 · actual captured traces · adjacent ramp can affect shared-centre body support; exact values in routes JSONL.',font=font(17),fill='#52606f')
im.save(pack/'route-samples.png')
