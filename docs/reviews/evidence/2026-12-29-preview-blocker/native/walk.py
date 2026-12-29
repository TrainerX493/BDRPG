from pathlib import Path
import time,subprocess,json,hashlib,shutil,os
def run(c):
    base=Path(__file__).parent
    here=c.out
    commandfile=base/(here.name+'.cmd')
    fn=here/'project/project.json'
    initial=fn.read_bytes()
    def digest(p):return hashlib.sha256(p).hexdigest()
    assert digest(initial)=='56c792ffa1b4dfb5bf28d2da9ec9613ae3190caa738c38c64169f0fd66ad7494'
    def ipc(*cmd):
        sock=next(c.runtime.glob('sway-ipc.*.sock'))
        res=json.loads(subprocess.check_output(['swaymsg','-s',str(sock),'-r',*cmd]))
        if isinstance(res,list):assert all(m['success'] for m in res)
        return res
    def focus(tag):
        tree=ipc('-t','get_tree')
        def leaves(n):
            if n.get('pid'):yield {k:n[k] for k in ('focused','pid','rect','app_id','id')}
            for child in n['nodes']+n['floating_nodes']:yield from leaves(child)
        info=list(leaves(tree))
        c.record('sway-focus',tag=tag,windows=info)
        return info
    def hook(op):
        inner=getattr(c.seat,op)
        def wrapped(*args):
            inner(*args)
            c.record('ack',op=op,args=args)
        return wrapped
    for op in ['move','button','key','modifiers','wheel']:setattr(c.seat,op,hook(op))
    def save(name):
        c.key('Ctrl+S')
        c.until(lambda:fn.exists(),4,'saved model')
        b=fn.read_bytes()
        data=json.loads(b)
        (here/(name+'.json')).write_bytes(b)
        c.record('save',name=name,sha256=digest(b),allocations=[m['records']['allocations'] for m in data['maps']])
        return data
    def capture(name):
        assert not (here/(name+'.png')).exists()
        c.capture(name)
    commands={'click':c.click,'move':c.move,'drag':c.drag,'key':c.key,'press':c.press,'release':c.release,'button':lambda state:c.seat.button('left',bool(state)),'wait':time.sleep,'settle':c.settle,'shot':capture,'save':save,'focus':focus,'workspace':lambda n:ipc('workspace',str(n)),'wheel':c.wheel}
    focus('start')
    index=0
    while True:
        c.until(lambda:commandfile.exists(),240,'next steps')
        actions=json.loads(commandfile.read_text())
        commandfile.rename(here/f'steps-{index}.json')
        index+=1
        for action in actions:
            name,*args=action
            c.step(' '.join(map(str,action)))
            if name=='end':return
            if name=='equal':
                a,b=[json.loads((here/(p+'.json')).read_bytes()) for p in args]
                assert a==b,(args,'models differ')
                c.record('equal-models',names=args)
            else:commands[name](*args)
        (here/f'done-{index}').touch()
