from gate import *
import re,json
def publish(text):
    p=D/'review-in-progress.md'
    tmp=p.with_suffix('.part')
    tmp.write_text(text)
    tmp.replace(p)
def controls():
    basic=(D/'review.md').read_text()
    full=(D/'progress.txt').read_text()
    good=[]
    for i,name in enumerate((D/'new-tests.txt').read_text().splitlines(),1):
        outputs=[]
        for file in D.glob(f'*-{i:02}.log'):
            log=file.read_text()
            match=re.search(r'panicked at ([^\n]+):\n(.+)',log)
            if '1 failed' in log and name+' ... FAILED' in log and match:
                outputs.append((file.stem,match[1],match[2][:104]))
            elif name+' ... ok' in log:
                outputs.append((file.stem,'survived',''))
        good.append(f'| {i} | `{name.split("::")[-1]}` | ok | '+(' / '.join(f'{a} `{b}` {c}' for a,b,c in outputs) if outputs else 'pending')+' |')
    part='''

Stock release built in 654.7 s, 443 compile records, 202394816 bytes. SHA256 `e628e3d20d9140bca33810051a3291ad634f4f5e57b30fd267d752b5a349c7d8`. The binary contains the trial commit, and the build output records BDRPG_DIRTY=false. Initial receipt parsing used the wrong Cargo layout, corrected to read run/stdout. No rebuild. Guarded tools/verify-desktop.sh exited 0 in 82.5 s, 648 passed including 12/12 named, 12 native-independent batched input cases and folder portal modes with both intended portal failures. See verify.log and binary.log.

Independent fixture source fixture.rs, manifest `79f5e1c6f045b7aca95b0aba678abf558a26020d6d6134540f90c400d14a7819`. The first export lacked the empty directory, so I created it and reran the same generator, verified round-trip equality and used these exact bytes throughout. Hall has a three-cell eastbound smooth run, step with open foreground, two doorways with authored walls behind, stacked levels, generated exterior and a northbound walk. Loft reuses IDs with a different layout. Empty and Deck cover no geometry and a custom surface. No random seed.

Independent 728×590 survey uses authored metre extents and direct screen samples without the renderer's fit, point or sample helpers. First run failed my Side wall depth expectation (survey.rs:55), because I used the back face. Wall 105 spans X −6.1 to −5.9 m. The west face is at +6.1 depth. The corrected test-only patch passed all 24 observations, including the four independently evaluated ramp pixel centres. Original and corrected logs and patches retained. Both eyes see through the jambs to the authored wall, and the lintel is visible in Top. Step depth 4 m, stacked floor height 4 m. The corrected probe did not change any product or authored tests.

## Intended failures

Fresh detached specimens each initialized with a guarded locked offline Cargo check for bdrpg. Private same-trial registry-only release unit reflinks verified against desktop lock and separate inodes. Local bdrpg, editor-model and bdrpg-editor rebuilt. Source patches, executable hashes, commands and assertion text in named logs and progress.txt. Clean column refers to the stock release.

| # | Test | Clean | Control and first failure |
|---|---|---|---|
'''
    publish(basic+part+'\n'.join(good)+'\n')
if __name__=='__main__': controls()
