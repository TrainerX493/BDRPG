from gate import *
import json,re
def report():
    s="""# PR #396 independent primary review of #395

Second Lead's owner-authorized editor lane. Fresh Codex Xhigh reviewer, no implementation role. Read-only Geometry navigation, clipping, input ownership and compatibility under Master §7, UI Inspect the geometry and Test Plan #395. No kernel, storage, Bend, proof, hardware or broader P3 claims.

Master `"""+master+"`, source `"+head+"`, GitHub merge trial `"+trial+"""` with those parents in that order, tree `a6bf4f4898b33a050b4a5d71596b327a4b890fc9`. Local detached worktree. Receipts in `~/.cache/bdrpg/review-i395-e52c3371-full`. Exact commands, durations, exits, disk, quota and clean/live references in progress.txt, per-check logs named there.

## Hosted checks

I checked completed job steps and actual actions/checkout output, Rust 1.100.1 x86_64 Linux. Push checked out source, PR checked out the trial. Both Desktop jobs passed fmt, default and remote all-target Clippy with warnings denied, default dev build and locked unoptimized tests. 658 default and 664 remote, zero failures or ignored. All 10 new and two strengthened names appeared exactly once and passed in each. Both Verify jobs completed tools/verify.sh and 3 Chromium tests. No duplicate local debug suites or Clippy.

"""
    for k,j in json.loads((D/'r1c-jobs.json').read_text()).items():
        s+=f"- [{k}]({j['html_url']}) — `ci-{k}.log`\n"
    s+="""
I read the ten source and correction reports retained by comment number. The initial inventory fixture failure and R1b primary divider witness failure are superseded by the final exact tests. R1c's distinct prior-visible and current-permission checks protect denied/stale middle presses, including the frame of Undo. The wheel plugin extracts Geometry-associated and ambiguous input before egui smoothing, then checks frame, layer, rect and image key. Pinned Bevy routes pointer/button events separately from wheel, which lacks a position. Batched egui results alone cannot establish OS event timing.

## Local results

Offline locked Rust 1.100.1, four jobs, serial scopes with MemoryMax=6G and MemorySwapMax=0. Normal cold release in desktop/target. Type checks have their own output. No cross-PR cache. Commands and actual exits below.

"""
    progress=(D/'progress.txt').read_text()
    for l in progress.splitlines():
        if ' exit=' in l and not re.search(r' (routing|projection)-\d+',l):s+='- '+l.split(' ',1)[1]+'\n'
    if (D/'binary.log').exists():s+='\nRelease '+(D/'binary.log').read_text().splitlines()[0]+' bytes and compile records as labeled. Embedded clean trial.\n'
    if 'stock release 12/12' in progress:
        s+='\n'+next(l for l in progress.splitlines() if 'stock release 12/12' in l)+'\nStock verify-desktop.sh also ran the 12 batched pointer/modifier modes and isolated portal success, failure, cancellation and control cases.\n'
    if 'baseline validated' in progress:
        s+='\n'+next(l for l in progress.splitlines() if 'baseline validated' in l)+'\n'
    if 'survey executable' in progress:
        s+='\n'+next(l for l in progress.splitlines() if 'survey executable' in l)+'\n'
    if 'probe2 exit=0' in progress:
        s+='\nThe first probe used an incorrect ramp intercept at x=-2 instead of x=-1. It failed at the first depth check (probe.log). Corrected survey2.rs compiled against the trial release dependencies with copied scene sources and appended probe only. Literal signed checker, ramp depth, off-center anchor, shifted edges, cropped door jambs, lintel, backing wall and step, plus 247 samples per draw order and four outside edges. See probe2.log.\n'
    s+='\n## Intended failures\n\n'
    for l in progress.splitlines():
        if ' executable ' in l or ' reflink ' in l or ' patch ' in l:s+=l+'\n\n'
    s+='| Test | Clean release | Control, exit and first failure |\n|---|---|---|\n'
    for i,t in enumerate((D/'new-tests.txt').read_text().splitlines()+(D/'extended-tests.txt').read_text().splitlines(),1):
        r=[]
        for f in D.glob(f'*-{i:02}.log'):
            log=f.read_text()
            if f.stem=='projected-06':continue
            m=re.search(r'panicked at ([^\n]+):\n(.+)',log)
            ex=next((l.split('exit=')[1].split()[0] for l in progress.splitlines() if f.stem+' exit=' in l),'?')
            r.append(f.stem+' '+ex+' '+(m[1]+' '+m[2] if m else log[-100:]).replace('|','/'))
        s+=f"| {t.split('::')[-1]} | {'ok' if 'stock release 12/12' in progress else 'pending'} | {'; '.join(r) or 'pending'} |\n"
    s+='\nThe first patch preparation stopped on an ambiguous replacement before compilation. I narrowed it in a new specimen. I also misindexed the control names by putting the extended tests first. The projected-06 log is an incidental pass of the divider test against a renderer control. I corrected the index and used the original compiled binary for the three remaining projection-group cases. The first continuation stopped when a glob included nonexecutables. The corrected selection requires an executable and matching SHA.\n'
    s+='\n## Native\n\n'
    for p in sorted(D.glob('*/result.json')):
        s+=p.parent.name+' '+p.read_text()+'\n'
    s+='\n'+(D/'conclusion.md').read_text() if (D/'conclusion.md').exists() else '\nPending remaining gates. REVIEW INCOMPLETE\n'
    p=D/'review-report.md'
    tmp=p.with_suffix('.tmp')
    tmp.write_text(s)
    tmp.replace(p)
if __name__=='__main__':report()
