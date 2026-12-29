import json,runpy
from pathlib import Path
n=runpy.run_path(str(Path(__file__).with_name("native_steps.py")))
def run(c):
    role,key,ui=n['settings'](c)
    assert role=='trial'
    assert key=='1280x720-s1'
    original=json.loads((n['HERE']/'fixture/project.json').read_text())
    anchor=n['anchor_from_picture'](c,c.pixels(),ui)
    floors=n['ORACLE']['reference_floors']
    def observe(tag,ticks=0,mode='follow',draft=False):
        c.step(tag)
        if not draft:c.move(c.size[0]//2,c.size[1]-3)
        c.capture(tag)
        pic=c.pixels()
        visible=[]
        expected=[]
        for f in floors:
            h=f['ticks']+(ticks if mode=='follow' else 0)
            band=0 if mode=='follow' else mode
            if 100*band-50<h<=100*band+50:expected.append(f['id'])
            pt=n['point'](anchor,c,f['x'],f['z'])
            if n['sample'](pic,c,pt)!=n['BACKGROUND']:visible.append(f['id'])
        c.record('layers-observation',tag=tag,visible=visible,expected=expected,mode=mode,offset_ticks=ticks)
        assert visible==expected,(tag,visible,expected)
    def type_at(field,text,enter=False):
        c.click(*ui[field])
        c.key('Ctrl+A')
        for ch in text:c.key(ch)
        if enter:c.key('Enter')
    def open_menu(tag):
        c.click(*ui['layers'])
        c.capture(tag)
    observe('start-follow')
    open_menu('layers-open')
    c.click(*ui['reference'])
    observe('fixed-initial',mode=0)
    type_at('band','-1')
    observe('draft-minus-one',mode=0,draft=True)
    c.key('Enter')
    observe('entered-minus-one',mode=-1)
    for route in ['layers','escape']:
        type_at('band','1')
        observe(route+'-pending',mode=-1,draft=True)
        if route=='layers':c.click(*ui['layers'])
        else:c.key('Escape')
        observe(route+'-closed',mode=-1)
        open_menu(route+'-reopened')
        c.click(*ui['band'])
        observe(route+'-fresh',mode=-1,draft=True)
        c.key('Enter')
        observe(route+'-accepted-fresh',mode=-1)
    type_at('band','0')
    observe('outside-pending',mode=-1,draft=True)
    outside=n['point'](anchor,c,2,4)
    assert n['sample'](c.pixels(),c,outside)==n['BACKGROUND']
    c.click(*outside)
    observe('outside-accepted',mode=0)
    open_menu('outside-reopened')
    type_at('band','0.5')
    observe('invalid-draft',mode=0,draft=True)
    c.key('Enter')
    observe('invalid-rejected',mode=0)
    type_at('band','1',True)
    observe('entered-one',mode=1)
    c.click(*ui['follow'])
    observe('switched-follow')
    c.key('Escape')
    for text,tick,tag in [('0.01',1,'plus'),('-0.01',-1,'minus')]:
        type_at('height',text,True)
        observe('height-'+tag,ticks=tick)
    n['model'](c,'layers-no-edit',original)
