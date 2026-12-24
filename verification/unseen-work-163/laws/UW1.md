# UW1: a save never replaces work its user hasn't seen

**Not signed.** For the Bend model.

## In plain words

Any number of editors open, change and save projects, in any order and all at once. Any of them can crash at any moment. Other programs change files and move folders whenever they like. After everything that can have happened so far, look at whatever happens next:

1. **No unseen work is replaced.** Whatever an editor does, every project file stays as it is, unless that editor says "Saved". Then exactly one file changes, and:
   - It holds exactly the work that was on that editor's screen when its user pressed the button, or an empty project after New.
   - It is in the folder that the button was for. That is the open project's folder for Save, the chosen one for New and Save As, and the one that the question named for Yes.
   - It took the place of nothing, or of the one version that this save may replace. For Save, that is the version this editor last opened or saved. For Yes, it is the version the question was about. New, and a Save As without a question, may replace nothing at all.
   - If this build can't open the version that it may replace, a copy of exactly those bytes is beside the new file. That holds even if another program deleted that version in the last instant.

   And whatever an editor does, every path that leads to a folder still leads to that folder, and every folder still has all the copies that were kept there. An editor may make a folder where there was none.
2. **A healthy save goes through.** When no editor is in the middle of a save, and the place still holds exactly what the button is to replace, pressing it ends in "Saved", with the user's work in the file, as long as nothing else happens until then. Crashed editors and everything before that don't matter. A missing folder is made.

**The one exception** is the last instant. A save looks at the file one last time, and in its next step it replaces it. If a program that ignores BDRPG's lock rewrites the file between those two, the save replaces that without noticing, and keeps no copy of it. The first law allows only this: the last look still found the right version, and what the save replaced is exactly what another program put there after it. It never applies to a save that may replace nothing. If another program moves the folder in that instant, the save goes into the moved folder, by the same rules.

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
| `statements.bend` | `4df8815af042b90a89173a52377e8837f77151e63f816ee7c7b6e037074fefd0` |
| `subject.bend` | `7ae93c7da94f1e31fb6ad16375c74e76a499cf3b95d3a55e6a798b680078a751` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What the words mean

- **History.** A list of steps, of any length. A step is a button in some editor, the next thing that an editor's save does, a failure or a crash of an editor, or another program changing one file or one path. The laws hold after every such list, so also in the middle of a save, and of several at once.
- **Seen.** A version is seen once this editor opened it, saved it, or asked about it. "Screen" in the laws is what the editor says: "Opened", "Replace this?", "Saved", and which version that was about. The real question names the folder and says that it holds a project. It doesn't show what is in it. For the model, a [supporting result](../supporting.bend) says that the screen tells the truth about the disk.
- **Agreed.** Yes counts for the version that the question was about, and for nothing that comes later.
- **Version.** The folder, the file and its bytes. If someone saves the same bytes again, that is a new file and so a new version. A save by an editor that still has the older one stops, though nothing would be lost.
- **The place.** Save As or Yes for the open project's own folder is a Save. It counts as its own if the path that was chosen, or that the question named, led there at some moment since the button was pressed. Otherwise the open project stays as it is.
- **The copy.** Every copy that an editor ever put in the folder counts. Another program can still delete one, and the laws don't notice.
- **The work on the screen.** After opening or saving it is that version. Each change to the project replaces it.

## What it assumes

- **The lock works.** While one save holds a folder, no other save of BDRPG gets in. The system lets go of the folder when that BDRPG ends, also in a crash.
- **A file keeps its identity.** While an editor holds on to a file, the system never passes off another one as the same. That is how BDRPG tells a file that was saved again from the one it knew, even if both hold the same.
- **Putting the new file in place happens in one go.** Others see the old file or the new one, never a half of each. Where nothing was, the system refuses if a file is there by then.
- **A look takes no time.** In BDRPG it takes a moment: first the file, then the folder. What another program changes during the last look belongs to the last instant.
- **Nothing fails in silence.** Any step may fail, on a full disk for example, and then the save stops there. But what the system reports as done is done.

## What it leaves out

- **The Rust code.** This is about the Bend model. The normal test suite compares the real save code with the model on [13,942 histories](../README.md#the-model-and-the-real-code), which is not a proof.
- **Disk faults and power loss.** A file that was written is there. Whether it survives a power cut isn't covered.
- **macOS, Windows and some network file systems.** There BDRPG takes no lock, or can't rely on it. On some, the system can't refuse when a file has appeared where nothing was, and then the last instant can cost that file too.
- **A save that something got in the way of.** The laws don't promise that it ends, that it asks, or that it keeps your changes on the screen. Nor do they say whether it had to stop, or which message appears. An open question takes only Yes and No, so then they promise nothing for other buttons. For the model, [supporting results](../supporting.bend) are proven beside the laws: every save ends once its editor carries on alone, Save As over another project asks, No closes the question, and a save that stops leaves your changes as they were.
- **An empty folder that a failed save made.** BDRPG removes that again, so there a path does lose its folder. The model leaves the folder there. Only an empty folder is ever removed.
- **Opening a project.** The laws don't promise that Open works.
- **Other files in the folder.** The laws follow project files and the copies of those that this build can't open, and nothing else.
- **A project that was deleted.** If the open project's file is gone, nothing can be lost, so the laws don't say whether Save may make it again. In the model and in BDRPG it stops.
- **Unsaved changes on the screen.** Closing, New and Open can drop those, after a question of their own.
- **What an earlier version of BDRPG does.** One that doesn't look before it saves counts as another program.
