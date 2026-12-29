from pathlib import Path
import json,runpy
n=runpy.run_path(str(Path(__file__).with_name("native_steps.py")))
def run(c):
    role,key,ui=n['settings'](c)
    assert key=='1280x720-s1'
    a=n['anchor_from_picture'](c,c.pixels(),ui)
    def view(item,name):
        c.click(*ui['view_menu_px'])
        c.capture('menu-'+name)
        c.click(*ui[item])
        c.key('Escape')
    n['type_height'](c,ui,51)
    view('color_menu_item_px','color')
    n['observe'](c,ui,a,role,51,'color-enabled',True)
    view('color_menu_item_px','normal')
    n['observe'](c,ui,a,role,51,'color-disabled')
    view('frame_map_px','frame')
    pic=n['look'](c,ui,'framed')
    n['model'](c,'framing',json.loads((n['HERE']/'fixture/project.json').read_text()))
    if role=='trial':
        # Opening anchor and known zoom fix the center of the viewport.
        x,y=a[0],a[1]+60
        # At .51, active bounds x=0..5,z=-1..4; horizontal and vertical midpoints.
        # The active row at z=2 spans x=1..5. Separate columns at x=4,z=3 and x=0,z=-1.
        cells=[(i,j) for i,j in [(0,-1),(1,2),(2,2),(3,2),(4,2),(4,3)]]
        zooms=[]
        for z in range(8,130):
            if all(n['sample'](pic,c,(x+(i-2)*z,y+(j-1)*z))==n['FLOOR'] for i,j in cells):
                zooms.append(z)
        c.record('frame-map',center_px=[x,y],center_world=[2.5,1.5],cells=cells,matching_zooms=zooms)
        assert zooms and max(zooms)>24,zooms
