# Never replace unseen work (#163)

**Not signed.** A Bend proof that, in a model of how BDRPG saves, no editor ever replaces a project it hasn't shown its user, takes a path away from its folder, drops a kept copy, or opens, changes or saves a project by itself, whatever other editors, outside programs and crashes do, and that a save which nothing gets in the way of goes through. It proves nothing about the Rust code, which is [compared with the model](#the-model-and-the-real-code) on 13,942 histories instead. [UW1](laws/UW1.md) has the exact statements, what they mean and what they leave out. They need the owner's signature, and so does any change to them or to a definition they use.

| File | Holds |
| --- | --- |
| [subject.bend](subject.bend) | The model: folders, files, locks, editors, and one step of anyone at a time |
| [statements.bend](statements.bend) | What "unseen", "agreed" and "goes through" mean, and the two laws. It uses only buttons, screens and what is on disk, never a lock, a comparison or a stage of a save |
| [facts.bend](facts.bend), [phases.bend](phases.bend), [steps.bend](steps.bend), [locks.bend](locks.bend), [history.bend](history.bend) | What stays true along every history |
| [opens.bend](opens.bend) | No save may replace a project from an earlier version |
| [left.bend](left.bend) | No editor moves a path, uses an old folder for a new place, or drops a copy |
| [obeys.bend](obeys.bend) | No editor opens or changes a project by itself, or asks about another place than its save is for |
| [replaced.bend](replaced.bend) | The first law |
| [free.bend](free.bend), [alone.bend](alone.bend), [healthy.bend](healthy.bend) | The second law |
| [proof.bend](proof.bend) | Both laws, to check |
| [supporting.bend](supporting.bend), [ends.bend](ends.bend) | [Eight results](#supporting-results) that go with the laws and aren't to be signed |
| [examples.bend](examples.bend) | Twelve hand-worked stories, such as two editors saving at once, a crash, and a file repaired while the question was open. Then the second law, applied to each of its buttons |
| [controls/](controls/controls.py) | 38 wrong ways of saving, each with a history that makes a law or a supporting result false, and weakened definitions that are refused |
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

[Tests](#steps-that-fail) make the lock, the write, each sync and the rename fail.

A file is its identity (device and inode) and its bytes. A version is a folder and the file in it. Editors, folders, paths, identities and contents are plain numbers, without limit.

What the model leaves out:

- **Within a step.** Each look is one step. The code reads a large file in pieces, so a program that changes it in place twice during the last look can make it match, although it never held those bytes at one moment. That counts as the last instant too. The code looks at the file in the locked folder, and then at where the path leads. In between, another program's change to the file counts as right after the look, and one to the path as right before it. Where nothing should be, the code first looks at the path too, which can only make it stop. The rename, the folder sync, the unlock and the message are one step too. A crash between them is a crash right after. Another save that finds the folder still locked is told so, which the model has as `Break`. `offer_save_as` first asks whether the path leads to the open project's own folder, and then looks at what is there. If it comes to lead there in between, the question is about the open project's own file, which the model doesn't have. Nothing is written then, and Yes checks the folder again.
- **The disk.** Faults, power loss and unconfirmed syncs. If the folder sync after the rename fails, the save has worked, and says that the disk may not have it yet. `Session::create` reports that as an error and doesn't open the project, although it is there.
- **An empty folder that a failed save made.** The code removes it again if it is still empty. For the model that is an outside program moving folders, so the first law's words about paths don't cover it.
- **Leftover files.** The new file of a crashed save, and an outside program that changes a new file before its rename. The copies in a folder are all that were ever put there, even if someone deletes one later.
- **Other files in a project's folder.** The model has the `project.json` and the kept copies, and nothing else.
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
| `proof.bend` | ALL PROOFS CHECK | `44926476853b898ea98f0c6165836bbe77d7a65d6511f161451014c7c342b801` | 617 | ALL PROOFS CHECK |
| `supporting.bend` | ALL PROOFS CHECK | `a2de9ae71db764f0fe60e77a424030ebb3649e8adb0ef8d9bba0924eb41997b5` | 753 | ALL PROOFS CHECK |
| `examples.bend` | ALL PROOFS CHECK | `b489ac975095e11c0cbe9a0bd0be1e1288073ba6b23ccba273ad457e001e7b45` | 673 | ALL PROOFS CHECK |

`subject.bend`, `facts.bend` and `answers.bend` also pass on their own. The other files hold parts of the proof and import the statements without their proof, so alone each says `2 TODOs found`: the two laws.

There is no `@unsafe` definition, foreign code or `?` placeholder. In a copy of the emitted `proof.bend` book, a proof of the first law taken for the next folder, and one of the second with two numbers swapped, are refused by the kernel at that law. `python3 -IB replay.py BEND KERNEL` runs all of this but the first column.

### Supporting results

For every history of the model, without a signature:

1. What a save replaces was on its editor's screen before, unless another program put it there after the last look.
2. Screens tell the truth about the disk.
3. A locked folder always has a running save.
4. Save As over a project in another folder, or a file that can't be read, asks first.
5. Only a change by its user, Open, a crash and "Saved" change the project on an editor's screen. A save that stops or asks leaves it as it was. This follows from the first law, for any way of saving.
6. Every save ends once its editor carries on alone, from whatever step it is at.
7. No closes the question.
8. In an editor that neither saves nor asks, Open opens a project that is there, and a change to it counts.

Results 4, 6, 7 and 8 are about what the laws don't promise. [UW1](laws/UW1.md#what-it-leaves-out) says so.

### Wrong ways of saving

For each of these, `controls/` changes the model and proves the law, or the supporting result (R), false from one written-out history. The proof checks against the changed model, with the kernel too, and not against the real one. So these laws are false for a wrong protocol, and not only unproved. `python3 -IB controls/controls.py BEND verdict` runs them.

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
| Save As over another project saves over the open one | 1 | A picks a folder with another project. A's own file gets the work, as it was asked to go elsewhere |
| New makes the path lead to a new folder | 1 | A makes a new project where one is. Nothing at that path leads to the old one any more |
| A save throws away the copies in the folder | 1 | A says Yes to replacing an unreadable file, and then saves again. The copy is gone |
| The copy is made in the last step, if the file is still there | 1 | A says Yes to replacing an unreadable file, and another program deletes it in the last instant. No copy is left |
| Yes may replace a project from an earlier version, without a copy | 1 | A says Yes to replacing one. Its bytes are gone |
| A Save whose file changed opens that instead | 1 | A saves. B, who still has the version before, presses Save, and B's changes are gone |
| It opens that, and then puts the changes back on top | 1 | The same, and B presses Save once more. A's work is gone, without a question |
| It closes its editor | 1 | The same. B's changes are gone |
| A change shows only a step after it was made, and a Save leaves it out | 1 | A changes the project, sees the change and saves. The file doesn't have it |
| A Save that failed, and said so, goes on later by itself | 1 | A's Save fails, and later it saves without a button |
| A Save As that asked goes on without an answer once nothing is there | 1 | A is asked about a project, which another program then deletes. A's work is saved there before any answer |
| A question about one folder turns into one about another | 1 | A is asked about one project. By itself the question changes to B's, and A's Yes replaces that |
| A Save As whose folder went away uses the open project's own folder | 1 | A says Yes for another folder, which another program then takes away. A's own project is replaced, which A meant to keep |
| A new place gets the open project's own folder while that is empty | 1 | A picks a new place. Just then another program puts A's own file in place again. That project is replaced, which A meant to keep |
| No second look, but a step that shows nothing | 1 | Another program rewrites the file before that step. A replaces that |
| No lock, and another program was there too | 1 | A is about to rename. Another program writes the same version again, and then B saves. A replaces B's work |
| Save always stops | 2 | A saves |
| A crash keeps the lock | 2 | A crashes during a save. B can never save again |
| An editor says by itself that it is saving, and takes no button from then on | 2 | A saves |
| An editor answers a change by saying that it is saving, and takes no button from then on | 2 | A changes the project and saves |
| Save As over another project stops without a question | R4 | A picks a folder with another project |
| A Save whose file changed tries again for ever | R6 | A saves. B, who still has the version before, presses Save |
| No leaves the question open | R7 | A is asked and says No |

Leaving out only the first look isn't here. The second look finds all that it would, so the laws should hold without it. The histories below catch it.

### Weakened definitions

A law can also be hollowed out by weakening a definition it uses. `controls.py BEND definitions` makes 61 such changes to `statements.bend` and 10 to `subject.bend`, one at a time, such as "any copy will do", "one outside change excuses every later save" and "crashes keep the lock". Each clause of the two laws has at least one. The unchanged proof refuses most of them, and the supporting results or the examples the rest. It prints what each would say and where it is refused. This can't catch every such change, so the files are pinned too.

### What the laws allow, and what they rule out

Both laws also hold for two ways of saving that BDRPG doesn't use. The second review proved that, and it was [proven again](../../docs/reviews/evidence/2026-12-24-i163-unseen-work-law/README.md) for the present laws. That is fine, because neither loses anything:

- **`copies_once`:** no second copy of an unreadable file where the same bytes were ever kept before. The first copy has them. If another program deleted that one, the laws don't notice, as UW1 says.
- **`earlier_with_copy`:** a Yes may replace a project from an earlier version, after keeping a copy. BDRPG refuses instead.

The other way round, the laws rule out some that would be safe, and a change to one of those would need new laws:

- **Look and replace in one step.** The laws are written for a save that looks first and then replaces. They ask where the path led at the step before. A save in the background while its user goes on working, and an Open that takes several steps, are ruled out in the same way, though they could be safe.
- **Saving, opening or reloading by itself,** such as autosave, or opening the project again after a crash.

### Pinned files

`tools/verify.sh`, and so every GitHub run, checks the exact hashes of `statements.bend` and `subject.bend`, and through `SOURCES.sha256` every other file here but this page. No file can be added or left out. It also compares the hashes on UW1's page with the two files and the [toolchain lock](../toolchains/bend-2.0.41/evidence.json), and those at the top of `histories.txt` with `answers.bend` and `subject.bend`, which gave its answers.

None of this runs Bend. So it doesn't catch someone who changes a definition and every pin with it: only checking the proofs again shows whether they still hold, and only reading the change shows whether the laws still say the same.

To make `SOURCES.sha256` again after a change, from this folder, and then put its hash in `tools/verify.sh`:

```sh
git ls-files -- . ':!README.md' ':!SOURCES.sha256' | LC_ALL=C sort | xargs sha256sum > SOURCES.sha256
```

## The model and the real code

[`every_history_ends_as_the_bend_model_says`](../../crates/editor-model/tests/unseen_work.rs) runs in the normal suite on Linux. It plays 13,942 histories with real `Session`s on real folders, and compares three things with what this model says: what every button did, what every folder holds at the end, to the last byte, and the work on every editor's screen, at the end and after each save that stopped or asked. The top of [answers.bend](answers.bend) explains how they are written.

- **9,882 short ones:** every history of up to two moves out of 39, and every one of three moves out of 22 that ends with a button. The moves are the buttons of two editors, and what other programs do. Each starts from three arrangements. Left out are histories in which editor b goes first, as both editors start alike in two of the three, and answers to questions that can't be there.
- **3,060 with moves inside a save:** eight kinds of save, stopped before each look, the copy, the rename and the message. There another editor saves, another program changes the file or the folder, or the process is killed. 480 of them do something at two of those points, such as changing a file and changing it back.
- **1,000 longer ones:** 8 to 14 moves of three editors, picked at random from a fixed seed. 881 have moves inside saves.

One in 20 runs in the system's temporary folder, and the rest in memory (`/dev/shm`) where there is one, because thousands of saves sync slowly on some disks.

- **The code changes:** the test fails if one of those outcomes does. [34 faults in the real code](../../docs/reviews/evidence/2026-12-24-i163-unseen-work-law/README.md), each made alone, all fail it. Thirteen are the first six in the table above, Yes for whatever is there by then, New over a project, a plain rename, both faults of the copy, nothing written, and a Save that always stops. Others are: no first look, a copy that goes to the folder's path, a lock that is never let go, a path that leads elsewhere by now, a saved version that isn't remembered, a new file left behind, an older project taken for an unreadable one, a busy folder taken for a changed one, a save that stops and loses the changes, and a refused save that takes the changed file for its own, so that the next one replaces it.
- **The model changes:** the pinned hashes fail, and this test too, until `histories.txt` is made again.

**What it found.** At first, 21 histories ended differently. The copy of an unreadable file went to whatever folder was at the project's path by then, and not into the folder that the save had locked. That is fixed in [#352](https://github.com/TrainerX493/BDRPG/pull/352) (`d4f3d18`), and now every history agrees.

This is agreement on those histories, not a proof about the Rust code. The dialogs aren't part of it: the test has its own few lines for `offer_save_as` and `save_as` in `desktop/src/dialogs.rs`, which can't be built without the desktop. It steps into a save through hooks that exist only in test builds (the feature `save-step-test-hooks`, which only the tests of `editor-model` turn on).

What the test can't see:

- **Anything between those five points.** Other moves happen before a step of a save, never in the middle of one. A save that deleted the old file right before its rename, or moved it aside, would pass, although a crash there loses the project. So would a last look that comes too early, or a new one that isn't at one of the points. [Other tests](#steps-that-fail) catch the first two.
- **A step that fails.** The same tests make the lock, the write, each sync and the rename fail.
- **What is in a project.** Each has one empty map, whose name stands for the work.
- **Another save while the code still holds the lock after its rename.** There the model is one step ahead, so the test doesn't try it.
- **What the messages say,** and in what order the disk is synced. Other tests cover both.

To make `histories.txt` again, with the pinned Bend, from the repository root (`split` because Bend runs out of stack on one large file):

```sh
cargo test --locked -p editor-model --test unseen_work -- --ignored
rm -rf target/tmp/histories && mkdir target/tmp/histories && split -C 10000 -a 3 target/tmp/unseen-work-histories.txt target/tmp/histories/
bend verification/unseen-work-163/answers.bend target/tmp/histories/* > target/tmp/answers.txt
cd verification/unseen-work-163
{ sha256sum answers.bend subject.bend; cat ../../target/tmp/answers.txt; } > histories.txt
```

Then [pin it](#pinned-files).

### Steps that fail

[failed_saves.rs](../../crates/editor-model/tests/failed_saves.rs) has a step fail in a Save, a Save As over a project, over a damaged file and into a new folder, and a New. The system itself refuses the step, so the code needs no hook for it, and the tests no special rights:

- **The write:** a limit on the size of files. The first 64 bytes of the new file fit and the rest doesn't, as on a full disk.
- **The sync of the new file, the rename and the lock:** a filter for system calls (seccomp) on the thread that saves. One test has it refuse every write too, as a disk without any room does.

Each time the save has to say so, and every file and folder is as before, but for the copy of the damaged file where that was made first. The editor still has its unsaved work and its own folder, and the same save then works.

[storage/tests.rs](../../src/storage/tests.rs) has the rest, on `replace`, which every save goes through:

- **The sync of the folder** comes after the rename, when the file has already changed. If it fails, the save must still say that it worked, and that the disk may not have it yet: `a_save_whose_folder_does_not_sync_worked_and_says_so`. Older tests make the syncs of a copy, its folder and a new folder's parent fail.
- **The last look** comes after the new file is written and synced. `a_change_while_the_new_file_is_synced_is_noticed` changes the project between the two, and the save must stop.
- **The old file** stays in its place until the rename. The filter refuses every rename of a save, so that test wouldn't notice one that first moves the old file aside. In `the_old_file_stays_in_place_until_the_rename`, the system tells which files were moved away, deleted or written during a save (inotify).

[Mutations K32 to K44](../../docs/reviews/evidence/2026-12-24-i163-save-as-asks-again/README.md#mutations) break each of these, and only these tests notice.

## Reviews

- **R1, of `f649f81`: changes required.** The first law allowed ways of saving that UW1's plain words rule out, and UW1 promised more than the laws in a few places. The law was tightened, and each wrong way of saving that the review named got a row in the table above.
- **R1b, of `32fe9b2`: changes required.** Both laws still allowed a refused Save to open the changed file by itself and then replace it, and a Save As to use the open project's own folder. Both are tightened since, and more of the same kind was found and closed.
- **[R1c](https://github.com/TrainerX493/BDRPG/pull/355), of `6464728`: pass with follow-ups.** The laws and their definitions can stay as they are. Two sentences of UW1 were wrong in an edge case. They are corrected, and UW1 is shorter and has a summary.
- **R1d, of `0cf0823`: pass with follow-ups.** No test had the sync of the folder fail, or noticed a save that first moves the old file aside. Now two do. UW1's table left out that a failed save changes no project file and that New replaces nothing, and three of its sentences were hard to read. Both are corrected. The laws are unchanged.
