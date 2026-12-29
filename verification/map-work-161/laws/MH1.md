# MH1: every map keeps its own work

**Signed by the owner on 2026-12-29** ([comment](https://github.com/TrainerX493/BDRPG/pull/387#issuecomment-8202274461)), for the Bend model.

## In plain words

Open a project and do whatever you like in it, for as long as you like. This is always so:

1. **A project opens as it is.** Every map holds what the project has there, and there is nothing to undo or redo.
2. **Only the map on the screen can change.** Every other map keeps what is on it, and everything that Undo and Redo can bring back.
3. **A change makes the map what the tool drew.** That goes for every kind of change: painting, erasing, Steps and Ramps, walls, doors, a fill, a paste, a removal, a setting. It is one step for Undo, which keeps the last 50, and nothing is left to redo.
4. **A change that is refused, or that gives what is there already, does nothing.** What Redo can bring back stays too.
5. **A drag changes the map only when you let go.** After Escape, a question, another map, Undo, Redo or any other change, letting go does nothing. Undo and Redo during a drag only end the drag.
6. **Yes does what the question said,** as long as its map is open and nothing has changed that map since. If something did change it, Yes does so only when the map holds exactly what it held then. Otherwise it does nothing. After No or a new drag, or without a question, Yes does nothing.
7. **Undo brings back exactly what was there before the last change,** and Redo exactly what Undo took away.
8. **Everything else changes no map:** opening one, starting a drag, Escape, No, and the question itself.

"The question" is the one that comes before a Cut or Delete that takes more than you picked, or, along with floors, a wall, door or opening of a floor that you keep: "Delete more than the selection?" or "Delete part of a floor you keep?", and the same two with "Cut".

## The exact law

From [statements.bend](../statements.bend), which has every word that it uses, together with [subject.bend](../subject.bend), the model:

```python
law every_map_keeps_its_own_work:
  for start: List<&2, Nat>
  for history: List<&2, M.Step>
  for map: Nat
  Keeps(start, history, map)
```

`start` is what is on each map of the project, and `history` is everything that was done since it was opened. `Keeps` says what `map` then holds: what it was opened with, or what the last step makes of it by the eight points above. The words of the law go by what the user did and by what each map holds. They never look at a version number, or at the drag and the question that the model remembers.

The signature covers exactly these files:

| File | SHA-256 |
| --- | --- |
| `statements.bend` | `2c96175b7c0722455efd7e63633719bfa8a0086d16e97ab3b21e68df21196680` |
| `subject.bend` | `e5b5bfb9c86391bd782014ef772f57b36b8a356bc39e2fda8b2f6336ccbe16ce` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What it covers

Every project, with any number of maps and anything on them, every list of steps of any length, and every map. A change comes with the map that it would give, or with a refusal, and the law holds for every such map. So a tool that is made later is covered too.

## What it leaves out

- **The Rust code.** This is about a Bend model. The normal tests compare the real editor code with the model on [24 generated histories](../README.md#the-model-and-the-real-code). That is a sample, not a proof.
- **What a tool draws,** and which strokes are refused. The law takes the result as given. The Rust tests check those, with a reference that nobody has signed.
- **Adding, renaming and deleting maps.** They have no Undo.
- **The other dialogs.** Wall Height counts as a change when you press Apply. "Delete map?" and the questions before Save As, New, Open and Quit aren't questions here.
- **The numbers of floors, sides and portals.** What is on a map is here without them. A number that was used stays used after Undo, which this law doesn't say.
- **Saving,** which [UW1](../../unseen-work-163/laws/UW1.md) has, and the clipboard, the selection, the active elevation and Preview.
- **From a key or a click to a step,** such as which map a dialog belongs to.

## Where the model and the game differ

- **Any change ends a drag in the model.** In the editor too, since [#384](https://github.com/TrainerX493/BDRPG/pull/384) also for Auto Wall by keyboard. But the ending is done by the editor's controls. The code below them, `Session`, would let a setting change during a drag and go on with it.
- **A new drag, or another change, while a question is up.** In the model a drag closes the question and a change doesn't. In the editor neither can happen, because the question keeps the mouse and the keys. So of the late answers in point 6, the editor itself hardly has any. The law holds for them all the same.
- **The map was changed and holds the same again.** The law allows two things then, and both are safe. After a change by hand and another one back, model and game do nothing. After Undo and Redo, both do what the question said.
- **The first map.** The model starts on map 0. The game can start on another one (`--map`), which is a history that begins with Open.
- **A change that only uses up numbers** counts as nothing in the model and would be a step in the game. I know of no tool that makes one.

## What it would catch

An edit, an Undo or a drag that lands on another map. Escape or No that undoes something or loses Redo. A Yes to an old question. A stroke that changes nothing and costs you Redo. Undo that keeps 49 steps or 51. Two faults of these kinds were in the editor's code before, by [the summary on #161](https://github.com/TrainerX493/BDRPG/issues/161#issuecomment-7854428138): a canceled drag that undid an earlier edit, and an empty change that counted as one. The [package](../README.md) has 48 broken models. The law is proved false for each.

What it can't notice is a mistake in what the law leaves out, or one in the Rust code that no test comes to.
