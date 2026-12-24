# Never replace unseen work (#163)

**Not signed.** A Bend proof that, in a model of how BDRPG saves, no editor ever replaces a project it hasn't shown its user, whatever other editors, outside programs and crashes do, and that a save which nothing gets in the way of goes through. It proves nothing about the Rust code, which is [compared with the model](#the-model-and-the-real-code) on 13,297 histories instead. [UW1](laws/UW1.md) has the exact statements, what they mean and what they leave out. They need the owner's signature, and so does any change to them or to a definition they use.

| File | Holds |
| --- | --- |
| [subject.bend](subject.bend) | The model: folders, files, locks, editors, and one step of anyone at a time |
| [statements.bend](statements.bend) | What "unseen", "agreed" and "goes through" mean, and the two laws. It uses only buttons, screens and what is on disk, never a lock, a comparison or a stage of a save |
| [facts.bend](facts.bend), [phases.bend](phases.bend), [steps.bend](steps.bend), [locks.bend](locks.bend), [history.bend](history.bend) | What stays true along every history |
| [replaced.bend](replaced.bend) | The first law |
| [free.bend](free.bend), [alone.bend](alone.bend), [healthy.bend](healthy.bend) | The second law |
| [proof.bend](proof.bend) | Both laws, to check |
| [supporting.bend](supporting.bend) | Four results that go with the laws and aren't to be signed: whatever a save replaces was on its editor's screen before; screens tell the truth about the disk; a locked folder always has a running save; Save As over anything asks first |
| [examples.bend](examples.bend) | Ten hand-worked stories, such as two editors saving at once, a crash, and a file repaired while the question was open |
| [controls/](controls/controls.py) | Seventeen wrong ways of saving, each with a history that makes a law false, and weakened definitions that are refused |
| [replay.py](replay.py) | Runs the kernel directly on the pinned books, and on two wrong proofs |
| [answers.bend](answers.bend), [histories.txt](histories.txt) | A program that runs the model on histories, and its answers |

## The model and what it stands for

| Step in the model | In the code |
| --- | --- |
| `Open` | `Session::open`, `Project::open_bound`: `Baseline::read` and `decode` |
| `Save` | `save_current` in `desktop/src/dialogs.rs`, `Session::save`, `Project::save_bound`, `Binding::save`, then `replace` |
| `SaveAs`, `Looking` | `offer_save_as`, first with `changed` false and, after `SaveError::Changed`, true: `is_open_directory`, then `Found::look` |
| `Asks`, `Yes`, `No` | `Dialog::SaveOver`. Yes is `save_as` in the same file with the `Found` that was shown |
| `New` | `Session::create`: `Project::save_as` with `Found::Nothing` |
| `Placing` | `is_open_directory` in `Session::save_as` |
| `Entering` | `in_folder`: `create_dir` where the save is to make something new. Then `open_directory` in `replace` |
| `Locking` | `directory.try_lock()` in `replace` |
| `Checking` | the first `check(path, directory, expected)` in `replace_locked` |
| `Staging` | `prepare()`, which is `preserve_unreadable` and `encode`. The copy goes into the locked folder itself, by its `/proc/self/fd` name. Then `Pending::create`, `write_all`, `set_permissions` and `sync(&file)` |
| `Rechecking` | the second `check(path, directory, expected)` |
| `Renaming` | `staging.publish(expected.is_none())`, `sync(directory)`, `directory.unlock()`, the new `Baseline`, and the message |
| `Break` | an error on the way, see below |
| `Crash` | the process ends. The system drops its lock, and a new file that wasn't renamed stays beside the project |
| `Rewrite`, `Repoint` | what other programs do to a `project.json`, and to the folders that lead to it |

How a save ends early in the code, and what the model has for that:

| In the code | In the model |
| --- | --- |
| `SaveError::Changed`: the folder that held the old version can't be opened, either `check` finds something else, or the rename finds a file where there was none | `refuse`. Save and New stop. Save As and Yes unlock, go back to `Looking` and ask again |
| The folder is busy (`WouldBlock`) | `Locking` stops |
| Any other `SaveError::BeforeReplace`: the folder can't be made, opened or locked, there is no `/proc` for the copy, the copy or the new file can't be written or synced, or the rename fails | `Break` before that step. A copy that was already made stays, which is `Break` right after `Staging` |
| Open, or the look right after a press, fails | Like not pressing it. For a project from an earlier version, a link or a special file, the model stops too |

A file is its identity (device and inode) and its bytes. A version is a folder and the file in it. Editors, folders, paths, identities and contents are plain numbers, without limit.

What the model leaves out:

- **Within a step.** Each look is one step. The code looks at the file and at where the path leads one after the other. What another program changes in between, the model has as changed right before or right after the look. The rename, the folder sync, the unlock and the message are one step too. A crash between them is a crash right after. Another save that finds the folder still locked is told so, which the model has as `Break`.
- **The disk.** Faults, power loss and unconfirmed syncs. `Session::create` reports an unconfirmed sync as an error although the project is there.
- **An empty folder that a failed save made.** The code removes it again. For the model that is an outside program moving folders.
- **Leftover files.** The new file of a crashed save, and an outside program that changes a new file before its rename. The copies in a folder are all that were ever put there, even if someone deletes one later.
- **Other ways to write.** `Project::save` replaces without asking, and `Project::create_new` makes a new folder. The editor uses neither.
- **The screen.** What the messages say, the half second in which a Save As question takes no click, that a held key doesn't answer it, and the question about unsaved changes before New and Open.
- **Projects with no maps**, which the editor can't open.

What it assumes about the system, on Linux:

- A lock belongs to one save at a time and goes when its process ends. This isn't so on every network file system.
- An open file or folder keeps its identity to itself, so nobody else gets the same number. `Baseline` keeps both open.
- A rename replaces a file in one go. With `RENAME_NOREPLACE` it refuses where a file is. File systems without that, NFS for one, get a plain rename, and there the exception for the last instant covers new files too.
- `canonicalize` gives one name to one folder. Two mounts of the same folder break this only for `is_open_directory`, so Save As asks about the open project's own file.

macOS and Windows take no lock, so the laws don't cover them.

## Checks

With the pinned [Bend 2.0.41 and Lean 4.34.0](../toolchains/bend-2.0.41/README.md), on Linux x86_64. `bend`, `base.bend` and the built kernel match that lock.

| Entry | `--verdict` | Emitted book | Definitions | Kernel run on the book |
| --- | --- | --- | --- | --- |
| `proof.bend` | ALL PROOFS CHECK | `83766163278093a8172361d4e21e43409510fbcc23ddac728885c870949887d4` | 464 | ALL PROOFS CHECK |
| `supporting.bend` | ALL PROOFS CHECK | `e87939f7f336df860b720f86a5239b11713394f37081fd32a82b5d5d2c23fffd` | 536 | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `7ce2c8432ae268f2940e07468ca913e8b8751fa59fc777cdd547d85d199b89ac` | 505 | ALL PROOFS CHECK |

`subject.bend`, `facts.bend` and `answers.bend` also pass on their own. The other files hold parts of the proof and import the statements without their proof, so alone each says `2 TODOs found`: the two laws.

There is no `@unsafe` definition, foreign code or `?` placeholder. In a copy of the emitted `proof.bend` book, a proof of the first law taken for the next folder, and one of the second with two numbers swapped, are refused by the kernel at that law. `python3 -I replay.py BEND KERNEL` runs all of this but the first column.

### Wrong ways of saving

For each of these, `controls/` changes the model and proves the law false from one written-out history. The proof checks against the changed model, with the kernel too, and not against the real one. So these laws are false for a wrong protocol, and not only unproved. `python3 -I controls/controls.py BEND verdict` runs them.

| Changed | False | The history |
| --- | --- | --- |
| No lock | 1 | A is about to rename. B saves all of its work. A replaces it |
| The lock is let go before the second look | 1 | the same |
| No second look | 1 | Another program rewrites the file while A writes its new one. A replaces that |
| Only the name is compared | 1 | A saves. B, who still has the version before, saves over it |
| Only name and bytes are compared | 1 | B saves the same bytes again. A replaces that later file |
| The file is compared, but not its bytes | 1 | Another program changes the file in place. A replaces that |
| Save As asks nothing | 1 | A picks a folder with another project, which is gone |
| Yes counts for whatever is there by then, as before #352 | 1 | A is asked about an unreadable file. It is repaired. A says Yes, and the repaired project is gone |
| New replaces a project | 1 | B makes a new project where one is |
| A plain rename where nothing was | 1 | A project appears in the last instant. A replaces it |
| No copy of an unreadable file | 1 | A says Yes to replacing one. Its bytes are gone |
| The copy is of what is there while it is made | 1 | The file holds other bytes just then. The copy has those, and the ones agreed to are gone |
| "Saved", and nothing written | 1 | A saves |
| "Saved", and an empty project written | 1 | A saves |
| Written into another folder | 1 | A saves |
| Save always stops | 2 | A saves |
| A crash keeps the lock | 2 | A crashes during a save. B can never save again |

Leaving out only the first look isn't here. The second look finds all that it would, so the laws should hold without it. The histories below catch it.

### Weakened definitions

A law can also be hollowed out by weakening a definition it uses. `controls.py BEND definitions` makes 23 such changes to `statements.bend` and 5 to `subject.bend`, one at a time, such as "any copy will do", "one outside change excuses every later save" and "crashes keep the lock". The unchanged proof refuses most of them, and the supporting results or the examples the rest. It prints what each would say and where it is refused. This can't catch every such change, so the files are pinned too.

### Pinned files

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of `statements.bend` and `subject.bend`, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It doesn't replay Bend.

## The model and the real code

[`every_history_ends_as_the_bend_model_says`](../../crates/editor-model/tests/unseen_work.rs) runs in the normal suite on Linux. It plays 13,297 histories with real `Session`s on real folders, and compares what every button did and what every folder holds at the end, to the last byte, with what this model says. The top of [answers.bend](answers.bend) explains how they are written.

- **9,882 short ones:** every history of up to two moves out of 39, and every one of three moves out of 22 that ends with a button. The moves are the buttons of two editors, and what other programs do. Each starts from three arrangements. Left out are histories in which editor b goes first, as both editors start alike in two of the three, and answers to questions that can't be there.
- **2,415 with moves inside a save:** eight kinds of save, stopped before each look, the copy, the rename and the message. There another editor saves, another program changes the file or the folder, or the process is killed. 480 of them do something at two of those points, such as changing a file and changing it back.
- **1,000 longer ones:** 8 to 14 moves of three editors, picked at random from a fixed seed. 881 have moves inside saves.

One in 20 runs in the system's temporary folder, and the rest in memory (`/dev/shm`) where there is one, because thousands of saves sync slowly on some disks.

- **The code changes:** the test fails if one of those outcomes does. [31 faults in the real code](../../docs/reviews/evidence/2026-12-24-i163-unseen-work-law/README.md), each made alone, all fail it. Thirteen are the first six in the table above, Yes for whatever is there by then, New over a project, a plain rename, both faults of the copy, nothing written, and a Save that always stops. Others are: no first look, a copy that goes to the folder's path, a lock that is never let go, a path that leads elsewhere by now, a saved version that isn't remembered, a new file left behind, an older project taken for an unreadable one, and a busy folder taken for a changed one.
- **The model changes:** the pinned hashes fail, and `histories.txt` has to be made again.

**What it found.** At first, 21 histories ended differently. The copy of an unreadable file went to whatever folder was at the project's path by then, and not into the folder that the save had locked. That is fixed in [#352](https://github.com/TrainerX493/BDRPG/pull/352) (`d4f3d18`), and now every history agrees.

This is agreement on those histories, not a proof about the Rust code. The dialogs aren't part of it: the test has its own few lines for `offer_save_as` and `save_as` in `desktop/src/dialogs.rs`, which can't be built without the desktop. It steps into a save through hooks that exist only in test builds (the feature `save-step-test-hooks`, which only the tests of `editor-model` turn on). In the test one move ends before the next begins, except at those five points. While the code still holds the lock after its rename, other saves into that folder aren't tried, because there the model is one step ahead.

To make `histories.txt` again, with the pinned Bend, from the repository root (`split` because Bend runs out of stack on one large file):

```sh
cargo test --locked -p editor-model --test unseen_work -- --ignored
rm -rf target/tmp/histories && mkdir target/tmp/histories && split -C 10000 -a 3 target/tmp/unseen-work-histories.txt target/tmp/histories/
bend verification/unseen-work-163/answers.bend target/tmp/histories/* > target/tmp/answers.txt
mv target/tmp/answers.txt verification/unseen-work-163/histories.txt
```

Then update its line in `SOURCES.sha256`, and the hash of that file in `tools/verify.sh`.

## Reviews

None yet.
