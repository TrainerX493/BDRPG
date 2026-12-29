import json, time, hashlib, subprocess
from pathlib import Path
def run(check):
    control=Path(__file__).parent/'actions'
    ident=check.out.name
    base=control/ident
    base.mkdir(parents=True, exist_ok=False)
    seq=0
    def write(name,obj):
        tmp=base/(name+'.tmp')
        tmp.write_text(json.dumps(obj,indent=2))
        tmp.replace(base/name)
    def state(name):
        raw=(check.project/'project.json').read_bytes()
        data=json.loads(raw)
        summary=[]
        for m in data['maps']:
            rec=m['records']
            summary.append([m['name'], len(rec['floors']), len(rec['boundaries']), hashlib.sha256(json.dumps(rec,sort_keys=True).encode()).hexdigest()])
        check.record('saved-project',name=name,sha256=hashlib.sha256(raw).hexdigest(),maps=summary)
        snapshot=check.out/(name+'.json')
        snapshot.write_bytes(raw)
    state('initial')
    write('ready',check.result)
    while True:
        seq+=1
        item=base/f'{seq}.json'
        while not item.exists():
            time.sleep(0.04)
        operations=json.loads(item.read_text())
        check.step(f'{seq} {operations[-1]}')
        for op,*args in operations:
            if op in ['click','key','drag','move','wheel','capture']:
                getattr(check,op)(*args)
            elif op=='save':
                check.key('Ctrl+S')
                time.sleep(0.18)
                check.settle()
                state(*args)
            elif op=='state':
                state(*args)
            elif op=='pause':
                time.sleep(*args)
            elif op=='focus-loss':
                socket,=check.runtime.glob('sway-ipc.*.sock')
                for target in ['review-empty','1']:
                    check.record('private-workspace',name=target)
                    subprocess.run(['swaymsg','-s',str(socket),'workspace',target],check=True,stdout=subprocess.PIPE)
                    time.sleep(0.35)
                check.settle()
            elif op=='down':
                check.record('down',at=args)
                check.seat.move(tuple(args))
                time.sleep(0.12)
                check.seat.button('left',True)
                time.sleep(0.2)
            elif op=='up':
                check.record('up',at=args)
                if args:
                    check.seat.move(tuple(args))
                    time.sleep(0.15)
                check.seat.button('left',False)
                check.settle()
            elif op=='hold':
                check.record('hold',key=args[0])
                check.press(args[0])
                time.sleep(0.2)
            elif op=='release':
                check.record('release')
                check.release()
                check.settle()
            elif op=='stop':
                write(str(seq)+'.done',operations)
                return
            else:
                raise ValueError(op)
        write(str(seq)+'.done',operations)
