from release import *
sc=d/"native"
fixture=sc/"fixture"
cases=[f"{size}-s{scale}" for size in ("1280x720","1366x768") for scale in ("1","1.5")]
def prepare_native():
    assert not sc.exists()
    shutil.copytree(d/"native-scaffold",sc)
    g.execute(d,"native-hashes",["sha256sum","-c","SHA256SUMS"],sc,g.env())
    data=json.loads((sc/"settings.example.json").read_text())
    for role in roots:
        data["binary_sha256"][role]=sha(binaries[role])
        assert (d/(role+"-build.sha256")).read_text()==data["binary_sha256"][role]
    (sc/"settings.json").write_text(json.dumps(data,indent=2))
def run_native(prefix,role,case,step=None):
    label=prefix+"-"+role+"-"+case
    output=d/label
    size,scale=case.split("-s")
    opts=[str(roots[role]/"tools/native-check.py"),str(binaries[role]),str(fixture),str(output),"--size",size,"--scale",scale,"--limit","600"]
    if step:
        opts.extend(["--steps",str(sc/step),"--","--map","1","--elevation","0","--view","8.5,5,11","--grid","on","--generated-walls","off","--color-elevations","off"])
    assert sha(binaries[role])==(d/(role+"-build.sha256")).read_text()
    assert sha(fixture/"project.json")=="0de3e5cc2847f2bb346bb0b7896baabb231d69961d3a653cff8d18d455fc65e4"
    env=clean_env()
    env["PYTHONDONTWRITEBYTECODE"]="1"
    rc=g.execute(d,label,opts,roots[role],env,guard=True,expect=(0,1,2,3))
    data=json.loads((output/"result.json").read_text())
    print(label,rc,data["status"],data["reason"],data.get("gpu"),flush=True)
    receipt()
    assert rc==0 and data["status"]=="passed"
    assert data["editor_sha256"]==sha(binaries[role])
    assert data["project_sha256"]==sha(fixture/"project.json")
    assert data["steps_sha256"]==(sha(sc/step) if step else None)
    assert data["gpu"]
def batch(prefix,step,roles,keys):
    for case in keys:
        for role in roles:run_native(prefix,role,case,step)
def smoke():
    check_refs("refs-before-smoke")
    for role in roots:validate(role,"pre-smoke")
    run_native("standard","trial",cases[0])
    check_refs("refs-after-smoke")
    for role in roots:validate(role,"post-smoke")
def record():
    result=[]
    for f in sorted(d.glob("*/result.json")):
        folder=f.parent
        info=json.loads(f.read_text())
        items=[]
        for im in sorted(folder.rglob("*.png")):
            items.append([str(im.relative_to(folder)),sha(im)])
        for x in sorted(folder.rglob("*.json*")):
            if x.name!="result.json":items.append([str(x.relative_to(folder)),sha(x)])
        result.append(dict(folder=folder.name,details=info,files=items))
    (d/"native-evidence.json").write_text(json.dumps(result,indent=2))
if __name__=="__main__":
    try:
        if sys.argv[1]=="batch":
            batch(sys.argv[2],sys.argv[3],sys.argv[4].split(","),sys.argv[5:] or cases)
        else:globals()[sys.argv[1]](*sys.argv[2:])
    finally:receipt()
