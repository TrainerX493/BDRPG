from review import *
import difflib, tarfile, io
tests=[l.split('fn ')[1].split('(')[0] for l in (O/'new-tests.txt').read_text().splitlines()]
def src(name):
    dest=O/name/'src'
    dest.mkdir(parents=True)
    files=['Cargo.toml','Cargo.lock','rust-toolchain.toml','src','crates/editor-model','fixtures','examples','tests','desktop/Cargo.toml','desktop/Cargo.lock','desktop/build.rs','desktop/src','desktop/.cargo']
    data=sp.check_output(['git','archive',head,*files],cwd=H)
    with tarfile.open(fileobj=io.BytesIO(data)) as tar: tar.extractall(dest,filter='data')
    record(f'{name} git archive {head} {hashlib.sha256(data).hexdigest()} {files}')
    return dest
def cleanup(target):
    assert target.parent.parent==O and target.name=='target'
    guard()
    assert not target.is_symlink()
    shutil.rmtree(target)
    record(f'cleaned only {target} free={shutil.disk_usage(O).free}')
def mutant(name,changes,indices,extra=''):
    desktop=indices[0]>=8
    d=src(name)
    patch=''
    for path,old,new in changes:
        orig=(d/path).read_text()
        assert orig.count(old)==1,(path,old)
        modified=orig.replace(old,new)
        (d/path).write_text(modified)
        patch+=''.join(difflib.unified_diff(orig.splitlines(True),modified.splitlines(True),'a/'+path,'b/'+path))
    pp=O/(name+'.patch')
    pp.write_text(patch)
    record(f'{name} {sha(pp)} {pp} tests {[tests[i] for i in indices]}')
    target=d.parent/'target'
    if desktop: seed(name+'-seed',C/'review-i333-72ccd552-full/debug/debug/build',target/'debug/build')
    command='test --locked --offline '+('' if desktop else '-p editor-model --test session ')+('finish_only' if len(indices)>1 else tests[indices[0]])+' -- --nocapture --test-threads=1'
    log=cargo(name,command,desktop,target,d,101)
    assert 'Finished `test` profile' in log and 'running ' in log and 'test result: FAILED.' in log
    failures=re.findall(r"thread '([^']+)' .*?panicked at ([^:\n]+):(\d+):\d+:\n([^\n]+)",log)
    seen=[]
    for test,path,line,assertion in failures:
        index=tests.index(test.split('::')[-1])
        assert path.endswith('tests/finish_only.rs' if desktop else 'tests/session.rs')
        claim=(d/('desktop' if desktop else '')/path).read_text().splitlines()[int(line)-1].strip()
        assert 'assert' in claim and ('assert' in assertion or ('assert!(' in claim and 'unwrap' not in assertion)),(claim,assertion)
        seen.append(index)
        record(f'{name} {index+1} {test} {path}:{line} {claim} {assertion}')
    assert sorted(seen)==sorted(indices),(seen,indices)
    cleanup(target)
def model():
    stroke='crates/editor-model/src/stroke.rs'
    lib='crates/editor-model/src/lib.rs'
    edit='self.edits.push(Edit::SetFinish(node, to, self.finish));'
    mutant('m01-incident',[(stroke,edit,'self.edits.push(Edit::PaintFinish(node, self.finish));')],[0])
    mutant('m02-fallback',[(stroke,'map.at(cell).map(|id| (id, side))','map.at(cell).or_else(|| map.floors_within_ticks(cell, 70).next().map(|(_,id)|id)).map(|id| (id, side))')],[1])
    mutant('m03-level',[(stroke,'if map.finish(node, to) != Some(self.finish) {','if map.floors()[node_ref(node)].level != map.floors()[&to].level && map.finish(node, to) != Some(self.finish) {'.replace('node_ref(node)','&node'))],[2])
    mutant('m04-door',[(stroke,'if let Some(to) = map.finish_neighbor(node, side) {','if map.boundaries().contains_key(&edge) { return; }\n            if let Some(to) = map.finish_neighbor(node, side) {')],[3])
    mutant('m05-axis',[(stroke,'axis: if lock_axis {','axis: if lock_axis && !session.finish_only() {')],[4])
    mutant('m06-shape',[(stroke,'self.boundary_rectangle(map, grid_cell(self.origin), end);','self.boundary_rectangle(map, grid_cell(self.origin), end);\n                    if self.finish_only { self.visit_boundary(map, end.0 as i32, end.1 as i32, Side::North); }')],[5])
    mutant('m07-extent',[(stroke,'for dx in self.size.offsets() {\n                let x = x + i64::from(dx);','for dx in self.size.offsets() {\n                if self.finish_only && !vertical && dx != 0 { continue; }\n                let x = x + i64::from(dx);')],[6])
    mutant('m08-fill',[(lib,'if !self.editable() {\n            return Err(FillError::Elevation);','if !self.editable() || self.finish_only {\n            return Err(FillError::Elevation);')],[7])
def desktop():
    os.environ.update(CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0')
    brush='desktop/src/workspace/brush_controls.rs'
    work='desktop/src/workspace.rs'
    canvas='desktop/src/canvas.rs'
    lib='crates/editor-model/src/lib.rs'
    mutant('d09-scope',[(brush,'if self.tool == Tool::Floor {\n            ui.checkbox','if matches!(self.tool, Tool::Floor | Tool::Fill) {\n            ui.checkbox')],[8])
    mutant('d10-invalid',[(work,'if level.is_none() {','let level = if session.finish_only() { level.or(Some(session.elevation)) } else { level };\n                if level.is_none() {')],[9])
    mutant('d11-hover',[(canvas,'let preview = session.preview_stroke_at(point, brush);','let preview = session.preview_stroke_at(point, session.elevation);')],[10])
    mutant('d12-replace',[(work,'session.set_finish_only(controls.finish_only);\n                    editor.canvas.blocked_map_press_pass = Some(ui.ctx().cumulative_pass_nr());','session.set_finish_only(controls.finish_only);')],[11])
    mutant('d13-focus',[(brush,'ui.checkbox(&mut self.finish_only, "Finish only")','if ui.input(|i| i.pointer.any_click() && i.key_pressed(egui::Key::Space)) { ui.ctx().options_mut(|o| o.input_options.surrender_focus_on = egui::SurrenderFocusOn::Never); }\n            ui.checkbox(&mut self.finish_only, "Finish only")')],[12])
def independent():
    d=src('independent')
    shutil.copyfile(O/'oracle.rs',d/'crates/editor-model/tests/oracle.rs')
    record('oracle.rs '+sha(O/'oracle.rs'))
    cargo('oracle','test --locked --offline -p editor-model --test oracle -- --nocapture --skip inspect_saved',False,d.parent/'target',d)
def raw():
    os.environ.update(CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0')
    d=src('raw')
    with (d/'desktop/src/input.rs').open('a') as out:out.write('\n'+(O/'raw.rs').read_text())
    record('raw.rs '+sha(O/'raw.rs'))
    target=d.parent/'target'
    seed('raw-seed',C/'review-i333-72ccd552-full/debug/debug/build',target/'debug/build')
    cargo('raw','test --locked --offline independent_raw -- --nocapture --test-threads=1',True,target,d)
    cleanup(target)
def related():
    cargo('replacement','test --locked --offline -p editor-model --test i124_paint_replacement')
    cargo('routes','test --locked --offline -p bdrpg --test shared_finishes --test ordinary_elevation_routes')
    os.environ.update(CARGO_INCREMENTAL='0',CARGO_PROFILE_DEV_DEBUG='0')
    cargo('desktop-related','test --locked --offline auto_wall_activation toolbar_alignment raw_window_floor raw_window_ime raw_right_input raw_batched_field raw_claimed_right raw_tab_before pending:: whole_bands switching_brushes marking_menu_every_sector right_capture_cancels passive_toolbar_button_focus persistent_radial_sectors smooth_brush paint_elevation_blur draw_size_is_one mismatched_stock_input',True)
def release():
    for k in ['CARGO_INCREMENTAL','CARGO_PROFILE_DEV_DEBUG','CARGO_TARGET_DIR','CARGO_BUILD_TARGET_DIR','CARGO_BUILD_BUILD_DIR','RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS']:
        os.environ.pop(k,None)
    refs('refs-release')
    for name,wt,rev,source in [('trial',T,trial,C/'worktrees/review-i333-72ccd552-trial'),('base',B,base,T)]:
        run(name+'-detach',['git','worktree','add','--detach',wt,rev])
        check(name+'-start',wt,rev)
        assert not (wt/'desktop/target').exists()
        seed(name+'-seed',source/'desktop/target/release/build',wt/'desktop/target/release/build')
        run(name+'-release','tools/build-desktop.sh',wt)
        binary=wt/'desktop/target/release/bdrpg-editor'
        record(f'{name} {sha(binary)} {binary}')
        check(name+'-build',wt,rev)
        if name=='trial':run('verify-desktop',G+['rustup','run','1.100.1','tools/verify-desktop.sh'],wt)
    refs('refs-native')
if __name__=='__main__':
    for task in sys.argv[1:]: globals()[task]()
