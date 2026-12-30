import hashlib,json
def run(check):
    key,click,move,cap=check.key,check.click,check.move,check.capture
    w,h=check.size
    scale=check.options.scale
    cx,cy,height,finish,size,steps,frame={
      (1280,1):(564,382,(385,34),(659,34),(356,55),(598,34),(210,67,919,697)),
      (1280,1.5):(527,425,(576,51),(338,115),(429,141),(575,82),(316,164,738,686)),
      (1366,1):(607,395,(385,34),(659,34),(985,34),(598,34),(210,45,1005,745)),
      (1366,1.5):(569,434,(576,51),(546,82),(588,114),(455,82),(316,132,822,734))
    }[w,scale]
    left,top,right,bottom=frame
    unit=56*scale
    c=check.project/'project.json'
    original=c.read_bytes()
    def point(x,z):
        pos=(round(cx+(x-.5)*unit),round(cy+(z-.5)*unit))
        assert left<pos[0]<right and top<pos[1]<bottom,pos
        return pos
    def hover(name,x,z):
        check.step(name)
        move(*point(x,z))
        cap(name)
        check.record('world',x=x,z=z,name=name,frame=frame,unit=unit)
    def save(name):
        check.step(name)
        p=c.stat()
        key('Ctrl+S')
        check.until(lambda:(c.stat().st_ino,c.stat().st_mtime_ns)!=(p.st_ino,p.st_mtime_ns),10,'save replacement')
        data=c.read_bytes()
        (check.out/(name+'.json')).write_bytes(data)
        check.record('saved',name=name,sha256=hashlib.sha256(data).hexdigest())
        cap(name)
        return data
    def level(s):
        click(*height)
        key('Ctrl+A')
        for k in s:key(k)
        cap('typed-'+s)
    key('Ctrl+F')
    initial=save('initial')
    assert json.loads(initial)==json.loads(original)
    hover('west',.1,.5)
    hover('east',.9,.5)
    hover('north',.5,.1)
    hover('empty',.5,1.5)
    hover('other-face',1.1,.5)
    move(100,round(260*scale))
    cap('leave')
    key('Ctrl+B')
    hover('fill',.9,.5)
    key('Ctrl+F')
    hover('floor',.9,.5)
    click(*size)
    hover('size2',.9,.5)
    click(*size)
    hover('size3',.9,.5)
    click(*size)
    click(*finish)
    hover('finish-east',.9,.5)
    hover('finish-opposite',1.1,.5)
    hover('finish-west',.1,.5)
    hover('finish-wrong',.9,2.5)
    click(*finish)
    level('0.13')
    hover('level',.9,2.5)
    hover('refused',3.5,2.5) if right>cx+3*unit else None
    hover('inactive',3.9,.5) if right>cx+3.4*unit else None
    click(*finish)
    click(*steps)
    click(*size)
    click(*size)
    hover('stamp',-.1,-1.5)
    click(*size)
    click(*steps)
    click(*finish)
    hover('before-map',.9,2.5)
    assert save('hover-only')==initial
    check.record('hover-no-edit',equal=True)
    click(round(80*scale),round(121*scale))
    cap('map2')
    click(round(80*scale),round(100*scale))
    cap('map1')
    hover('return',.9,2.5)
    assert save('map-return')==initial
    key('Ctrl+M')
    check.drag(*point(.2,2.2),round(.45*unit),round(.45*unit))
    cap('selected')
    key('Ctrl+C')
    cap('copied')
    key('Ctrl+F')
    hover('caption',.9,2.5)
    key('Ctrl+V')
    move(*point(.5,1.5))
    cap('paste')
    key('Escape')
    key('Ctrl+F')
    assert save('selected-hover')==initial
    hover('fresh',.9,.5)
    pos=point(.5,1.5)
    click(*pos)
    painted=save('painted')
    before=json.loads(initial)
    after=json.loads(painted)
    assert after['maps'][1]==before['maps'][1]
    a=after['maps'][0]['records']
    b=before['maps'][0]['records']
    added=[x for x in a['floors'] if x not in b['floors']]
    assert len(added)==1 and added[0][1]==dict(x=0,z=1,level_tenths=13),added
    assert all(x in a['floors'] for x in b['floors'])
    key('Ctrl+Z')
    undone=save('undo')
    assert json.loads(undone)['maps'][0]['records']['floors']==b['floors']
    hover('with-redo',.9,2.5)
    hover('with-redo2',.1,.5)
    assert save('retained')==undone
    key('Ctrl+Shift+Z')
    assert save('redo')==painted
    check.record('history',retained=True,redo_exact=True)
