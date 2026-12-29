from review import *
def report():
    receipt()
    raw=json.loads((d/"results.json").read_text())
    records=raw["commands"]
    for label,e in records.items():
        if label.endswith("-seed"):
            (d/(label+"-command.txt")).write_text(e["command"])
            e["command"]=e["command"].split(" argv=")[0]+" argv=see "+label+"-command.txt"
        if label in ("probes","probes2"):
            e["status"]="harness failure"
            e["reason"]={"probes":"mouse click did not establish keyboard focus; changed setup to Tab","probes2":"borrow of temporary EguiContext guard in reviewer test; retained guard"}[label]
        if label.startswith("mut-") and (d/(label+".json")).exists():
            detail=json.loads((d/(label+".json")).read_text())
            e["cases"]=detail["cases"]
            e["patch_sha256"]=detail["patch_sha256"]
            e["status"]="compiled, executed"
            e["reason"]="intended failures (see individual cases)"
            if any(r["verdict"]=="survived" for r in detail["cases"]):
                e["reason"]="inspect surviving assertion and other outcomes"
    changes=json.loads((d/"changed.json").read_text())
    matrix={k:[] for k in changes}
    for entry in records.values():
        for case in entry.get("cases",[]):
            if case["test"] in matrix:matrix[case["test"]].append(case)
    raw["controls"]=matrix
    raw["clean_tests"]={k:len((d/(k+".txt")).read_text().splitlines()) for k in ("focused","additional") if (d/(k+".txt")).exists()}
    raw["sources"]={f.name:sha(f) for f in d.iterdir() if f.is_file() and f.suffix in (".rs",".patch",".py",".diff")}
    raw["hosted"]={p.name:sha(p) for p in d.glob("ci-*.log")}
    raw["native_scaffold_hashes"]=(d/"native-scaffold/SHA256SUMS").read_text()
    raw["source_sha256"]=(d/"source.sha256").read_text()
    raw["stage"]={"local":"verified","controls":len(list(d.glob("mut-*.json"))),"native":len(list(d.glob("*/result.json")))}
    (d/"results.json").write_text(json.dumps(raw,indent=2))
    print("controls",raw["stage"]["controls"])
    for name,cases in matrix.items():
        if not any(x["verdict"]=="assertion failure" for x in cases):print("missing",name)
if __name__=="__main__":report()
