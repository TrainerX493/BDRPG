"""Wire types for a pure mathematical journal. No native input or storage API."""

# Use immutable tuples throughout. Lists appear as tuple[T, ...]; alternatives
# are tagged tuples, including singletons such as ("Undo",). Nothing here
# implements observation, validity, lookup, allocation or transition semantics.
from typing import TypeAlias

Cell: TypeAlias = tuple[int, int, int]
Tile: TypeAlias = tuple[int, int, int, int]
SeedMap: TypeAlias = tuple[int, int, tuple[Tile, ...]]
Seed: TypeAlias = tuple[int, tuple[SeedMap, ...]]
Fact: TypeAlias = tuple  # See journal.md: tag then arguments in the order shown.
Shown: TypeAlias = tuple[int, int, int, int, Fact]  # Carries Show tag too.
Pending: TypeAlias = tuple[int, int, Shown, int, int, tuple[Cell, ...]]
Snapshot: TypeAlias = tuple[int, tuple[Tile, ...]]
MapState: TypeAlias = tuple[int, int, Snapshot, tuple[Snapshot, ...], tuple[Snapshot, ...], bool]
State: TypeAlias = tuple[int, int, Shown | None, Pending | None, int, tuple[MapState, ...]]
Command: TypeAlias = tuple   # ("Stage", P), ("Attempt", P), ("Cancel", P),
# ("Switch", old, new), ("Resize", old, new), ("Paint", map, r, (tile,...)),
# ("Travel", map, "Undo"|"Redo", old, new).
Outcome: TypeAlias = tuple   # ("Same",), ("Shown",), ("Changed",), ("Cancelled",),
# ("Staged",), ("Refused", reason) or ("Refused", "Exhausted", cell).
Receipt: TypeAlias = tuple[int, Fact, tuple[Command, ...], Outcome, State]
Report: TypeAlias = tuple[State, tuple[Receipt, ...]] | tuple[str]  # or ("BadSeed",)

# Every seed component is an ordinary signed int before validation. Facts are
# well-typed: tag and arity known, naturals including 0 except signed Show
# origin and level; 1 <= q <= 160, w = 1 or 2. No coercions. A reference can
# name any ordinal, including a future one. No external effects.
