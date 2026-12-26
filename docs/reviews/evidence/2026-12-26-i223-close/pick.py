import subprocess,time
def run(c):
    c.step('hold real picker request through two closes')
    c.click(512,432)
    c.key('Ctrl+O')
    c.until(lambda:(c.out/'waiting').exists(),5,'OpenFile')
    c.capture('waiting')
    sock=next(c.runtime.glob('sway-ipc*.sock'))
    for _ in range(2):
        subprocess.run(['swaymsg','-s',str(sock),'kill'],check=True)
        time.sleep(.4)
    c.capture('closed')
    (c.out/'reply').touch()
    time.sleep(.8)
    c.capture('reply')
    c.key('Escape')
    c.capture('stay')
