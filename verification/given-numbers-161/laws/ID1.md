# ID1: a number is never given twice

**Signed by the owner on 2026-12-30** ([comment](https://github.com/TrainerX493/BDRPG/pull/403#issuecomment-8209624406)), for the Bend model. All three laws are proved, for every history. [The package](../README.md) has the proof and its checks.

## In plain words

Every floor, side (a wall, a door or an opening), portal, Custom Surface and anchor on a map has a number. Floor 18 is "Tile Space #18" in the editor. A portal, a painted Step and a painted Ramp go by the numbers of their two floors, and the project file uses the numbers too.

Take a new map and do whatever you like to it, for as long as you like: change it, undo, redo, save the project and open it again. This is always so:

1. **Two things never get the same number.** Not at the same time, and not one after the other. When something new comes onto the map, its number is one that nothing there ever had. Not something that you erased, not something that Undo took away, and not something from before you last opened the project.
2. **The next numbers always work.** The game has a next free number ready for each kind. New floors with that number and the ones after it all come onto the map, however many there are in one stroke, and everything that was there stays. The same goes for the other kinds.
3. **A thing never gets another number, and is never there twice.** As long as it is on the map, it has the number that it was made with. Moving or changing it, Undo, Redo and opening never give it another one, and never put a copy with the same number beside it. What you cut and paste comes back as new things, with new numbers. This doesn't say that nothing gets lost: an editor that loses a floor would still pass.

Two of them agree with decisions that are already in the repository. [ADR 0007](../../../docs/adr/0007-persistent-identity-retirement.md) decided that a used ID never comes back, not after a removal, Undo or opening the project again. That is the first law. The third agrees with the "Persistent Identity" of the same ADR, and with the owner's decision of 2026-12-22 on [#124](../../../docs/DESIGN-DECISIONS.md), by which a floor that moves keeps its ID.

Without the second, an editor that never adds anything would pass. Without the third, so would one that leaves a second wall with the same number behind when a floor moves, or one that numbers everything anew when you open the project.

Each kind counts for itself. Floor 1 and side 1 can both be there. Each map counts for itself too.

## The exact laws

From [statements.bend](../statements.bend), which has every word that they use, together with [subject.bend](../subject.bend), the model:

```python
law a_number_is_never_given_twice:
  for history: List<&2, M.Step>
  for kind: Nat
  for number: Nat
  for one: Nat
  for other: Nat
  for first: {was(history, kind, number, one) == True{} : Bool}
  for second: {was(history, kind, number, other) == True{} : Bool}
  {one == other : Nat}

law the_next_numbers_work:
  for history: List<&2, M.Step>
  for new: List<&2, New>
  for kind: Nat
  {M.on(M.run(M.Change{add(offered(history, new, kind))} <> history)) ==
    List.append(&2, M.Thing, M.on(M.run(history)), offered(history, new, kind)) : List<&2, M.Thing>}

law a_thing_keeps_its_number:
  for history: List<&2, M.Step>
  for kind: Nat
  for number: Nat
  for which: Nat
  {Nat.is_le(times(M.on(M.run(history)), kind, number, which), asked(history, kind, number, which)) == True{} : Bool}
```

- `history` is everything that was done to the map since it was new.
- `was(history, kind, number, one)` says that the thing `one` was on the map with this number, now or at any moment before. So the first law reads: if `one` had this number and `other` had it too, they are the same thing.
- `offered(history, new, kind)` is the list of new things of one kind, with the next free number and the ones after it. The second law reads: after a change that adds them, the map has what it had, and then these.
- `times(..., kind, number, which)` counts how often the thing `which` is on the map with this number, and `asked(history, kind, number, which)` how often a tool wanted to add it with this number. The third law reads: it is never there more often than a tool wanted it. A tool that makes a thing asks for it once, with one number. So the thing is there once at most, and never with another number.

The laws go by what the user did and what was on the map. None of them looks at the list of used numbers that the model keeps. The second only asks the model which number it offers next, as a tool asks the game.

The signature covers exactly these files:

| File | SHA-256 |
| --- | --- |
| `statements.bend` | `3a972da2cd9380dbb5ed4ab53616a6709012d29e5ad48292e962fc68333c9287` |
| `subject.bend` | `47a1556946b2ce2bfa7ffac19f0a356992bd40b277377110a2515883a8de932c` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What they cover

Every list of steps of any length. A step is a change, Undo, Redo, or saving the project and opening it again. A change is any list of new, changed and removed things, of any kind and with any numbers, also wrong ones. So a tool that is made later is covered too.

Also a project file that was made in some other way. The game opens only files in which no two things of a kind have the same number, and none has a higher one than the highest that the file says was used. That one can be higher than everything on the map. One change of a new map can make the same things with the same numbers and with the same next free ones, which [is proved too](../files.bend). The laws hold from there on.

## What they leave out

- **The Rust code.** This is about a Bend model. The normal tests compare the real code with the model on [36 generated histories](../README.md#the-model-and-the-real-code). That is a sample, not a proof.
- **What you didn't save.** If you close the project without saving, what you did since the last save is gone. The editor then gives those numbers out again. For the laws, those steps never happened.
- **Copies.** After Save As there are two projects. Each goes on for itself, so both can have a floor 18 that isn't the same.
- **That nothing gets lost, and that what you remove is gone.** The laws don't notice when a floor disappears as you move it, when Undo, Redo or opening leave something out, or when a removal takes too much or nothing. [MH1](../../map-work-161/laws/MH1.md) says that Undo and Redo bring back exactly what was there, but it leaves the numbers out.
- **That a refused change does nothing.** The third law also counts what a refused change wanted. An editor that does half of such a change would pass all three. [MH1](../../map-work-161/laws/MH1.md) says of its model that a refused change does nothing.
- **What a thing is like:** where a floor is, or which floors a portal joins.
- **New things together with something else.** In the second law a change adds new things of one kind and does nothing else. A paste can add floors, sides and portals together, and one stroke with Floor can add some floors and move others. A stroke with Floor, or a Fill of a pocket, also opens the walls between floors that are newly near, with Auto Wall on or off. With Auto Wall on, it also adds walls in the same change, and Erase, Cut, Delete and a Fill that erases can add some while they remove floors.
- **Other reasons for a refusal.** The second law speaks only of the numbers. The game still refuses a second floor in the same place.
- **A number that one change gives out and takes back itself.** It was never on the map. The game doesn't give it out again either, which [a test](../../../tests/edit_batches.rs) checks. No tool does this.
- **The numbers of the maps themselves,** and other programs that change the file.

## Where the model and the game differ

- **The mark on each thing.** In the model a thing has a mark that says which thing it is. Whoever makes it chooses the mark, and nothing changes it. The game has none. The mark is there so that the laws can tell one thing from another. They hold for every choice, so also when every new thing gets a mark of its own, and that is the case that counts. The model never goes by the mark when it allows or refuses a number.
- **The end of the numbers.** In the game the last number is 18,446,744,073,709,551,615. After it the editor refuses anything new of that kind and never starts again at 1. So there the second law ends. Nobody gets there by drawing, only with a file that was changed by hand.
- **What has no number,** such as the Start, the wall height, Auto Wall, and Steps and Ramps. In the model all of that can be one more thing with a kind of its own.
- **Files with wrong numbers.** The game refuses to open a file in which something has a higher number than the highest one that the file says was used. The model has no such files.
- **One erased floor** also takes its portals, its anchors and the sides that no other floor holds. In the model these are separate removals in the same change. The same goes for a removed Custom Surface, which takes its anchors, and for a `Move` to another cell, which drops the sides that no floor holds any more. No tool makes either of these two.
- **Two requests that no tool makes.** The game never takes number 0 for a Custom Surface or an anchor, and the model takes it once. Clearing a side where there is none does nothing in the game, and the model refuses it.
- **The used numbers.** The game keeps only the highest of each kind. The model has a list of all, but there too only the highest matters.

Undo goes back 50 steps in both, and in both a change that changes nothing is no step.

## What they would catch

After Undo, a new floor that gets the number of the one that you took back. The same after erasing, or after opening the project again. A stroke that gives two floors one number, or that gives a new floor the number of the one it erases. An Undo or an opening that counts the floors again from 1. In all of these, a portal or a painted Ramp could end up at the wrong floor. Also an editor whose next number is refused, or where a new thing takes the place of an old one. And one that gives a floor another number when you move it, undo or open the project, or that leaves a second wall with the same number behind.

There are [33 broken models](../README.md#broken-models) of these kinds. For each, one of the laws is proved false.

What they can't notice is a mistake in what they leave out, or one in the Rust code.
