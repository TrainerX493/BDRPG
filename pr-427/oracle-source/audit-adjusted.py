from pathlib import Path
source=Path(__file__).with_name('native-audit.py').read_text().replace('[1119,125,1272,358]','[1119,140,1272,358]').replace("'native-verified'","'native-checked'")
exec(compile(source,'native-audit.py','exec'))
