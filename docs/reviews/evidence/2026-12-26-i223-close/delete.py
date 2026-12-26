import subprocess,time
def run(c):
    c.step('close twice before deleting on a clean project')
    c.click(55,104,'right')
    c.click(82,183)
    c.move(1054,607)
    c.capture('delete')
    sock=next(c.runtime.glob('sway-ipc*.sock'))
    for _ in range(2):
        subprocess.run(['swaymsg','-s',str(sock),'kill'],check=True)
        time.sleep(.4)
    c.capture('closed')
    c.click(430,392)
    c.capture('choice')
    c.key('Escape')
    c.capture('stay')
