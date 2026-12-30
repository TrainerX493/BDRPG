import time,json,hashlib
from pathlib import Path
import numpy as np
from PIL import Image
def run(check):
 c=check
 d=c.out
 project=c.project/'project.json'
 initial=(c.options.project/'project.json').read_bytes()
 def verify():
  assert project.read_bytes()==initial,'project.json changed'
  assert c.drawn(),'blank'
 def shot(name):
  time.sleep(.53)
  c.settle()
  verify()
  c.capture(name)
  im=np.array(Image.open(d/(name+'.png')).convert('RGB'))
  assert im.shape[:2]==c.size[::-1]
  c.record('audit',capture=name,model_sha256=hashlib.sha256(project.read_bytes()).hexdigest(),colors=len(np.unique(im[::7,::7].reshape(-1,3),axis=0)))
  return im
 def dispatch(action,*args):
  if action=='batch':
   x,y,key=args
   c.record('click-type',at=[x,y],key=key)
   c.seat.move((x,y))
   time.sleep(.07)
   c.seat.button('left',True)
   c.seat.button('left',False)
   c.press(key)
   c.release()
   c.settle()
  elif action=='double':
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
  cmds=json.loads(file.read_text())
  c.step('input %02d'%i)
  for cmd in cmds:
   if cmd[0]=='done':
    verify()
    c.record('final-model',sha256=hashlib.sha256(project.read_bytes()).hexdigest())
    return
   dispatch(*cmd)
  (d/('ack-%02d'%i)).touch()
 raise AssertionError('limit')
