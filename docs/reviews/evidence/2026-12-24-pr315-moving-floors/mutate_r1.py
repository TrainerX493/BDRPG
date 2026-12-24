import subprocess
S,L,D="crates/editor-model/src/stroke.rs","crates/editor-model/src/lib.rs","src/dungeon.rs"
M={
"N1 a moving stroke shows no painted cells":(S,"self.floor_moves.push(id);\n                    self.cells.push((x, z));","self.floor_moves.push(id);"),
"N2 moves flushed before the rectangle is read":(S,"        if let Some([(left, top), (right, bottom)]) = self.cell_rectangle() {\n            for z in top","        if !self.floor_moves.is_empty() {}\n        else if let Some([(left, top), (right, bottom)]) = self.cell_rectangle() {\n            for z in top"),
"N3 a shared side is carried twice":(D,"|| !carried.insert(from)","|| (!carried.insert(from) && false)"),
"N4 only the last ambiguous cell is named":(S,"self.ambiguous_replacement.get_or_insert(cell);","self.ambiguous_replacement = Some(cell);"),
"N5 a moved floor stays in no column index":(D,"            self.occupants.insert(to, id);\n            self.floors.insert(id, to);\n        }\n        for (from","            self.floors.insert(id, to);\n        }\n        for (from"),
"N6 the old side stays as well":(D,"            self.boundaries.remove(&from);\n            self.boundaries.insert(target, boundary);","            let _ = from;\n            self.boundaries.insert(target, boundary);"),
"N7 only the new floors in a mixed stroke count":(S,"if !self.floor_moves.is_empty() {","if !self.floor_moves.is_empty() && self.edits.is_empty() {"),
"N8 support is looked up at the new height":(D,"                if old\n                    .neighbor(side)","                if to\n                    .neighbor(side)"),
"N9 out of IDs is reported before two candidates":(L,"if let Some(cell) = stroke.ambiguous_replacement {","if let Some(cell) = stroke.ambiguous_replacement.filter(|_| stroke.exhausted_at.is_none()) {"),
}
for n,(p,a,b) in M.items():
    src=open(p).read(); assert src.count(a)==1,(n,src.count(a))
    try:
        open(p,"w").write(src.replace(a,b))
        def t(*x):
            r=subprocess.run(["/root/work/cap.sh","cargo","test","--release","--locked","--offline","--no-fail-fast","-p","editor-model",*x],capture_output=True,text=True)
            f=sorted({l.split()[1] for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")})
            return f or ("PASS" if r.returncode==0 else r.stderr[-400:])
        auth=t("--test","i124_paint_replacement","--test","session","--test","strokes") if False else t("--","--skip","random_strokes","--skip","dense_map")
        print(n,"\n  author:",auth,"\n  probe:",t("--test","r1_probe","random"),flush=True)
    finally: open(p,"w").write(src)
