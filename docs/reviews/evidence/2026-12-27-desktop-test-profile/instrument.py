from pathlib import Path
import os,json
f=Path(os.environ['WT']+'-P/desktop/src/workspace/tests/selection.rs')
s=f.read_text()
assert 'probe_workspace' not in s
a=s.index('fn workspace_with(')
b=s.index('\nfn key(',a)
helper=s[a:b]
def insert_after(block, marker, addition):
 assert block.count(marker)==1,marker
 return block.replace(marker,marker+addition)
probe=helper.replace('fn workspace_with(', 'fn probe_workspace(\n    clock: &mut CaseClock,')
for step in ['std::fs::create_dir(&dir).unwrap();','project.save(&dir).unwrap();','let session = Session::open(&dir, None).unwrap();','assert_eq!(h.state().session.map_id(), hall);']:
 probe=insert_after(probe,step,'\n    clock.mark();')
probe=insert_after(probe,'|ui, editor| {','\n                let begin = std::time::Instant::now();')
probe=insert_after(probe,'crate::dialogs::show(ui.ctx(), editor, None);','''
                let ns = begin.elapsed().as_nanos();
                FRAME_TIME.with(|cell| {
                    let (count, old) = cell.get();
                    cell.set((count+1, old+ns));
                });''')
probe=insert_after(probe,'assert_eq!(h.state().session.map_id(), hall);\n    clock.mark();','\n    clock.init_frames = FRAME_TIME.with(|cell| cell.replace((0,0)));')
prefix='''
std::thread_local! {
    static FRAME_TIME: std::cell::Cell<(u64, u128)> = const { std::cell::Cell::new((0,0)) };
}

struct CaseClock {
    at: std::time::Instant,
    ticks: Vec<u128>,
    init_frames: (u64,u128),
}

impl CaseClock {
    fn start() -> Self {
        FRAME_TIME.with(|cell| cell.set((0,0)));
        let ticks = Vec::with_capacity(6);
        Self { at: std::time::Instant::now(), ticks, init_frames: (0,0) }
    }
    fn mark(&mut self) {
        let now = std::time::Instant::now();
        self.ticks.push(now.duration_since(self.at).as_nanos());
        self.at = now;
    }
    fn finish(mut self, rows: &mut String) {
        use std::fmt::Write;
        self.mark();
        let (calls, ui) = FRAME_TIME.with(|cell| cell.get());
        for ns in self.ticks { write!(rows, "{ns},").unwrap(); }
        writeln!(rows, "{},{},{calls},{ui}",self.init_frames.0,self.init_frames.1).unwrap();
    }
}

fn emit_clock(name: &str, start: u128, elapsed: u128, rows: &str) {
    let dir = std::env::var_os("BDRPG_MEASURE_DIR").unwrap();
    std::fs::write(std::path::PathBuf::from(dir).join(name), format!("{start},{elapsed}\\n{rows}")).unwrap();
}

'''
s=s[:b]+prefix+probe+s[b:]
for i,name in enumerate(json.loads(Path('shortlist.json').read_text())['exact'][1:3],2):
 a=s.index('fn '+name.rsplit('::',1)[-1]+'() {')
 b=s.index('\n}',a)
 t=s[a:b]
 t=insert_after(t,'() {','''
    let start = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let wall = std::time::Instant::now();
    let mut rows = String::with_capacity(16384);''')
 marker='let root = tempfile::tempdir().unwrap();'
 assert t.count(marker)==1 and t.count('workspace(root.path())')==1
 t=t.replace(marker,'let mut clock = CaseClock::start();\n                    '+marker).replace('workspace(root.path())','probe_workspace(&mut clock, root.path(), &[])')
 close='\n                }\n            }\n        }\n    }'
 assert t.endswith(close)
 t=t[:-len(close)]+'''
                    clock.mark();
                    drop(h);
                    drop(root);
                    clock.finish(&mut rows);'''+close+f'\n    emit_clock("{i}", start, wall.elapsed().as_nanos(), &rows);'
 s=s[:a]+t+s[b:]
f.write_text(s)

