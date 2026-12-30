from pathlib import Path
source=Path(__file__).with_name('final-projections.py').read_text()
source=source.replace("exec(compile(source,'native-audit.py','exec'))","""source=source.replace('[837,166,1353,383]','[837,177,1353,383]').replace("'native-matched'","'native-complete'")
exec(compile(source,'native-audit.py','exec'))""")
exec(compile(source,'final-projections.py','exec'))
