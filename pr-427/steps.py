import time,json,hashlib
from pathlib import Path
def run(c):
 d=c.out
 initial=(c.options.project/'project.json').read_bytes()
 project=c.project/'project.json'
 def verify():
  assert project.read_bytes()==initial,'project.json changed'
  assert c.drawn(),'blank'
 def shot(name):
  time.sleep(.53)
  c.settle()
  verify()
  c.capture(name)
  c.record('audit',capture=name,model_sha256=hashlib.sha256(project.read_bytes()).hexdigest())
 def dispatch(action,*args):
  if action=='double':
   x,y=args
   c.record('double',at=[x,y])
   c.seat.move((x,y))
   time.sleep(.06)
   for _ in range(2):
    c.seat.button('left',True)
    time.sleep(.04)
    c.seat.button('left',False)
    time.sleep(.05)
   c.settle()
  elif action=='shot':return shot(*args)
  elif action=='hold':
   c.record('hold',at=args)
   c.seat.move(args)
   time.sleep(.12)
   c.seat.button('left',True)
   c.settle()
  elif action=='up':
   c.record('up')
   c.seat.button('left',False)
   c.settle()
  elif action=='type':
   x,y,key=args
   c.record('click-type',at=[x,y],key=key)
   c.seat.move((x,y))
   time.sleep(.07)
   c.seat.button('left',True)
   c.seat.button('left',False)
   c.press(key)
   c.release()
   c.settle()
  else:
   assert action in ('click','move','wheel','key','drag')
   getattr(c,action)(*args)
  c.record('ack',action=action,args=args)
  assert project.read_bytes()==initial
 c.step('calibrate actual window')
 shot('calibration')
 for i in range(100):
  file=d/('input-%02d.json'%i)
  c.until(file.is_file,500,'next input')
  c.step('input %02d'%i)
  cmds=json.loads(file.read_text())
  for command in cmds:
   if command[0]=='done':
    verify()
    c.record('final-model',sha256=hashlib.sha256(project.read_bytes()).hexdigest())
    return
   dispatch(*command)
  (d/('ack-%02d'%i)).touch()
 raise AssertionError('limit')
