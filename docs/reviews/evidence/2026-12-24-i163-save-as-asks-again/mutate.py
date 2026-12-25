"""Break the save rules in one way at a time; a named test must fail each time.

Run from the root of a disposable clone: mutate.py [K1 ...]
"""
import subprocess, sys

B, S, P = "src/storage/binding.rs", "src/storage.rs", "src/project.rs"
L, D = "crates/editor-model/src/lib.rs", "desktop/src/dialogs.rs"
LAST_LOOK = """        #[cfg(any(test, feature = "save-step-test-hooks"))]
        super::steps::before(super::steps::SaveStep::CompareAgain);
        check(path, directory, expected)?;
"""
CREATE, SYNC = "        let (staging, mut file) = Pending::create(directory)", "        sync(&file).map_err(SaveError::BeforeReplace)?;\n"
MUTATIONS = {
    "K1 no save takes the lock (the second gap)": (B, "directory.try_lock().map_err(", "Ok::<(), TryLockError>(()).map_err("),
    "K2 the lock is never released": (B, "let _ = directory.unlock();", ""),
    "K3 a changed folder is noticed only after the copy is kept": (B, "check(path, directory, expected)?;\n        // By its handle", "// By its handle"),
    "K4 no second comparison": (B, "SaveStep::CompareAgain);\n        check(path, directory, expected)?;", "SaveStep::CompareAgain);"),
    "K5 a file that appeared is replaced": (B, "Ok(()) => Ok(false),", "Ok(()) => Ok(true),"),
    "K6 another file with the same bytes is replaced": (B, [
        ("if !same_file(&file, &self.manifest)? {", "if false {"),
        ("&& same_file(&self.manifest, &open_manifest(directory)?)?)", ")"),
    ]),
    "K7 the same file in another folder is replaced": (B, "if !same_file(directory, &self.directory)? {", "if false {"),
    "K8 a file rewritten in place is replaced": (B, "if read != expected {", "if false {"),
    "K9 a file that only grew is replaced": (B, "file.read(&mut buffer[..1])? == 0\n", "true\n"),
    "K10 a folder moved during the save isn't noticed": (B, "} && open_directory(path)\n            .and_then(|now| same_file(directory, &now))\n            .unwrap_or(false);", "};"),
    "K11 the replaced file's permissions are lost": (B, "file.set_permissions(meta.permissions())", "{ let _ = meta; Ok(()) }"),
    "K12 a path too long to open counts as free": (B, "=> Ok(true),\n            Err(err) => Err(err),", "=> Ok(true),\n            Err(_) => Ok(true),"),
    "K13 a folder that is gone is reported as a disk error": (B, "Some(_) => SaveError::Changed,\n            None =>", "Some(_) => SaveError::BeforeReplace(err),\n            None =>"),
    "K14 no copy of an unreadable file is kept": (P, "kept = Some(directory.join(preserve_unreadable(folder, old.bytes())?));", "let _ = (old, folder, preserve_unreadable);"),
    "K15 Save As takes whatever is there at the time (the first gap)": (P, "        match found {\n            Found::Nothing => in_folder(", "        let found = Found::look(directory).unwrap_or(found);\n        match found {\n            Found::Nothing => in_folder("),
    "K16 a folder is removed while another program saves in it": (S, "if !err.busy() {", "if true {"),
    "K17 the lock is released before the rename": (B, "        super::steps::before(super::steps::SaveStep::Rename);", "        { let _ = directory.unlock(); super::steps::before(super::steps::SaveStep::Rename) };"),
    "K18 a file that appears in the last instant is replaced": (B, ".publish(expected.is_none())", ".publish(false)"),
    "K19 that file is reported as a disk error": (B, "io::ErrorKind::AlreadyExists => SaveError::Changed,", ""),
    "K20 a file system without that rename can't get a new project": (B, "Err(err) if matches!(err.kind(), InvalidInput | Unsupported) =>", "Err(err) if false && matches!(err.kind(), InvalidInput | Unsupported) =>"),
    "K21 any failed rename is tried again as a plain one": (B, "Err(err) if matches!(err.kind(), InvalidInput | Unsupported) =>", "Err(err) if true || matches!(err.kind(), InvalidInput | Unsupported) =>"),
    "K22 a dead link counts as free": (B, [
        ('fs::symlink_metadata(path.join("project.json"))', 'fs::metadata(path.join("project.json"))'),
        ("libc::O_PATH | libc::O_NOFOLLOW", "libc::O_PATH"),
    ]),
    "K23 the new file isn't synced": (B, "        sync(&file).map_err(SaveError::BeforeReplace)?;\n", ""),
    "K24 the folder isn't synced": (B, "sync(directory).err()", "None"),
    "K25 the new file is synced only after the rename": (B, [
        ("        sync(&file).map_err(SaveError::BeforeReplace)?;\n", ""),
        ("Ok((file, bytes, sync(directory).err()))", "sync(&file).map_err(SaveError::BeforeReplace)?;\n        Ok((file, bytes, sync(directory).err()))"),
    ]),
    "K26 the kept copy follows the folder's path": (B, 'PathBuf::from(format!("/proc/self/fd/{}", directory.as_raw_fd()))', "PathBuf::from(path)"),
    "K27 the kept copy goes to the folder's path": (P, "preserve_unreadable(folder, old.bytes())", "preserve_unreadable(directory, old.bytes())"),
    "K28 the plain rename still asks the file system to refuse an existing file": (B, "self.rename(false)?", "self.rename(true)?"),
    "K29 a copy that isn't on the disk is good enough": (S, "    sync(&file)?;\n    drop(file);", "    let _ = sync(&file);\n    drop(file);"),
    "K30 a copy whose folder isn't synced is good enough": (S, "Some(|from, to| fs::hard_link(from, to)))?.map_or(Ok(()), Err)", "Some(|from, to| fs::hard_link(from, to))).map(drop)"),
    "K31 a folder swapped away and back hides a file": (B, "is_missing(open_at(directory, MANIFEST, libc::O_PATH | libc::O_NOFOLLOW).map(drop))", "Ok(true)"),
    "K32 an error while the new file is written is ignored": (B, "file.write_all(&bytes).map_err(SaveError::BeforeReplace)?;", "let _ = file.write_all(&bytes);"),
    "K33 the start of the new file is good enough": (B, "file.write_all(&bytes)", "file.write(&bytes)"),
    "K34 a new file that can't be synced is good enough": (B, SYNC, "        let _ = sync(&file);\n"),
    "K35 a failed rename over the old file counts as saved": (B, "MANIFEST.as_ptr(), flags) } != 0 {", "MANIFEST.as_ptr(), flags) } != 0 && create {"),
    "K36 an error while taking the lock is ignored": (B, "directory.try_lock().map_err(", "directory.try_lock().or_else(|err| match err {\n            TryLockError::Error(_) => Ok(()),\n            busy => Err(busy),\n        }).map_err("),
    "K37 the last look comes before the new file is written": (B, [(LAST_LOOK, ""), (CREATE, LAST_LOOK + CREATE)]),
    "K38 the last look comes before the new file is synced": (B, [(LAST_LOOK, ""), (SYNC, LAST_LOOK + SYNC)]),
    "K39 the old file is deleted right before the rename": (B, "            let (fd, from) = (self.dir.as_raw_fd(), self.name.as_ptr());\n", "            let (fd, from) = (self.dir.as_raw_fd(), self.name.as_ptr());\n            if !create {\n                unsafe { libc::unlinkat(fd, MANIFEST.as_ptr(), 0) };\n            }\n"),
    "K40 a folder that can't be synced counts as a failed save": (B, "Ok((file, bytes, sync(directory).err()))", "sync(directory).map_err(SaveError::BeforeReplace)?;\n        Ok((file, bytes, None))"),
    "K41 a folder that can't be synced isn't mentioned": (B, "sync(directory).err()", "sync(directory).err().and(None)"),
    "K42 the old file is moved aside right before the rename": (B, [
        ("            let (fd, from) = (self.dir.as_raw_fd(), self.name.as_ptr());\n", "            let (fd, from) = (self.dir.as_raw_fd(), self.name.as_ptr());\n            if !create && unsafe { libc::renameat(fd, MANIFEST.as_ptr(), fd, c\"aside\".as_ptr()) } != 0 {\n                let err = io::Error::last_os_error();\n                if err.kind() != io::ErrorKind::NotFound {\n                    return Err(err);\n                }\n            }\n"),
        ("            }\n            Ok(())\n        }\n", "            }\n            unsafe { libc::unlinkat(fd, c\"aside\".as_ptr(), 0) };\n            Ok(())\n        }\n"),
    ]),
    "K43 only a disk with no room at all is ignored": (B, "file.write_all(&bytes).map_err(", "file.write_all(&bytes).or_else(|err| match err.raw_os_error() {\n            Some(libc::ENOSPC) => Ok(()),\n            _ => Err(err),\n        }).map_err("),
    "K44 only a file system without locks is ignored": (B, "directory.try_lock().map_err(", "directory.try_lock().or_else(|err| match err {\n            TryLockError::Error(err) if err.raw_os_error() == Some(libc::EOPNOTSUPP) => Ok(()),\n            err => Err(err),\n        }).map_err("),
    "M1 New takes whatever is there": (L, "project.save_as(directory, Found::Nothing);", "project.save_as(directory, Found::look(directory).unwrap_or(Found::Nothing));"),
    "M2 a failed Save counts as saved": (L, "save_bound(&mut self.binding)?;\n        self.mark_saved();", "save_bound(&mut self.binding);\n        self.mark_saved();\n        let report = report?;"),
    "M3 a failed Save As moves the editor to the other folder": (L, "        let (binding, report) = self.project.save_as(directory, found)?;", "        self.directory = directory.into();\n        let (binding, report) = self.project.save_as(directory, found)?;"),
    "D1 the press agrees to whatever is there by then": (D, "Some(Choice::Accept) if !unread && !held_key => save_as(editor, directory, found),", "Some(Choice::Accept) if !unread && !held_key => {\n                    let found = Found::look(&directory).unwrap_or(found);\n                    save_as(editor, directory, found)\n                }"),
    "D2 a change ends in the open project's own warning": (D, "Err(SaveError::Changed) => offer_save_as(editor, directory, true),", "Err(SaveError::Changed) => warn_changed(editor),"),
    "D3 the question comes back without saying why": (D, "                if changed {\n", "                if false {\n"),
    "D4 a project that is gone is saved over without asking": (D, "Ok(Found::Nothing) if !changed =>", "Ok(Found::Nothing) =>"),
    "D5 a double click slower than egui's 0.3 s answers the next question too": (D, "const UNREAD: f64 = 0.5;", "const UNREAD: f64 = 0.3;"),
    "D8 only the question asked again waits": (D, "let unread = held", "let unread = changed && held"),
    "D9 a press that came too early counts when it is released later": (D, "held.map_or(now, |press| press.time)", "now"),
    "D10 the button waits too long": (D, "const UNREAD: f64 = 0.5;", "const UNREAD: f64 = 0.6;"),
    "D11 Save As to the open project's busy folder fails silently": (D, "Err(err) => refuse_save_as(editor, directory, err, false),\n        };", "Err(_) => {}\n        };"),
    "D12 Save As calls another folder's project this project": (D, 'refusal(err, "in that folder", copies)', 'refusal(err, "this project", copies)'),
    "D13 a double click that ends outside the question closes it": (D, "            if unread {\n", "            if false {\n"),
    "D14 a click outside never closes the question": (D, "            if unread {\n", "            if true {\n"),
    "D15 a held Enter answers the question": (D, "if !unread && !held_key =>", "if !unread =>"),
    "D16 an Escape beside an ignored click outside doesn't count": (D, [
        ("            if unread {\n", "            let ignored = unread && response.backdrop_response.clicked();\n            if false {\n"),
        ("| None if !response", "| None if ignored || !response"),
    ]),
    "D17 a refusal doesn't say that a copy may be left": (D, "let copies = matches!(found, Found::Unreadable(..));", "let copies = false;"),
    "D6 Save As replaces a project without asking": (D, "Ok(Found::Nothing) if !changed => save_as(editor, directory, Found::Nothing),", "Ok(found @ (Found::Nothing | Found::Project(_))) if !changed => save_as(editor, directory, found),"),
    "D7 a busy folder isn't explained": (D, "err if err.busy() => format!(", "err if err.busy() && false => format!("),
}


def tests(desktop):
    if desktop:
        yield ["cargo", "test", "--locked", "--offline", "--manifest-path", "desktop/Cargo.toml", "save_tests"]
    else:
        for package in ("bdrpg", "editor-model"):
            yield ["cargo", "test", "--locked", "--offline", "--no-fail-fast", "-p", package]


missed = []
for name, (path, *change) in MUTATIONS.items():
    if sys.argv[1:] and name.split()[0] not in sys.argv[1:]:
        continue
    source = broken_source = open(path).read()
    for old, new in change[0] if len(change) == 1 else [change]:
        assert source.count(old) == 1, (name, source.count(old))
        broken_source = broken_source.replace(old, new)
    failed, broken = set(), ""
    try:
        open(path, "w").write(broken_source)
        for command in tests(path == D):
            r = subprocess.run(command, capture_output=True, text=True, timeout=900)
            lines = [l.split() for l in r.stdout.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
            failed |= {l[1].split("::")[-1] for l in lines}
            broken = broken or ("" if "test result:" in r.stdout else r.stderr[-800:])
    finally:
        open(path, "w").write(source)
    if broken or not failed:
        missed.append(name)
    print(name, "->", *(["DID NOT BUILD " + broken] if broken else sorted(failed) or ["NOT CAUGHT"]), sep="\n    ", flush=True)
print("all caught" if not missed else f"not caught: {missed}")
sys.exit(bool(missed))
