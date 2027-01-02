"""Types wrong numbers and reads them from the screen with numbers.py, which has to refuse them. 1280x720, scale 1."""
import runpy, time
from pathlib import Path
from PIL import Image
M=runpy.run_path(str(Path(__file__).with_name('numbers.py')))
def run(c):
    c.click(551,34)
    for typed in ('90.63','063','0.36','.63','0.63'):
        for k in ['Ctrl+A',*typed]: c.key(k)
        c.key('Home'); c.move(640,717); time.sleep(.5); c.settle(); c.capture('elev-'+typed)
        try: got=M['floor_draft'](Image.open(c.out/f'elev-{typed}.png'),1,(551,34),'0.63')
        except AssertionError as e: got='REFUSED: '+str(e)
        print('Elevation shows',typed,'->',got,flush=True)
    c.key('Escape'); c.click(1148,245); c.click(564,387)
    for typed in ('1.2','1.52','15','1.5'):
        for k in ['Ctrl+A',*typed]: c.key(k)
        time.sleep(.5); c.settle(); c.capture('wall-'+typed)
        try: got=M['modal_draft'](Image.open(c.out/f'wall-{typed}.png'),1,'3.750',(564,387)).split('\n')[-1]
        except AssertionError as e: got='REFUSED: '+str(e)[:75]
        print('Wall height shows',typed,'->',got,flush=True)
