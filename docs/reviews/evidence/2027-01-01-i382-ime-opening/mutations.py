"""The deliberate breaks of #382's mixed opening. mutations.py WORKTREE: each must fail an i382_ test."""
import subprocess,re,os,sys
W=os.path.join(sys.argv[1],''); N='desktop/src/numeric_draft.rs'
M=[
("M1 refuse winit's pair",N,"if text.is_empty()\n                    && matches!(\n                        events.get(at + 1),\n                        Some(Event::Ime(egui::ImeEvent::Commit(_)))\n                    ) => {}","if false && text.is_empty() => {}"),
("M2 accept a lone clear",N,"if text.is_empty()\n                    && matches!(\n                        events.get(at + 1),\n                        Some(Event::Ime(egui::ImeEvent::Commit(_)))\n                    ) => {}","if text.is_empty() => {}"),
("M3 accept a live Preedit before a Commit",N,"if text.is_empty()\n                    && matches!(","if matches!("),
("M4 accept a commit inside the click",N,"                    suffix = true;\n                } else {\n                    return None;\n                }","                    suffix = true;\n                }"),
("M5 accept an unsettled origin",N,"if !prior.settled\n        ||","if"),
("M6 ignore pending numeric state",N,"        || !mixed_numeric_idle(ctx)\n",""),
("M7 keep the origin over a replaced document",'desktop/src/main.rs',"    fn replace_session(&mut self, session: Session) {\n        self.mixed_numeric_origin = None;","    fn replace_session(&mut self, session: Session) {"),
("M8 ignore a changed owner, revision or focus",N,"        || mixed_origin_state(ctx, editor, prior.pass) != Some(prior.state)\n",""),
("M9 accept an empty commit",N,"if !text.is_empty() && !text.contains(['\\r', '\\n']) =>","if !text.contains(['\\r', '\\n']) =>"),
("M10 no exception at all",N,"let mixed = mixed.filter(|proof| {\n        !focused","let mixed = mixed.filter(|proof| {\n        false && !focused"),
("M11 ignore Find's live composition",'desktop/src/workspace/inventory.rs',"ime.source == source && ime.pass == pass && ime.closed)","ime.source == source && ime.pass == pass)"),
("M12 call pending markers idle",N,"fn mixed_numeric_idle(ctx: &egui::Context) -> bool {\n","fn mixed_numeric_idle(ctx: &egui::Context) -> bool {\n    if ctx.cumulative_pass_nr() < u64::MAX { return true; }\n"),
]
for name,f,a,b in M:
    s=open(W+f).read()
    if s.count(a)!=1: print(name,'PATTERN',s.count(a),flush=True); continue
    open(W+f,'w').write(s.replace(a,b))
    try:
        log=subprocess.run(['cargo','test','--locked','--offline','i382_'],cwd=W+'desktop',stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True).stdout
        failed=re.findall(r'^test (\S+) \.\.\. FAILED',log,re.M)
        why=re.findall(r'panicked at ([^\n]+)\n([^\n]+)',log)
        print(name,'|','COMPILE ERROR' if re.search(r'^error(\[|: could not)',log,re.M) else ('CAUGHT '+', '.join(x.split('::')[-1] for x in failed) if failed else 'SURVIVED'),'|',why[:2],flush=True)
    finally: open(W+f,'w').write(s)
