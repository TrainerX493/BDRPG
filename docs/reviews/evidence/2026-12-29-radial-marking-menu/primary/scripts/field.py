from controls import *
def field():
    original="&& !field_focus\n        && number.is_none()"
    guard="&& !ui.ctx().text_edit_focused()"
    changes={S:[(original,"&& number.is_none()")],W:[(guard,"")]}
    label="mut-field-owner"
    src,target=specimen(label,changes)
    names=json.loads((d/"changed.json").read_text())
    cases=[k for k in names if k.split("::")[-1].startswith(("raw_numeric_owner","passive_toolbar_button","focus_map_dialog"))]
    g.cargo(d,label,src,target,["test","--locked","--offline","--","--exact","--test-threads=1",*cases],expect=(0,101))
    log=(d/(label+".log")).read_text()
    assert "Compiling bdrpg-editor" in log and "Running unittests" in log and "Finished" in log and "test result:" in log
    outcomes=[]
    for k in cases:
        assert "test "+k+" ... ok" in (d/"focused.log").read_text()
        hit=re.search(r"thread '"+k+r"' .*panicked at (.*?):(\d+):\d+:\n([^\n]*)",log)
        if hit:
            file,line,assertion=hit.groups()
            assert names[k]["line"]<=int(line)<=names[k]["end"]
            verdict="assertion failure"
        else:
            assert "test "+k+" ... ok" in log
            verdict="survived"
            file=line=assertion=None
        outcomes.append(dict(test=k,verdict=verdict,location=file,line=line,assertion=assertion))
    (d/(label+".json")).write_text(json.dumps(dict(patch_sha256=sha(d/(label+".patch")),log_sha256=sha(d/(label+".log")),cases=outcomes),indent=2))
    print(outcomes)
if __name__=="__main__":
    try:field()
    finally:receipt()
