from pathlib import Path
import subprocess, tarfile, hashlib, difflib
root=Path(__file__).parent
head='de5c86231fedb033251866e54d044e9cae31992b'
cases={
 'cancel':('    editor.session.cancel_stroke();\n}\n\nfn add_map_from_header', '}\n\nfn add_map_from_header'),
 'owner':('if editor.inventory.is_some() || !inventory::allowed(ctx, editor) {','if editor.inventory.is_some() {'),
 'availability':('        if !valid {\n            return;\n        }\n        claim_map_list_action(ctx, editor);','        claim_map_list_action(ctx, editor);\n        if !valid {\n            return;\n        }'),
 'widget':('MapMenuAction::Compare(id).apply(ui.ctx(), editor);','compare::choose(editor, id);'),
 'probe':None
}
for name, mutation in cases.items():
    dest=root/name
    dest.mkdir()
    git=subprocess.Popen(['git','archive',head,'desktop','crates','src','Cargo.toml','Cargo.lock','rust-toolchain.toml','fixtures','examples','tests'],stdout=subprocess.PIPE)
    with tarfile.open(mode='r|',fileobj=git.stdout) as archive:
        archive.extractall(dest,filter='data')
    assert git.wait()==0
    path=dest/'desktop/src/workspace.rs'
    if not mutation:
        path=dest/'desktop/src/workspace/tests/guards.rs'
    old=path.read_text()
    if mutation:
        a,b=mutation
        assert old.count(a)==1
        new=old.replace(a,b)
    else:
        new=old+'\n'+(root/'probe.rs').read_text()
    path.write_text(new)
    (root/(name+'.diff')).write_text(''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+str(path.relative_to(dest)),tofile='b/'+str(path.relative_to(dest)))))
    print(name,hashlib.sha256(new.encode()).hexdigest())
