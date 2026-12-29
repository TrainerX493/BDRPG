from pathlib import Path
import runpy
helper=runpy.run_path(str(Path(__file__).with_name("native_steps.py")))
def run(c):
    role,key,ui=helper['settings'](c)
    assert role=='trial'
    anchor=helper['anchor_from_picture'](c,c.pixels(),ui)
    c.record('calibrated-world',anchor_px=anchor)
    if 'layers' in ui:
        c.click(*ui['layers'])
        c.capture('layers')
    if 'reference' in ui:
        c.click(*ui['reference'])
        c.capture('reference')
    if 'band' in ui:
        c.click(*ui['band'])
        c.capture('band-edit')
    if 'view_menu_px' in ui:
        c.key('Escape')
        c.click(*ui['view_menu_px'])
        c.capture('view')
    helper['model'](c,'calibration',helper['json'].loads((helper['HERE']/'fixture/project.json').read_text()),False)
