import subprocess
C="crates/editor-model/src/clipboard.rs"; s=open(C).read()
M={
"A mirror/turn swaps portal direction":("from: endpoint(portal.from),\n                to: endpoint(portal.to),","from: endpoint(portal.to),\n                to: endpoint(portal.from),"),
"B resolve falls back to existing floors":(".and_then(|cell| placed.get(&cell).copied())",".and_then(|cell| map.at(cell).or(placed.get(&cell).copied()))"),
"C rise dropped at copy":("            z: self.z,\n            rise: self.rise,","            z: self.z,\n            rise: 0,"),
"D duplicates merged":("        self.portals.sort_unstable();","        self.portals.sort_unstable();\n        self.portals.dedup();"),
"E no portal sort":("        self.portals.sort_unstable();\n",""),
"F left_out counts dropped entirely":("omitted.portals -= portals.len();","omitted.portals = 0;"),
"G self portals dropped":(".filter(|t| t.kind == TransitionKind::Portal)",".filter(|t| t.kind == TransitionKind::Portal && t.from != t.to)"),
}
for n,(a,b) in M.items():
    assert s.count(a)==1,(n,s.count(a))
    open(C,"w").write(s.replace(a,b))
    try:
        for t in ("clipboard","probe_r1"):
            r=subprocess.run(["cargo","test","--locked","-p","editor-model","--test",t],capture_output=True,text=True)
            f=[l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
            print(n,"|",t,"->",f or ("SURVIVES" if r.returncode==0 else "BUILD "+r.stderr[-300:]),flush=True)
    finally: open(C,"w").write(s)
