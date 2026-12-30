import os, time, signal
def run(check):
    check.move(512, 717); check.settle(); time.sleep(3)
    pid = next(p.pid for n, p in check.processes if n == "editor")
    comm = lambda p: open(f"/proc/{p}/comm").read().strip()
    # the launcher shell execs the editor, so pid is the editor itself
    cpu = lambda: sum(map(int, open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()[11:13]))
    from collections import Counter
    import re
    print(comm(pid), "threads", sorted(Counter(re.sub(r"[ (\d].*", "", open(f"/proc/{pid}/task/{t}/comm").read().strip()) for t in os.listdir(f"/proc/{pid}/task")).items()))
    a = cpu(); time.sleep(12); print("idle cpu ticks in 12 s", cpu() - a, "rss MB", int(open(f"/proc/{pid}/statm").read().split()[1]) * 4 // 1024, flush=True)
