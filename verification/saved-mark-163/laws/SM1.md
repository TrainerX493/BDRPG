# SM1: without the unsaved mark, everything is saved

**Signed by the owner on 2026-12-31** ([comment](https://github.com/TrainerX493/BDRPG/pull/430#issuecomment-8239403473)), for the Bend model. Two laws, both proved for every history. [The package](../README.md) has the proof and its checks.

## In plain words

The bar at the bottom of the editor says "Saved" or "Unsaved". Quit, New and Open ask about unsaved changes only while it says "Unsaved". So a wrong "Saved" would lose work without a question.

Open or make a project and do whatever you like. This is always so:

1. **"Saved" is true.** While the bar says it, the project's file has everything in the project: every map with its name, all that is on it, its settings, and which numbers were used up.
2. **"Unsaved" goes away again.** It's gone right after a save that worked, and whenever everything is as it was saved, for example after Undo. One exception: after you rename a map, it may stay until you save, even if you change the name back.

A new floor uses up a number, and Undo doesn't give it back. So after painting a floor and Undo, the bar still says "Unsaved": the file doesn't know about the number yet. It's the same after you add a map and delete it again.

Without the second law, an editor that always says "Unsaved" would pass.

## The exact laws

From [statements.bend](../statements.bend), which has every word that they use, together with [subject.bend](../subject.bend), the model:

```python
law no_mark_means_all_is_saved:
  for start: List<&2, M.Sheet>
  for home: Nat
  for history: List<&2, M.Step>
  for no_mark: {M.mark(M.run(start, home, history)) == False{} : Bool}
  {M.file(M.run(start, home, history), folder(home, history)) ==
    Some{project(start, history)} : Maybe<&2, List<&2, M.Sheet>>}

law the_mark_goes_away_again:
  for start: List<&2, M.Sheet>
  for home: Nat
  for history: List<&2, M.Step>
  for as_saved: {project(start, history) == saved(start, history) : List<&2, M.Sheet>}
  for no_new_name: {renamed(history) == False{} : Bool}
  {M.mark(M.run(start, home, history)) == False{} : Bool}
```

The signature covers exactly these files:

| File | SHA-256 |
| --- | --- |
| `statements.bend` | `2ddab6de280a312711d127eb60fffe8ad4ff103012704b215fd1479cccb78d8d` |
| `subject.bend` | `7795a5c426093fd88e390c5d4abf4dc6cfe1c0162b9de432a24637b52f0529e4` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

## What the words mean

- `start` is what the project had when it was opened from the folder `home`, or when it was made there. `history` is every step since, of any number.
- `project(start, history)` is everything in the project, worked out from the steps alone. It never asks the editor.
- `saved(start, history)` is the same at the last save that worked, or at the start. `renamed(history)` is whether a map was renamed since then.
- `folder(home, history)` is the project's folder: the last one that a Save As saved it to, or `home`.
- `M.mark` is whether the editor shows its mark, and `M.file` what the project file in a folder has.

## What it leaves out

- **The Rust code.** A test only compares it with this model.
- **The file while the mark is there, and other folders.** An editor that writes the file by itself would pass. So would one whose Save As empties the old folder's file. [UW1](../../unseen-work-163/laws/UW1.md) rules out both, and says that a save that fails leaves the file alone.
- **Reading and writing.** The model takes a file to give back exactly what was written into it.
- **Other programs.** One can change or remove the file later, and the mark doesn't notice. What the next save does then is in UW1.
- **A save that the system couldn't confirm, and a power cut.** The editor counts such a save as one that worked, and shows a warning.
- **A name still being typed.** The bar still says "Saved" while you type a map's name. The name counts once it's entered. Closing the window, New and Open enter it before they look at the mark.
- **A stroke before you let go, and a height still being typed.** Nothing marks those.
- **Not in the project's file:** Undo and Redo, the clipboard, the selection, which map is open, the camera, the tool and brush, the shortcuts.
- **What a tool draws and what Undo brings back.** Both laws hold whatever it is.
- **What the editor refuses, and whether a save works.** The history says so.
- **The project's metadata,** which the editor never changes.
- **The way to the screen,** and the question before Quit, New and Open.

## Where the model and the editor differ

- **Used numbers.** The model has one count for each map. The editor keeps the highest number of each kind: floors, sides and so on. None of them ever goes down, so nothing is missed.
- **The map on the screen.** In the model, changes and Undo can go to any map. In the editor they go only to the open one.
- **Map numbers** begin at 0 here and at 1 in the editor.
- **Opening or making another project** begins a new history.
- **Never seen:** only the model remembers a deleted map until the next save, and compares the open map when it's opened again.

## What the comparison looks at

[A test](../README.md#the-model-and-the-real-code) plays 80 generated histories in the real editor's `Session`, on real folders. After every move it compares the mark, the project's folder, what a fresh reader finds in the file, and the whole project. It has no dialogs and no screen. That is a sample, not a proof.

## What it would catch

Opening another map forgets that the first one changed. A save that fails takes the mark away. After Save As, Save still writes into the old folder. Undo after a save doesn't bring the mark back. A rename, a new map or a used number isn't noted, or isn't in the file. A deleted map comes back. The mark comes one step late, or never goes away.

For [36 wrong editors](../README.md#wrong-editors) of these kinds, one of the laws is proved false. It can't notice a mistake in what it leaves out, or one in the Rust code.
