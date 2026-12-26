# Replay the independent close checks

R1 used a default-feature release build of `9335f476`. The picker result hashes [the launcher](wrapped) (`aeba684a…`), which starts a private D-Bus session and runs the same release editor (`d54bdb2e…`) as the other probes. The launcher expects the editor next to its parent directory. From the repository root with a release build and a fresh Cardinal fixture in `$PROJECT`, run:

```sh
e=docs/reviews/evidence/2026-12-26-i223-close
out=$(mktemp -d)
mkdir "$out/bin"
cp "$e"/{wrapped,portal.py} "$out/bin/"
ln -s "$PWD/desktop" "$out/desktop"
editor=desktop/target/release/bdrpg-editor
tools/native-check.py "$editor" "$PROJECT" "$out/recovery" --steps "$e/repeat.py" -- --view 60,0,28
tools/native-check.py "$editor" "$PROJECT" "$out/remove" --steps "$e/delete.py" -- --view 60,0,28
tools/native-check.py "$out/bin/wrapped" "$PROJECT" "$out/picker" --steps "$e/pick.py" -- --view 60,0,28
tools/native-check.py "$editor" "$PROJECT" "$out/shortcuts" --steps "$e/keys.py"
tools/native-check.py "$editor" "$PROJECT" "$out/last"
```

Compare captures within each run. Repeated closes should preserve recovery, Delete, the waiting picker and the edited shortcut. The portal sends cancellation only after the second close. The shortcut check saves, waits for exit and reopens the editor.

[probe.rs](probe.rs) records the original injected Stay check from the disposable build. The maintained tests run from `desktop` with `cargo test --locked --offline --release deferred_close` and `cargo test --locked --offline --release save_before_quitting`.
