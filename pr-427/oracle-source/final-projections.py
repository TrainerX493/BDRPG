from pathlib import Path
source=Path(__file__).with_name('projection-audit.py').read_text()
source=source.replace('exec(compile(source,\'native-audit.py\',\'exec\'))',"""source=source.replace("'native-projections'","'native-matched'")
source=source.replace("if cfg=='1280x720@1.5' else 'top'","if cfg in ('1280x720@1.5','1366x768@1') else 'top'")
source=source.replace("if k=='wall' and cfg=='1280x720@1.5':continue","")
source=source.replace("if k in ('door-side','wall-front'):","if k=='door-side' or (target=='wall' and view=='front'):")
exec(compile(source,'native-audit.py','exec'))""")
exec(compile(source,'projection-audit.py','exec'))
