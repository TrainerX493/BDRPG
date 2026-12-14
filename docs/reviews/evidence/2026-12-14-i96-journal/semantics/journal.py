"""An unsigned, finite-prefix specification for additive Floor proposals."""

from records import (
    Command, Fact, MapState, Outcome, Pending, Receipt, Report, Seed, SeedMap,
    Shown, Snapshot, State,
)

_MAX_ID = 2**64 - 1
_EDGE = 2**31

type Line = tuple[tuple[Snapshot, ...], int]
type Decision = tuple[tuple[Command, ...], Outcome]
type Entry = tuple[int, Fact, tuple[Command, ...], Outcome]


def _valid_map(document: SeedMap) -> bool:
    name, mark, tiles = document
    return (
        1 <= name <= _MAX_ID and 0 <= mark <= _MAX_ID
        and all(
            1 <= n <= mark and -_EDGE <= x < _EDGE and -_EDGE <= z < _EDGE
            and -(2**15) <= level < 2**15
            for n, x, z, level in tiles
        )
        and len(frozenset(t[0] for t in tiles)) == len(tiles)
        and len(frozenset(t[1:] for t in tiles)) == len(tiles)
    )


def _coordinate(origin: int, pitch: int, slot: int) -> int | None:
    # Bisect representable coordinates, independent of display extent or origin.
    lo, hi = -_EDGE, _EDGE
    while lo < hi:
        mid = (lo + hi) // 2
        left = (mid - origin) * pitch
        if slot < left:
            hi = mid
        elif slot >= left + pitch:
            lo = mid + 1
        else:
            return mid
    return None


def _stage(i: int, fact: Fact, shown: Shown) -> Decision:
    _, actor, _, u, v = fact
    _, _, _, width, display = shown
    _, x0, z0, level, pitch, w, h, _, _ = display
    if u >= w or v >= h:
        return (), ("Refused", "Outside")
    if pitch < 2 or not -12 <= level <= 12:
        return (), ("Refused", "ReadOnly")
    x = _coordinate(x0, pitch, u)
    z = _coordinate(z0, pitch, v)
    if x is None or z is None:
        return (), ("Refused", "Outside")
    cells = tuple(
        (a, b, level)
        for b in range(z, min(z + width, _EDGE))
        for a in range(x, min(x + width, _EDGE))
    )
    proposal: Pending = actor, i, shown, u, v, cells
    return (("Stage", proposal),), ("Staged",)


def _settle(proposal: Pending, document: MapState, last: int) -> Decision:
    name, mark, (_, tiles), _, _, _ = document
    attempt = (("Attempt", proposal),)
    free = frozenset(proposal[-1]).difference(t[1:] for t in tiles)
    if not free:
        return attempt, ("Same",)
    ranked = sorted(free, key=lambda c: (c[1], c[0]))
    capacity = _MAX_ID - mark
    if len(ranked) > capacity:
        return attempt, ("Refused", "Exhausted", ranked[capacity])
    additions = tuple((mark + j, *cell) for j, cell in enumerate(ranked, 1))
    return attempt + (("Paint", name, last + 1, additions),), ("Changed",)


def _choose(change: Command, pending: Pending | None) -> Decision:
    if change[1] == change[2]:
        return (), ("Same",)
    before = () if pending is None else (("Cancel", pending),)
    return before + (change,), ("Changed",)


def _decide(i: int, fact: Fact, state: State, lines: tuple[Line, ...]) -> Decision:
    active, width, shown, pending, last, maps = state
    kind = fact[0]
    if kind == "Show":
        return (), ("Shown",)
    if kind == "Brush":
        return _choose(("Resize", width, fact[1]), pending)
    if kind in ("Tab", "Propose"):
        epoch = fact[1] if kind == "Tab" else fact[2]
        if shown is None or shown[0] != epoch:
            return (), ("Refused", "Stale")
        if kind == "Propose":
            if pending is not None:
                return (), ("Refused", "Busy")
            return _stage(i, fact, shown)
        offset, count = shown[-1][-2:]
        strip = tuple(m[0] for j, m in enumerate(maps) if offset <= j < offset + count)
        k = fact[2]
        if k >= len(strip):
            return (), ("Refused", "Outside")
        return _choose(("Switch", active, strip[k]), pending)
    if kind in ("Settle", "Revoke"):
        if pending is None:
            return (), ("Refused", "Missing")
        if fact[1:] != pending[:2]:
            return (), ("Refused", "Foreign")
        if kind == "Settle":
            owner = pending[2][1]
            return _settle(pending, next(m for m in maps if m[0] == owner), last)
    if pending is not None:
        return (("Cancel", pending),), ("Cancelled",)
    history, cursor = next(line for m, line in zip(maps, lines) if m[0] == active)
    dest = cursor + {"Undo": -1, "Redo": 1}[kind]
    if not 0 <= dest < len(history):
        return (), ("Refused", "Empty")
    travel = "Travel", active, kind, history[cursor][0], history[dest][0]
    return (travel,), ("Changed",)


def _revise(line: Line, command: Command) -> Line:
    history, cursor = line
    if command[0] == "Travel":
        return history, next(j for j, s in enumerate(history) if s[0] == command[4])
    # New IDs exceed all live IDs, even after abandoning a branch.
    snapshot = command[2], history[cursor][1] + command[3]
    kept = (history[:cursor + 1] + (snapshot,))[-51:]
    return kept, len(kept) - 1


def _document(seed: SeedMap, line: Line, paints: tuple[Command, ...]) -> MapState:
    name, base, tiles = seed
    mark = base + sum(len(c[3]) for c in paints if c[1] == name)
    history, j = line
    dirty = (history[j][1], mark) != (tiles, base)
    return name, mark, history[j], history[:j][::-1], history[j + 1:], dirty


def _observe(seed: Seed, lines: tuple[Line, ...], prefix: tuple[Receipt | Entry, ...]) -> State:
    tab, registry = seed
    commands = tuple(c for row in prefix for c in row[2])
    paints = tuple(c for c in commands if c[0] == "Paint")
    maps = tuple(_document(m, line, paints) for m, line in zip(registry, lines))
    active = next((c[2] for c in reversed(commands) if c[0] == "Switch"), registry[tab][0])
    width = next((c[2] for c in reversed(commands) if c[0] == "Resize"), 1)

    # Only a change invalidates a publication. None of its context can change otherwise.
    shown = None
    for i, fact, _, outcome, *_ in reversed(prefix):
        if outcome == ("Changed",):
            break
        if fact[0] == "Show":
            revision = next(m[2][0] for m in maps if m[0] == active)
            shown = i, active, revision, width, fact
            break

    pending = None
    for command in reversed(commands):
        if command[0] in ("Attempt", "Cancel"):
            break
        if command[0] == "Stage":
            pending = command[1]
            break
    return active, width, shown, pending, len(paints), maps


def journal(seed: Seed, facts: tuple[Fact, ...]) -> Report:
    tab, registry = seed
    if not 0 <= tab < len(registry) or not all(map(_valid_map, registry)):
        return ("BadSeed",)
    if len(frozenset(m[0] for m in registry)) != len(registry):
        return ("BadSeed",)
    registry = tuple((name, mark, tuple(sorted(tiles))) for name, mark, tiles in registry)
    lines: tuple[Line, ...] = tuple((((0, tiles),), 0) for _, _, tiles in registry)
    receipts: tuple[Receipt, ...] = ()
    initial = state = _observe((tab, registry), lines, ())
    for i, fact in enumerate(facts, 1):
        commands, outcome = _decide(i, fact, state, lines)
        for c in commands:
            if c[0] in ("Paint", "Travel"):
                lines = tuple(
                    _revise(line, c) if m[0] == c[1] else line
                    for m, line in zip(registry, lines)
                )
        entry: Entry = i, fact, commands, outcome
        state = _observe((tab, registry), lines, receipts + (entry,))
        receipts += ((*entry, state),)
    return initial, receipts
