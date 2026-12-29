from review import *
roots={role:w.parent/("review-i333-72ccd552-"+role) for role in ("trial","base")}
binaries={role:root/"desktop/target/release/bdrpg-editor" for role,root in roots.items()}
def validate(role,label):
    root=roots[role]
    rev={"base":base,"trial":trial}[role]
    g.execute(d,role+"-"+label+"-status",["git","status","--porcelain=v1","--branch"],root,g.env())
    assert (d/(role+"-"+label+"-status.log")).read_text().strip()=="## HEAD (no branch)"
    g.execute(d,role+"-"+label+"-rev",["git","show","-s","--format=%H %P %T","HEAD"],root,g.env())
    assert (d/(role+"-"+label+"-rev.log")).read_text()==git("show","-s","--format=%H %P %T",rev)
    if binaries[role].is_file():
        binary=binaries[role]
        code=sha(binary)
        print(role,label,code,flush=True)
        data=binary.read_bytes()
        assert rev.encode() in data
        (d/(role+"-"+label+".sha256")).write_text(code)
        if label!="build":assert (d/(role+"-build.sha256")).read_text()==code
def prepare():
    check_refs("refs-before-build")
    for role,rev in (("trial",trial),("base",base)):
        root=roots[role]
        assert not root.exists()
        g.execute(d,role+"-detach",["git","worktree","add","--detach",str(root),rev],w,g.env())
        validate(role,"before")
        assert not (root/"desktop/target").exists()
def clean_env():
    env=g.env()
    for k in list(env):
        if k.startswith("CARGO_PROFILE_") or k.startswith("CARGO_BUILD_") and k!="CARGO_BUILD_JOBS" or k.startswith("RUSTFLAGS") or k.startswith("RUSTC_") or k.startswith("CARGO_TARGET_") or k in ("CARGO_INCREMENTAL","CARGO_ENCODED_RUSTFLAGS"):
            env.pop(k)
    return env
def build(role):
    root=roots[role]
    g.execute(d,role+"-release",["tools/build-desktop.sh"],root,clean_env(),check_slot=True)
    log=(d/(role+"-release.log")).read_text()
    assert "Compiling bdrpg-editor" in log and "Finished `release` profile" in log
    validate(role,"build")
def seed():
    old=roots["trial"]/"desktop/target/release/build"
    new=roots["base"]/"desktop/target/release/build"
    assert not new.exists() and old.is_dir()
    assert (old/"bdrpg-editor").is_dir()
    assert not any(f.is_symlink() for f in old.rglob("*"))
    new.mkdir(parents=True)
    deps=[str(f) for f in old.iterdir() if f.name not in ("bdrpg-editor","bdrpg","editor-model")]
    assert deps
    g.execute(d,"seed-release",["cp","-a","--reflink=always","-t",str(new),*deps],w,clean_env())
    assert not any(f.is_symlink() for f in new.rglob("*"))
    assert not list(new.rglob("*bdrpg*")) and not binaries["base"].exists()
def release():
    prepare()
    build("trial")
    g.execute(d,"desktop-verification",["rustup","run",g.PIN,"tools/verify-desktop.sh"],roots["trial"],clean_env(),guard=True,check_slot=True)
    validate("trial","verified")
    check_refs("refs-after-verified")
    seed()
    build("base")
    check_refs("refs-after-build")
    validate("trial","paired")
    validate("base","paired")
def extra():
    names=[l.split(": test")[0] for l in (d/"list.log").read_text().splitlines() if l.endswith(": test")]
    tested=set((d/"focused.txt").read_text().splitlines())
    additional=[n for n in names if n not in tested and re.search(r"^preview::panel::tests::commands::|^workspace::tests::(floor_|paint_elevation|raw_window|view_band|map_tabs)|^workspace::inventory::tests::(map_picks|map_tabs|find_|a_tile_menu)|^workspace::elevation::|^shortcuts::tests::(older_files|capture_rejects|cancelling_a_batched|an_older_file)|^dialogs::wall_height::.*(mixed|ime|focus|input|pointer|tab|interrupt|release)|^.*::.*(mixed_owner|rejected_input|ownership|key_focused|interrupted|field_owners|rebound)",n)]
    (d/"additional.txt").write_text("\n".join(additional)+"\n")
    g.cargo(d,"additional",w,debug,["test","--locked","--offline","--","--exact",*additional])
    log=(d/"additional.log").read_text()
    assert set(re.findall(r"^test (\S+) \.\.\. ok$",log,re.M))==set(additional)
    print("additional",len(additional),flush=True)
if __name__=="__main__":
    try:globals()[sys.argv[1]]()
    finally:receipt()
