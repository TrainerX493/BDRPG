"""Run in fresh, short, private scratch on Linux with Sway and Intel Vulkan. No input."""
from pathlib import Path
import sys, os, json, hashlib, time, subprocess as sp, socket, struct
asset,exe = map(lambda p:Path(p).resolve(),sys.argv[1:])
assert exe.name=='bdrpg-editor' and exe.is_file()
head='e012ab0703530190d90fae89764b317cae8a0956'
assert sp.check_output(['git','rev-parse','HEAD'],cwd=exe.parent).decode().strip()==head
assert not sp.check_output(['git','status','--porcelain'],cwd=exe.parent)
os.umask(0o077)
def sha(x): return hashlib.sha256(Path(x).read_bytes()).hexdigest()
print('release',sha(exe))
for f in ('mid','flank/mid','whole-range/mid','whole/mid',
          'fixtures/smooth-250','fixtures/smooth-300','fixtures/stepped-250','fixtures/stepped-300'):
    Path(f).mkdir(parents=True)
    p=Path(f)/'project.json'
    p.write_bytes((asset/p).read_bytes())
    print(p,sha(p))
# Stress-minor and stress-major: same 3.9 m, non-commensurate units, opposite turn.
for f,mm in [('odd',253),('thin',26)]:
    obj=json.loads(Path('mid/project.json').read_bytes())
    rec=obj['maps'][0]['records']
    rec['spatial']['dimensions']['elevation_mm']=mm
    rec['floors'][-1][1]['level_tenths']=-37
    Path(f).mkdir()
    p=Path(f)/'project.json'
    p.write_text(json.dumps(obj)+'\n')
    print(p,sha(p))
Path('right.json').write_bytes((asset/'tours/mid-dock.json').read_bytes())
Path('r300.json').write_bytes((asset/'tours/stepped-300.json').read_bytes())
Path('left.json').write_text('{"seed":253,"steps":["left"]}\n')
rt=Path('rt').resolve()
rt.mkdir(0o700)
for d in ('home','tmp','config','cache','data'): (rt/d).mkdir(0o700)
conf=rt/'c'
conf.write_text('xwayland disable\noutput HEADLESS-1 mode 1920x1080\ndefault_border none\ndefault_floating_border none\nseat seat0 fallback true\nfor_window [app_id=".*"] floating enable, border none\n')
usr=Path(os.sep)/'usr'
env=dict(PATH=os.pathsep.join(map(str,[usr/'bin',usr.parent/'bin'])),LANG='C.UTF-8',HOME=str(rt/'home'),XDG_RUNTIME_DIR=str(rt),
 XDG_CONFIG_HOME=str(rt/'config'),XDG_CACHE_HOME=str(rt/'cache'),XDG_DATA_HOME=str(rt/'data'),
 TMPDIR=str(rt/'tmp'),XDG_SESSION_TYPE='wayland',WLR_BACKENDS='headless',WLR_HEADLESS_OUTPUTS='1',
 WLR_RENDERER='gles2',WLR_LIBINPUT_NO_DEVICES='1',WLR_NO_HARDWARE_CURSORS='1',WGPU_BACKEND='vulkan',
 VK_DRIVER_FILES=str(usr/'share'/'vulkan'/'icd.d'/'intel_icd.json'),NO_AT_BRIDGE='1')
def snap(f,tag,theme,turn='right'):
    size,scale={'s':('1280x720','1'),'l':('1760x1000','1.9541985'),'m':('1366x768','1.25')}[tag]
    name=f.replace('/','-')+'-'+tag+'-'+theme
    args=[f,'--size',size,'--scale',scale,'--theme',theme,'--map','1','--view','1.5,1.75,33',
         '--elevation','0','--color-elevations','on','--tour',turn+'.json',name]
    print('bdrpg-editor',*args,flush=True)
    assert seat.poll() is None and not Path(name).exists()
    with open(name+'.log','xb') as log:
        sp.run([str(exe),*args],env=env,stdin=sp.DEVNULL,stdout=log,stderr=sp.STDOUT,timeout=90,check=True)
    o=Path(name)
    for i in range(10):
        v=json.loads((o/f'{i:04}.json').read_bytes())
        assert v['commit']==head and v['dirty'] is False and v['preview_3d']['sample']['frame']==i
    print('png0,trace,all-png+sidecars',sha(o/'0000.png'),sha(o/'trace.jsonl'),
          hashlib.sha256(b''.join(x.read_bytes() for x in sorted(o.glob('000*')))).hexdigest(),
          v['preview_3d']['viewport_points'],v['renderer']['driver_info'],flush=True)
with open('sway.log','xb') as log:
    seat=sp.Popen(['sway','-c',str(conf)],env=env,stdin=sp.DEVNULL,stdout=log,stderr=sp.STDOUT)
    try:
        for _ in range(125):
            sockets=[p for p in rt.glob('wayland-*') if p.is_socket()]
            if sockets: break
            assert seat.poll() is None
            time.sleep(.08)
        assert len(sockets)==1
        with socket.socket(socket.AF_UNIX) as c:
            c.settimeout(2)
            c.connect(str(sockets[0]))
            pid,uid,_=struct.unpack('3i',c.getsockopt(socket.SOL_SOCKET,socket.SO_PEERCRED,12))
            assert (pid,uid)==(seat.pid,os.getuid())
        env['WAYLAND_DISPLAY']=sockets[0].name
        for tag in ['s','l']:
            for theme in ['dark','light']: snap('mid',tag,theme)
            for f in ('flank/mid','whole-range/mid','whole/mid'): snap(f,tag,'light' if tag=='s' else 'dark')
        for mode in ('stepped','smooth'):
            for mm in (250,300): snap(f'fixtures/{mode}-{mm}','l','dark','right' if mm==250 else 'r300')
        for f in ('odd','thin'):
            for tag in ('m','l'): snap(f,tag,'light','left')
    finally:
        seat.terminate()
        seat.wait(timeout=10)
