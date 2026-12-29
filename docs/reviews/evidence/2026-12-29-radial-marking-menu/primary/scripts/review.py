import guarded_review as g, pathlib as p, json, re, subprocess as s, sys, hashlib, os, difflib, shutil
d=p.Path(__file__).resolve().parent
w=p.Path("$HEAD_WORKTREE")
head="72ccd5524dc3a0dc9c8708f701ddc8e72eed5d9c"
base="52fd2dda5117b7be4bf296a6a7db146021a9797f"
trial="894fc3b478a49d1324aaf321255881f73626c03e"
debug=d/"debug"
def git(*args):
    return s.check_output(["git",*args],cwd=w).decode()
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def receipt():
    records={}
    for line in (d/"progress.txt").read_text().splitlines():
        date,label,action=line.split(" ",2)
        if action.startswith("cwd="):
            records[label]=dict(start=date,command=action,status="in progress or interrupted",reason="pending exit receipt")
        elif action.startswith("exit "):
            rec=records[label]
            rec.update(exit=int(action.split()[1]),end=date,status="completed",reason=None,sha256=sha(d/(label+".log")))
            if rec["exit"]:rec.update(status="nonzero",reason="inspect log")
    for f in d.glob("*/result.json"):
        records[f.parent.name]=json.loads(f.read_text())
    result=dict(head=head,base=base,trial=trial,tree=git("rev-parse","HEAD^{tree}").strip(),commands=records)
    (d/"results.json").write_text(json.dumps(result,indent=2))
def check_refs(label):
    g.execute(d,label,["git","ls-remote","origin","refs/heads/master","refs/pull/388/head","refs/pull/388/merge"],w,g.env())
    assert [l.split()[0] for l in (d/(label+".log")).read_text().splitlines()]==[base,head,trial]
    assert git("status","--porcelain")=="" and git("rev-parse","HEAD").strip()==head
def snapshot():
    assert git("rev-parse","HEAD").strip()==head
    assert not git("status","--porcelain")
    path=d/"source"
    path.mkdir()
    archive=d/"source.tar"
    g.execute(d,"archive",["git","archive","--format=tar","--output",str(archive),head],w,g.env())
    assert s.check_output(["git","get-tar-commit-id"],stdin=archive.open("rb")).decode().strip()==head
    g.execute(d,"unpack",["tar","-xf",str(archive),"-C",str(path)],w,g.env())
    print("source",sha(archive),flush=True)
    (d/"source.sha256").write_text(sha(archive))
def inventory():
    names=[line.split(": test")[0] for line in (d/"list.log").read_text().splitlines() if line.endswith(": test")]
    assert len(names)==625
    diff=git("diff","-U0",base,head,"--","desktop/src")
    (d/"source.diff").write_text(diff)
    changes={}
    for file in json.loads((d/"changed-tests-estimate.json").read_text()):
        src=(w/file).read_text().splitlines()
        section=git("diff","-U0",base,head,"--",file)
        changed=set()
        for start,count in re.findall(r"^@@ -[^ ]+ \+(\d+)(?:,(\d+))? @@",section,re.M):
            changed.update(range(int(start),int(start)+int(count or 1)))
        for i,line in enumerate(src):
            m=re.match(r"\s*fn (\w+)\(",line)
            if not m or "#[test]" not in src[i-1]:continue
            end=next(j for j in range(i+1,len(src)) if src[j]==" "* (len(line)-len(line.lstrip()))+"}")
            if changed.intersection(range(i+1,end+2)):
                full,=[n for n in names if n.endswith("::"+m[1])]
                changes[full]=dict(file=file,line=i+1,end=end+1)
    estimate=set(sum(json.loads((d/"changed-tests-estimate.json").read_text()).values(),[]))
    print("changed",len(changes),"estimate only",estimate-{n.split("::")[-1] for n in changes},"additional",{n.split("::")[-1] for n in changes}-estimate)
    (d/"changed.json").write_text(json.dumps(changes,indent=2))
    guard=re.compile(r"^input::|^inspect::|^workspace::tests::(pending|map_view|selection|guards)::|^palette::|^shortcuts::.*(preview|shortcut|palette|field|focus|map|press|hold)|^canvas::.*(zoom|view_band|draft|elevation|hover)|^.*::.*(mismatch|modal|ownership|numeric|spinner|mixed_owner|paste|raw_.*(ime|field|input)|preview_.*(button|control|key|focus)|focus_loss|elevation_.*(exact|draft))")
    wanted=sorted(set(changes)|{n for n in names if guard.search(n)})
    (d/"focused.txt").write_text("\n".join(wanted)+"\n")
    return wanted
def probes3():
    files={"desktop/src/workspace/tests/selection.rs":"independent.rs","desktop/src/input.rs":"raw.rs"}
    changes={}
    for f,probe in files.items():
        src=(w/f).read_text()
        changes[f]=[(src,src+"\n"+(d/probe).read_text())]
    src,target=specimen("independent3",changes)
    g.cargo(d,"probes3",src,target,["test","--locked","--offline","primary_review_","--","--nocapture","--test-threads=1"])
    log=(d/"probes3.log").read_text()
    assert "4 passed; 0 failed" in log
    print(log[-1500:])
def focused():
    tests=inventory()
    g.cargo(d,"focused",w,debug,["test","--locked","--offline","--","--exact",*tests])
    log=(d/"focused.log").read_text()
    assert set(re.findall(r"^test (\S+) \.\.\. ok$",log,re.M))==set(tests)
    print("verified",len(tests),flush=True)
def specimen(name,changes):
    path=d/name
    path.mkdir()
    src=path/"src"
    target=path/"target"
    g.execute(d,name+"-src",["cp","-a","--reflink=always",str(d/"source"),str(src)],w,g.env())
    old=debug/"debug"
    new=target/"debug"
    patch=""
    for f,replacements in changes.items():
        orig=(src/f).read_text()
        assert orig==(w/f).read_text()
        changed=orig
        for before,after in replacements:
            assert changed.count(before)==1,(name,f,before,changed.count(before))
            changed=changed.replace(before,after)
        patch+="".join(difflib.unified_diff(orig.splitlines(True),changed.splitlines(True),"a/"+f,"b/"+f))
        (src/f).write_text(changed)
    (d/(name+".patch")).write_text(patch)
    assert not list(old.rglob("*.so.tmp"))
    new.mkdir(parents=True)
    dest=new/"build"
    dest.mkdir()
    items=[str(f) for f in (old/"build").iterdir() if f.name!="bdrpg-editor"]
    assert items and not any(f.is_symlink() for f in (old/"build").rglob("*"))
    g.execute(d,name+"-seed",["cp","-a","--reflink=always","-t",str(dest),*items],w,g.env())
    assert not list(new.rglob("*bdrpg-editor*")) and not list(new.rglob("*bdrpg_editor*"))
    assert not any(f.is_symlink() for f in new.rglob("*"))
    return src,target
if __name__=="__main__":
    try:globals()[sys.argv[1]]()
    finally:receipt()
