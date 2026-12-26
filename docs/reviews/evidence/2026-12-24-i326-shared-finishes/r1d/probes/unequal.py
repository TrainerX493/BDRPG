import subprocess,time
from pathlib import Path
def run(c):
    c.step("live unequal-arm Preview")
    c.key("Space")
    c.key("Up")
    time.sleep(.5)
    c.capture("center")
    for direction in range(4):
        c.move(1150,111)
        c.seat.button("left",True)
        time.sleep(.12)
        for step in range(12):
            c.seat.move((1150,111+step*13))
            time.sleep(.04)
        c.settle()
        c.capture("down"+str(direction))
        c.seat.button("left",False)
        c.settle()
        c.key("Up")
        time.sleep(.4)
        c.capture("arm"+str(direction))
        c.key("Down")
        time.sleep(.4)
        c.key("Right")
        time.sleep(.4)
    c.step("unequal scripted walk and light captures")
    recorder=c.options.editor.parents[3]/'tools/record-tour.py'
    subprocess.run(['python3',recorder,c.project,Path(__file__).with_name("cross.json"),c.out/"tour"],check=True)
    for name in ['light1','light2']:
        subprocess.run([c.options.editor,c.project,'--size','1366x768','--theme','light','--scale','1.5','--elevation','0','--view','0.5,0.5,72','--color-elevations','on','--capture',c.out/(name+'.png')],check=True)
    for ext in ['.png','.json']:
        assert (c.out/('light1'+ext)).read_bytes()==(c.out/('light2'+ext)).read_bytes()
