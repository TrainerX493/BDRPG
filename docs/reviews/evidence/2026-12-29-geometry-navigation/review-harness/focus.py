from pathlib import Path
src=Path(__file__).with_name("pair.py").read_text()
src=src.replace("exec(src)", """src=src.replace("            check.key('Tab')", '''            check.move(*park)
            for n in range(60):
                check.key('Tab')
                check.capture('focus%02d'%n)
                im=np.array(Image.open(d/('focus%02d.png'%n)).convert('RGB'))
                fx,fy=fit
                block=im[fy-round(8*scale):fy+round(8*scale),fx-round(8*scale):fx+round(8*scale)]
                if block.max()>200:
                    check.record('fit-focus',index=n,at=fit)
                    break''')
exec(src)""")
exec(src)
