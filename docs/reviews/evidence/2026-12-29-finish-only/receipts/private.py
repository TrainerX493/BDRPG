import runpy, subprocess as sp, sys, os, tempfile, pathlib, time, json, shutil
from pathlib import Path
script,editor,project,route,output=map(Path,sys.argv[1:])
n=runpy.run_path(str(script))
home=output/'home'
home.mkdir()
config=output/'sway.conf'
config.write_text('xwayland disable\noutput HEADLESS-1 mode 1366x768 scale 1\ndefault_border none\n')
guard=sp.Popen(['/bin/sh','-c',n['GUARD']],env={'PATH':os.defpath},stdin=sp.PIPE,stdout=sp.PIPE,stderr=sp.DEVNULL,start_new_session=True)
runtime=Path(guard.stdout.readline().decode().strip())
assert runtime.is_absolute()
renderer='gles2' if list(Path('/dev/dri').glob('renderD*')) else 'pixman'
env={'PATH':os.environ['PATH'],'LANG':'C.UTF-8','HOME':str(home),'XDG_RUNTIME_DIR':str(runtime),
     'XDG_SESSION_TYPE':'wayland','WLR_BACKENDS':'headless','WLR_HEADLESS_OUTPUTS':'1',
     'WLR_LIBINPUT_NO_DEVICES':'1','WLR_RENDERER':renderer,
     'RUST_LOG':'warn,bevy_render::renderer=info','DBUS_SESSION_BUS_ADDRESS':f'unix:path={runtime}/none',
     'PULSE_SERVER':f'unix:{runtime}/none'}
status={'status':'interrupted','reason':'unknown','renderer':renderer}
procs=[]
try:
    def start(name,*cmd):
        p=sp.Popen(['/bin/sh','-c',n['LAUNCH'],str(output/(name+'.log')),*cmd],cwd=output,env=env,
                   stdin=sp.DEVNULL,stdout=guard.stdin,stderr=sp.STDOUT,start_new_session=True)
        procs.append(p)
        return p
    sway=start('sway',shutil.which('sway'),'-c',config)
    until=time.monotonic()+15
    while True:
        display=next((p for p in runtime.glob('wayland-*') if p.is_socket()),None)
        if display:break
        if sway.poll()!=None or time.monotonic()>until:raise RuntimeError('Sway did not start')
        time.sleep(.05)
    env['WAYLAND_DISPLAY']=display.name
    args=[editor,project,'--map','1','--elevation','0.3','--size','1366x768','--scale','1','--color-elevations','on','--view','0.5,0.5,56','--tour',route,output/'take']
    status['command']=list(map(str,args))
    status['sha256']=n['sha256'](editor)
    rc=start('editor',*args).wait(250)
    status['exit']=rc
    assert rc==0
    status.update(status='passed',reason=None)
except BaseException as err:
    status.update(status='failed',reason=repr(err))
    raise
finally:
    guard.stdin.close()
    for proc in procs:proc.wait(10)
    assert guard.wait(10)==0
    (output/'result.json').write_text(json.dumps(status,indent=2))
