# UW1: a save never replaces work its user hasn't seen

**Signed by the owner on 2026-12-24** ([comment](https://github.com/TrainerX493/BDRPG/pull/355#issuecomment-8048800245)), for the Bend model.

## In short

BDRPG never saves over a version of a project that you haven't opened, saved or been asked about in that editor. The one gap is another program that changes the file in the instant between the last look and the save. If nothing gets in the way, saving works.

That is what the owner picked. The first law adds four things:

| Added | Without it, BDRPG could |
| --- | --- |
| BDRPG changes only the project file in the place you chose, and only when it says "Saved". That file then has the work on the screen | say "Saved" on a full disk, ruin your last save when a save fails, or have Save As save over the original |
| Save replaces only the version you last opened or saved, New nothing, and Save As into another folder only what you said Yes to | replace a project although you said No, or put a new, empty one over it |
| It keeps a copy of a damaged file that you let it replace, and never takes away a copy or a folder | lose what was in that file |
| It opens, changes and saves a project only for you, and never closes by itself | load someone's newer version by itself and then save over it, or drop your changes |

The price: autosave, saving in the background, or opening the project by itself after a crash would need a new law and signature.

## In plain words

Any number of editors open, change and save projects at once, and any of them can crash at any moment. Other programs change files and move folders whenever they like. Whatever has happened so far:

1. **No unseen work is replaced.** Whatever an editor does, every project file stays as it is, unless that editor says "Saved". Then only one file changes, and:
   - It holds exactly the work that was on that editor's screen when its user pressed the button, or an empty project after New.
   - It is in the place that the button was for: the open project's for Save, the chosen one for New and Save As, and the one in the question for Yes. Save As or Yes for the open project's own folder is a Save.
   - It took the place of nothing, or of the one version that this save may replace: for Save the one that this editor last opened or saved, and for Yes the one that the question was about. New, and a Save As without a question, may replace nothing at all.
   - If this build can't open the version that it may replace, a copy of exactly those bytes was put beside it, by this save or an earlier one.

   Every path that leads to a folder still leads there, and every folder still has all its copies. Where a path led nowhere, an editor may make a new, empty folder.

   An editor opens or changes a project only when its user does, and it doesn't close by itself. It asks only about the place that its button was for. One button allows one save: once the editor says that it saved or stopped, or asks something, it needs another button.
2. **A healthy save goes through.** When no editor is in the middle of a save (a crashed one isn't), and the place still holds exactly what the button is to replace, pressing Save, Save As, New or Yes ends in "Saved", with the user's work in the file, or an empty project after New, as long as nothing else happens until then. A missing folder is made.

**The one exception** is the last instant, between a save's last look at the file and its next step, which replaces it. If a program that ignores BDRPG's lock rewrites the file in between, the save replaces that without noticing, and keeps no copy. The first law allows only this: the last look still found the right version, and what the save replaced is exactly what another program put there after it. New, and a Save As into an empty place, have no such exception.

Without the second law, a program that never saves would pass.

## Exact statements

From [statements.bend](../statements.bend), with every definition they use in that file and [subject.bend](../subject.bend):

```python
law no_unseen_work_is_replaced:
  for history: List<&2, M.Step>
  for step: M.Step
  for folder: Nat
  for path: Nat
  Respects(history, step, folder, path)

law a_healthy_save_goes_through:
  for history: List<&2, M.Step>
  for e: Nat
  for button: M.Button
  for id: Nat
  for path: Nat
  for version: Maybe<&2, M.Version>
  for quiet: Quiet(history)
  for wanted: {aim(M.run(history), screen(history, e), button, project(history, e)) == Some{Goal{path, version}} : Maybe<&2, Goal>}
  for there: {M.look(M.run(history), path) == version : Maybe<&2, M.Version>}
  exs steps: Nat
  Went(goes_on(steps, e, id, M.Choose{e, button} <> history), e, path,
    written(Some{Pressed{button, history}}, e))
```

The signature covers exactly these files:

| File | SHA-256 |
| --- | --- |
| `statements.bend` | `45581966652544b4a06439f2ede8d6311f23e3f86236440c4daa8b23b00f7dcd` |
| `subject.bend` | `7ae93c7da94f1e31fb6ad16375c74e76a499cf3b95d3a55e6a798b680078a751` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What the words mean

- **History.** A list of steps, of any length. A step is a button in some editor, the next thing that a save does, a failure or a crash of an editor, or another program changing one file or one path.
- **Seen.** A version is seen once its user opened it in this editor, this editor saved it, or its user was asked about it. "Screen" in the laws is what the editor says: "Opened", "Replace this?", "Saved", and which version that was about. The real question names the folder, but doesn't show what is in the project. A [supporting result](../supporting.bend) says that the model's screens tell the truth about the disk.
- **Version.** The folder, the file and its bytes. The same bytes in another file are another version.
- **The open project's own folder.** A chosen path counts as leading there if, at some moment since the button was pressed, it led to the same folder as the open project's.
- **The copy.** Every copy that an editor ever put in the folder counts. Another program can still delete one, and the laws don't notice. They follow nothing else in the folder.
- **The last instant.** The laws count steps, not time, so they can't say how short it is. BDRPG writes the new file first, so only the rename comes after the last look. If another program moves the folder in that instant, the save follows it, by the same rules.
- **The work on the screen.** After opening or saving it is that version. Each change replaces it.

## What it assumes

- **The lock works.** While one save holds a folder, no other save of BDRPG gets in. The system lets go of the folder when that BDRPG ends, also in a crash.
- **A file keeps its identity.** While an editor holds on to a file, the system never passes off another one as the same. That is how BDRPG notices a file that was saved again. The laws take this as given.
- **Putting the new file in place happens in one go.** Others see the old file or the new one, never half of each. Where nothing was, the system refuses if a file is there by then.
- **A look takes no time.** In BDRPG it takes a moment: first the file, then the folder. What another program changes during the last look belongs to the last instant.
- **Nothing fails in silence.** Any step may fail, and then the save stops there. But what the system reports as done is done.

## What it leaves out

- **The Rust code.** This is about the Bend model. The normal checks don't run Bend. They compare fingerprints of the proof files, and the real save code with the model on [13,942 histories](../README.md#the-model-and-the-real-code), which is not a proof. The comparison has its own copy of the few lines that decide when to ask, uses projects with one empty map, and never makes a step fail. Other tests cover the first two, and make the lock, the write, each sync and the rename fail. The [README](../README.md#the-model-and-what-it-stands-for) lists the known differences. For example, BDRPG removes the empty folder that a failed save made, and New reports an error if the disk can't confirm the new project, which is there.
- **Disk faults and power loss,** such as whether a written file survives a power cut.
- **macOS, Windows and some network file systems.** There BDRPG takes no lock, or can't rely on it. On some, the system can't refuse when a file has appeared where nothing was, and then the last instant can cost that file too.
- **A save that something got in the way of.** The laws don't promise that it ends, that it asks, or which message appears. Nor do they say whether it had to stop, for example because the file was deleted. While a question is open, the second law speaks only of Yes. Neither law promises that Open works, that a change is taken, or that No closes a question. For the model, [supporting results](../supporting.bend) prove these three, and also that Save As over another project asks and that every save ends once its editor carries on alone.
- **Unsaved changes.** A crash loses them. Closing, New and Open can drop them, after a question of their own.
- **Earlier versions of BDRPG.** One that doesn't look before it saves counts as another program.
