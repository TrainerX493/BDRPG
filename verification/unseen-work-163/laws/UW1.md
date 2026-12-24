# UW1: a save never replaces work its user hasn't seen

**Not signed.** For the Bend model.

## In short

BDRPG never saves over a version of a project that you haven't opened, saved or been asked about in that editor. The one gap is another program that changes the file in the instant between the last look and the save. If nothing gets in the way, saving works.

The first law says more than "never replace unseen work". BDRPG also never takes away a folder, the copy of a damaged file, or the original after a Save As, and it never opens, changes, saves or closes a project by itself. An editor that did could save over work you never saw, or lose your own changes. The price: autosave would need a new law and a new signature.

## In plain words

Any number of editors open, change and save projects, in any order and all at once. Any of them can crash at any moment. Other programs change files and move folders whenever they like. After everything that can have happened so far, look at whatever happens next:

1. **No unseen work is replaced.** Whatever an editor does, every project file stays as it is, unless that editor says "Saved". Then only one file changes, and:
   - It holds exactly the work that was on that editor's screen when its user pressed the button, or an empty project after New.
   - It is in the place that the button was for. That is the open project's place for Save, the chosen one for New and Save As, and the one that the question named for Yes. Save As into the open project's own folder is simply a Save.
   - It took the place of nothing, or of the one version that this save may replace. For Save, that is the version this editor last opened or saved. For Yes, it is the version the question was about. New, and a Save As without a question, may replace nothing at all.
   - If this build can't open the version that it may replace, a copy of exactly those bytes was put beside it, by this save or an earlier one.

   Folders and copies stay too. Every path that leads to a folder still leads to that folder, and every folder still has all the copies that were kept there. Where a path led nowhere, an editor may make a new, empty folder.

   An editor also acts only for its user. It opens or changes a project only when its user does, and it doesn't close by itself. One button allows one save: once the editor says that it saved or stopped, or asks something, it needs another button.
2. **A healthy save goes through.** When no editor is in the middle of a save, and the place still holds exactly what the button is to replace, pressing Save, Save As, New or Yes ends in "Saved", with the user's work in the file, or an empty project after New, as long as nothing else happens until then. It doesn't matter what happened before, or which editors crashed. A missing folder is made.

**The one exception** is the last instant. A save looks at the file one last time, and in its next step it replaces it. If a program that ignores BDRPG's lock rewrites the file between those two, the save replaces that without noticing, and keeps no copy of it. The first law allows only this: the last look still found the right version, and what the save replaced is exactly what another program put there after it. New, and a Save As into an empty place, have no such exception.

The second law is there because a program that never saves would fit the first one.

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

A signature would cover exactly these files:

| File | SHA-256 |
| --- | --- |
| `statements.bend` | `45581966652544b4a06439f2ede8d6311f23e3f86236440c4daa8b23b00f7dcd` |
| `subject.bend` | `7ae93c7da94f1e31fb6ad16375c74e76a499cf3b95d3a55e6a798b680078a751` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What the words mean

- **History.** A list of steps, of any length. A step is a button in some editor, the next thing that an editor's save does, a failure or a crash of an editor, or another program changing one file or one path. The laws hold after every such list, so also in the middle of a save, and of several at once.
- **Seen.** A version is seen once its user opened it in this editor, this editor saved it, or its user was asked about it. "Screen" in the laws is what the editor says: "Opened", "Replace this?", "Saved", and which version that was about. The real question names the folder and says that it holds a project. It doesn't show what is in it. For the model, a [supporting result](../supporting.bend) says that the screen tells the truth about the disk.
- **Agreed.** Yes counts for the version that the question was about, and for nothing that comes later.
- **Version.** The folder, the file and its bytes. Someone else saving the same bytes again makes a new version.
- **The place.** Save As or Yes for the open project's own folder is a Save. It counts as its own if the chosen path, or the one that the question named, and the open project's path led to the same folder at some moment since the button was pressed. Otherwise the save touches only the chosen place.
- **The copy.** Every copy that an editor ever put in the folder counts. Another program can still delete one, and the laws don't notice. They follow nothing else in the folder. The copy is there also if another program deleted the damaged file in the last instant.
- **The last instant.** The laws count steps, not time, so they can't say how short it is. BDRPG writes the new file first, so only the rename comes after the last look. If another program moves the folder in that instant, the save goes into the moved folder, by the same rules.
- **The work on the screen.** After opening or saving it is that version. Each change by its user replaces it.

## What it assumes

- **The lock works.** While one save holds a folder, no other save of BDRPG gets in. The system lets go of the folder when that BDRPG ends, also in a crash.
- **A file keeps its identity.** While an editor holds on to a file, the system never passes off another one as the same. That is how BDRPG tells a file that was saved again from the one it knew, even if both hold the same.
- **Putting the new file in place happens in one go.** Others see the old file or the new one, never a half of each. Where nothing was, the system refuses if a file is there by then.
- **A look takes no time.** In BDRPG it takes a moment: first the file, then the folder. What another program changes during the last look belongs to the last instant.
- **Nothing fails in silence.** Any step may fail, on a full disk for example, and then the save stops there. But what the system reports as done is done.

## What it leaves out

- **The Rust code.** This is about the Bend model. The normal test suite compares the real save code with the model on [13,942 histories](../README.md#the-model-and-the-real-code), which is not a proof. One known difference: BDRPG removes the empty folder that a failed save made, and the model leaves it.
- **Disk faults and power loss.** A file that was written is there. Whether it survives a power cut isn't covered.
- **macOS, Windows and some network file systems.** There BDRPG takes no lock, or can't rely on it. On some, the system can't refuse when a file has appeared where nothing was, and then the last instant can cost that file too.
- **A save that something got in the way of.** The laws don't promise that it ends, that it asks, or which message appears. Nor do they say whether it had to stop, for example because the project's file was deleted. While a question is open, the second law speaks only of Yes. Neither law promises that Open works, that a change is taken, or that No closes a question.
- **Unsaved changes.** A crash loses them. Closing, New and Open can drop them, after a question of their own.
- **What an earlier version of BDRPG does.** One that doesn't look before it saves counts as another program.

For the model, [supporting results](../supporting.bend) are proven beside the laws: every save ends once its editor carries on alone, Save As over another project asks, No closes the question, Open opens, and a change is taken.

**Later features.** The first law rules out saving, opening and reloading by itself. Autosave, opening the project again after a crash, or saving in the background while you go on working would need a new law and a new signature.
