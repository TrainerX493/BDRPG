from pathlib import Path
src=Path(__file__).with_name("native.py").read_text()
src=src.replace("        if not candidate:continue","""        if not candidate:continue
        labels=base[cycle[1],cycle[0]:,0]
        points=np.where(labels>45)[0]
        fit=(cycle[0]+int((points[-1]+points[-2])/2)-round(9*scale),cycle[1])
        check.record('fit-coord',view=v,at=fit)""")
src=src.replace("            check.key('Tab')","            check.key('Tab')")
src=src.replace("    side,case=d.name.split('-')","    side,case=d.name.split('-')[-2:]")
exec(src)
