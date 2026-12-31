# NL1: nothing gets lost

**Not signed yet.** These are four laws about a Bend model of what the map editor does to one map. All four are proved, for every map and every history. [The package](../README.md) has the proof and its checks.

## In plain words

You draw a map: floors, walls, doors, openings, painted Steps and Ramps, and the Start. It can also have portals, which come with the file or a Paste. What is there stays as it is until you take it away or change it yourself. Take any map and do whatever you like to it, for as long as you like. This is always so:

1. **Nothing else goes.** Of the tools, only Erase, Delete, Cut and a Fill on a floor take anything away. They take what you picked, and what needs something that isn't there any more. Everything else is still there: with the same number, in the same place, and the same in every other way. All the other tools take nothing away. They change only what you used them on and what goes along with it ([the whole list](#what-the-other-tools-may-change)).
2. **What you pick is gone.** When you erase floors, or delete walls, doors or openings, they are really gone. They aren't moved somewhere else, and nothing new comes in their place. The game does this only at heights from −1.2 to 1.2. It refuses to erase anything higher or lower.
3. **Everything has what it needs, and a place of its own.** A wall never stands without a floor beside it. A portal never leads to a floor that is gone. Two floors are never in the same place, and neither are two sides (a side is a wall, a door or an opening).
4. **It all comes back.** Undo brings back exactly what was there before your last change, up to 50 changes back. Redo brings back exactly what Undo took away. When you save the project and open it again, everything is there, and there's nothing to undo.

Without the second, an editor whose Erase does nothing would pass, and so would one whose Erase only moves the floor away. Without the third, so would one that leaves a wall in the air when its floor goes. Without the fourth, Undo could forget your doors.

**These four need [ID1](../../given-numbers-161/laws/ID1.md) beside them,** "a number is never given twice", which is signed. They know a thing by its number. By themselves they would let an editor pass that gives a new floor a number that another floor has, and later makes one floor of the two.

### What needs what

| On the map | Needs | So |
| --- | --- | --- |
| A floor, a Custom Surface, a setting | nothing | it never goes just because something else goes |
| A wall, a door, an opening | a floor beside it, at its height | between two floors it stays when you erase one of them, and goes with the last one |
| A portal | both of its floors | it goes with either one |
| A painted Step or Ramp | both of its floors | it goes with either one, also when you keep the other |
| The Start | its floor | it goes with it |
| An anchor on a floor, an older ramp request | its floor | it goes with it |

An older ramp request is a mark on a floor, "a ramp up from here". Older project files have them. The only tool that still makes one is a Paste, when the copied floor had it.

This is what the repository's decisions say: [ADR 0004](../../../docs/adr/0004-canonical-shared-boundaries.md) for walls, doors and openings, [the data model](../../../docs/DATA-MODEL.md) for portals, Steps, Ramps, the Start and anchors. Only for the older ramp request no document says it.

### What the other tools may change

- **Floor** may bring a floor in a cell that you painted to the height that you paint at, when it was at most 0.70 away. It stays the same floor, with its number, portals, Start and anchors ([#124](../../../docs/DESIGN-DECISIONS.md)). A side stays where it is if a floor is still beside it there. If not, it goes along to the new height. And the connections of a painted floor may get the Steps or Ramps that you chose, also towards a floor that you didn't paint ([#326](https://github.com/TrainerX493/BDRPG/issues/326)).
- **A Fill that adds floors** moves none. It may change Steps and Ramps in the same way.
- **Wall, Door and Clear** may turn a side on a line that you drew into what you drew. It keeps its number.
- **Finish only and Smooth uphill** may change the Steps and Ramps of the connections that you picked.
- **Set start here** may move the Start to another floor that you picked. It then faces North. Setting where the Start faces only turns it.
- **The wall height and Auto Wall** change only that one setting.
- **Paste** changes nothing that was there.

## The exact laws

From [statements.bend](../statements.bend), which has every word that they use, together with [subject.bend](../subject.bend), the model:

```python
law nothing_else_goes:
  for start: M.Version
  for history: List<&2, M.Step>
  for request: M.Request
  for thing: M.Thing
  for was: {there(now(start, history), thing) == True{} : Bool}
  {safe(request, after(start, history, request), thing) == True{} : Bool}

law what_you_pick_is_gone:
  for start: M.Version
  for history: List<&2, M.Step>
  for floors: List<&2, M.Place>
  for sides: List<&2, M.Line>
  for thing: M.Thing
  for left: {there(after(start, history, M.Erase{floors, sides}), thing) == True{} : Bool}
  {Bool.and(there(now(start, history), thing), Bool.not(picked(floors, sides, thing))) == True{} : Bool}

law everything_has_its_place:
  for start: M.Version
  for history: List<&2, M.Step>
  for opened: {in_order(M.things(start)) == True{} : Bool}
  {in_order(now(start, history)) == True{} : Bool}

law it_all_comes_back:
  for start: M.Version
  for history: List<&2, M.Step>
  {now(start, history) == here(trail(start, history)) : List<&2, M.Thing>}
```

- `start` is the map as the project file has it, and `history` is everything that was done to it since. `now` is what is on the map then, and `after` what is on it after one more request.
- `there(things, thing)` says that exactly this thing is there: with this number, in this place, and the same in everything.
- `safe` is what the first law allows. When the request is to erase: the thing is still there, or you picked it, or what it needs isn't there any more. For every other request: it's still there, or it's there as `changed` says, and that is the list above.
- `picked` says that a floor is at a place that the user wants erased, or that a side is on such a line. So the second law reads: what is there after erasing was there before, and you didn't pick it.
- `in_order` says that nothing lacks what it needs, that no two floors are in one place, and that no two sides are on one line.
- `trail` goes through the history and works out what each Undo and each Redo has to bring back, only from what was on the map before and after each change.

The laws go by what the user asked for and by what is on the map. None of them looks at what the model keeps for Undo and Redo.

A signature would cover exactly these files:

| File | SHA-256 |
| --- | --- |
| `statements.bend` | `219c0ee3ecf79de0f327f5dc2ded8dd7c10a4858c06d0926f3a919d7f1c2a17a` |
| `subject.bend` | `3b87a07f50454a24b0ebbbea011494a44216155153d5af81958b1abedb275e7d` |
| Bend 2.0.41 `base.bend` | `bf00428ba6320fc92de5db11d2c2efd59ebbea8716b0ff8406b19e6f0a97676a` |

The checker itself, `bend` and `bendtt.lean`, is pinned in the [toolchain lock](../../toolchains/bend-2.0.41/README.md).

## What they cover

Every map, with floors at any height, also on top of each other, and every list of steps of any length. A step is a request to a tool, Undo, Redo, or saving the project and opening it again. A request can have any places, lines and floors in it, also ones where nothing is and floors that aren't there.

The third law starts from a map that is in order. The game opens no others, and a new map is in order too. The other three hold for every map.

## What they leave out

- **The Rust code.** This is about a Bend model. [A test](../README.md#the-model-and-the-real-code) compares it with the real editor code on 16 generated histories, and names what isn't in them. That is a sample, not a proof.
- **That a tool does everything you asked for.** Only erasing has to work. An editor in which Floor or Wall does nothing would pass, and so would a Paste that leaves the walls out.
- **Something new that you didn't ask for,** when you draw, paste or change a setting. An editor that puts one more floor in a free place would pass, and so would one that puts a second Start beside the first. The game has room for only one Start on a map, one Step or Ramp on a connection, and one value for each setting.
- **Which cells and sides a brush, a Fill or a selection covers,** and which two floors a connection joins. The laws take them as given. An Erase brush that reaches one cell too far would pass, and so would a Fill that goes on behind a painted wall.
- **When a tool has to refuse.** When two floors that can be edited are in one cell, both at most 0.70 from the height that you paint at, and none is at that height itself, the game refuses the stroke. An editor that takes one of them would pass, and so would one that moves some of the floors and refuses the rest. The same goes for setting Steps or Ramps where the game skips the connection, because the floors are too far apart. That a refused change does nothing is in [MH1](../../map-work-161/laws/MH1.md).
- **What a copy holds.** If Cut took a door and the copy didn't have it, the laws wouldn't notice. Neither would they notice a copy that is turned the wrong way.
- **The question before Delete and Cut.** The laws say what goes, not that the editor tells you first. Today the question never names a painted Step or Ramp to a floor that you keep.
- **The walls that Auto Wall adds.** They aren't on the map. The game works them out each time from what you drew, so they come and go as you draw.
- **That new things get new numbers,** and that nothing is there twice with the same number. [ID1](../../given-numbers-161/laws/ID1.md) has that, [as said above](#in-plain-words). An editor that gives a new floor the number of an old one would pass here. A portal could then lead to the wrong floor.
- **Other maps of the project,** and adding, renaming and deleting maps. A deleted map doesn't come back with Undo. That a change leaves the other maps alone is in [MH1](../../map-work-161/laws/MH1.md).
- **Drags, Escape, and which key or click does what.** [MH1](../../map-work-161/laws/MH1.md) has the drags.
- **What you didn't save** when you close the project, Save As, and other programs that change the file.

## Where the model and the game differ

- **Floors that can't be edited.** No tool changes a floor above 1.2 or below −1.2. Delete and Cut refuse a selection with one in it, so there what you pick stays. Such floors also don't count when the game looks for a near one. The model has no such limit. So it refuses a stroke over one of them and another near floor, where the game moves the other one.
- **Where the grid starts and ends.** In the model cells and heights count from 0 up, without an end. In the game they also go below 0, and they end far out. Any map of the game fits into the model when you start counting far enough out.
- **The end of the numbers.** In the game the last number is 18,446,744,073,709,551,615. After it the editor adds nothing new of that kind. The model has no last number.
- **A very large Fill.** The game refuses a Fill that would add more than 1,000,000 floors. The model takes any number.
- **Heights of walls.** The game refuses a wall height that the doors don't fit under, and one that is too large. The model takes any.
- **Older ramp requests in a copy.** In the game a pasted floor also gets the request of the floor that was copied. In the model it doesn't. Either way it's something new, on a new floor.
- **Connections.** In the game a Step or a Ramp is always between two floors in cells side by side. The model takes any two floors for Finish only and Smooth uphill.
- **Custom Surfaces and their anchors.** No tool makes, changes or removes them. In the game an anchor on a Custom Surface goes when the Surface goes. The model has no request that removes one. It has one request for all settings, and that one could also change a Surface.
- **Requests that no tool makes.** The code can also move a floor to another cell, take one portal, one anchor or the Start away, and add a portal by itself, a Custom Surface or an anchor. The model has none of these. The code also has a brush that takes sides away, but no button for it. In the model that is an Erase with only sides.
- **Files that aren't in order,** such as one with a door where no floor is. The game doesn't open them. The model does, and the first, second and fourth law hold there too. But there the first lets every Erase take a door that never had a floor.

In both, Undo goes back 50 steps, a change leaves nothing to redo, and a change that changes nothing is no step.

## What they would catch

An Erase that takes the floor beside, above or below too, or a door that still has a floor beside it. An Erase that does nothing, that only moves the floor away, or that leaves the walls or the portals of the floor behind. A floor that loses its wall, door, portal, Ramp, Start or anchor when you paint it at another height, or that gets another number then. Two floors in one place after that. A Floor stroke that turns all Ramps on the map into Steps. A Paste that replaces the floor or the door that is in its way. A Wall drawn beside a door that changes the door. An Undo, a Redo or an opening that leaves something out. A setting that changes another one.

There are [44 broken models](../README.md#broken-models) of these kinds. For each, one of the laws is proved false.

What they can't notice is a mistake in what they leave out, or one in the Rust code.
