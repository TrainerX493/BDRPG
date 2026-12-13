"""Independent R1 model and proof mutation controls; invoke with the same tools as replay.py."""
from pathlib import Path
from tempfile import TemporaryDirectory
from hashlib import sha256
import os, re, shutil, subprocess
def must(ok,msg):
    if not ok: raise ValueError(msg)
def review(work,home):
    for row in ['bin/bend','bend2/base.bend','bend2/bendtt.lean']:
        dest=home/row
        dest.parent.mkdir(parents=True,exist_ok=True)
        shutil.copy2(Path(os.environ['BEND_HOME'])/row,dest)
    env=dict(os.environ,HOME=str(home.parent),BEND_HOME=str(home),PATH=str(home/'bin')+os.pathsep+os.environ['PATH'])
    def run(*cmd):
        return subprocess.run(cmd,env=env,cwd=work,text=True,capture_output=True,timeout=150)
    def reject(topic,file,old,new,reason):
        path=work/file
        original=path.read_text()
        must(original.count(old)==1,(file,old))
        path.write_text(original.replace(old,new))
        try:
            out=run('bend',topic+'_proof.bend','--verdict')
            log=out.stdout+out.stderr
            where=re.search(r'Location: [^\s]+',log)
            must(out.returncode==1 and reason in log,(file,log[-500:]))
            print(topic,file,old.strip()[:22],'rejected:',where[0] if where else reason)
        finally: path.write_text(original)
    for file in Path('verification').glob('*.bend'): shutil.copyfile(file,work/file.name)
    for topic in ['heading','plan']:
        src=topic+'_proof.bend'
        root=topic+'__law_3a_'+('heading__request' if topic=='heading' else 'plan__compilation')+'__equivalence'
        out=run('bend',src,'--verdict')
        must(out.returncode==0 and 'ALL PROOFS CHECK' in out.stdout+out.stderr,out.stdout+out.stderr)
        k,=list((home/'bendtt').glob('*/bendtt'))
        dst=work/'test.bendtt'
        out=run('bend',src,'-o',dst)
        must(out.returncode==0,out.stderr)
        text=dst.read_text()
        blocks={}
        for block in text.strip().split('\n\n'):
            name,content=block.split(' : ',1)
            must(name not in blocks and ' =\n' in content,name)
            blocks[name]=content
        seen=set()
        def visit(n):
            if n in seen: return
            seen.add(n)
            for x in re.findall(r'[\w.]+',blocks[n]):
                if x in blocks: visit(x)
        visit(root)
        unused=[n for n in blocks if n.startswith(topic+'__') and n not in seen]
        print(topic,'reachable',len(seen),'/',len(blocks),'unused (topic-prefixed)',unused)
        print(root,blocks[root][:780])
        must(not re.search(r'\?|@unsafe|\b(?:unsafe|admit|sorry|postulate|axiom|TODO|foreign)\b',text),'unknown term')
        for x in (['connections_3a_request__heading','heading__spec_3a_heading__spec','connections_3a_all__headings','heading__only_3a_ext','heading__turns_3a_negative'] if topic=='heading' else ['plan__law_3a_compile__plan','connections_3a_connections','connections_3a_valid','plan__spec_3a_plan__spec','plan__marks_3a_marks','plan__portals_3a_portals']):
            must(x in seen,x)
        if topic=='heading':
            old,new='heading__spec_3a_heading__spec +x0 x1 x2 +x3','heading__spec_3a_heading__spec +x2 x1 x0 +x3'
            oldsig,body=blocks[root].split(' =\n',1)
            must(old in oldsig,oldsig)
            newsig=oldsig.replace(old,new)
            dst.write_text(text.replace(root+' : '+oldsig,root+' : '+newsig))
            out=run(k,dst)
            must(out.returncode==1 and 'In '+root+':' in out.stdout+out.stderr,out.stdout+out.stderr)
            print('kernel rejected a swapped start/limit in the conclusion')
        reject(topic,src,'def L.','@unsafe def L.','SOME PROOFS FAIL')
        final=(work/src).read_text().split('def L.',1)[1].split('\n',1)[1]
        reject(topic,src,final,'  ?TODO\n','1 TODO found')
        if topic=='heading':
            reject(topic,'connections.bend','  Nat.is_lt(h, 32n)','  Nat.is_lt(h, 33n)','Location:')
            reject(topic,'heading_spec.bend','Nat.sub(31n, Nat.mod(n, 32n))','Nat.sub(30n, Nat.mod(n, 32n))','Location:')
        else:
            reject(topic,'connections.bend','Connection{s, d, ViaPortal{}} <> jumps(t)','Connection{d, s, ViaPortal{}} <> jumps(t)','Location:')
            reject(topic,'plan_spec.bend','Nat.is_le(distance(l, h), reach)','Nat.is_lt(distance(l, h), reach)','Location:')
        out=run('bend',src,'--verdict')
        must(out.returncode==0 and 'ALL PROOFS CHECK' in out.stdout+out.stderr,out.stdout+out.stderr)
        print(topic,'restored: passed; translation',sha256(text.encode()).hexdigest())
with TemporaryDirectory() as d:
    work=Path(d)
    review(work,work/'isolated-home'/'.bend')
