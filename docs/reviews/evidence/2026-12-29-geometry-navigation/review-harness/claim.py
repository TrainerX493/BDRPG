from resume import *
code=(D/'denied.py').read_text()
code=code.replace("name='denied'","name='claim'").replace("if !allowed { return; }","if allowed { return; }").replace('denied-06','claim-06')
exec(code)
