import sys,os,time,subprocess,json,pathlib,signal,shutil
out=pathlib.Path(__file__).parent
name,argv=sys.argv[1:]
argv=json.loads(argv)
log=out/(name+'.log')
def receipt(s):
    line=time.strftime('%FT%TZ',time.gmtime())+' '+name+' '+s+'\n'
    p=out/'progress.txt'
    tmp=out/'progress.new'
    tmp.write_text((p.read_text() if p.exists() else '')+line)
    tmp.replace(p)
    print(line,flush=True)
def free():
    return shutil.disk_usage(out).free
with log.open('x') as f:
    receipt(f'{os.getcwd()} {argv} free={free()}')
    assert free()>10*2**30
    assert not subprocess.run(['pgrep','-x','cargo|rustc|clippy-driver|bdrpg-editor'],stdout=f).returncode==0
    proc=subprocess.Popen(argv,stdout=f,stderr=subprocess.STDOUT,start_new_session=True)
    low=free()
    with (out/(name+'.disk')).open('x') as samples:
        while proc.poll() is None:
            low=min(low,free())
            print(time.time(),free(),file=samples,flush=True)
            if low<7*2**30:
                os.killpg(proc.pid,signal.SIGTERM)
                receipt('disk stop')
                break
            time.sleep(1)
    rc=proc.wait()
    receipt(f'exit={rc} minfree={low} free={free()}')
    sys.exit(rc)
