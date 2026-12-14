"""Candidate burst planner for the unsigned, additive Floor model."""

from records import (
    Cell, Command, Fact, MapState, Outcome, Pending, Receipt, Report, Seed,
    SeedMap, Shown, State, Tile,
)

_MAX_ID = (1 << 64) - 1


def _i32(n: int) -> bool:
    return -(1 << 31) <= n < (1 << 31)


def _open_maps(registry: tuple[SeedMap, ...]) -> list[MapState] | None:
    maps: list[MapState] = []
    seen: set[int] = set()
    for key, hi, tiles in registry:
        if key in seen or not 1 <= key <= _MAX_ID or not 0 <= hi <= _MAX_ID:
            return None
        seen.add(key)
        ordered = tuple(sorted(tiles))
        previous = 0
        cells: set[Cell] = set()
        for ident, x, z, level in ordered:
            if not previous < ident <= hi or (x, z, level) in cells:
                return None
            if not (_i32(x) and _i32(z) and -(1 << 15) <= level < (1 << 15)):
                return None
            previous = ident
            cells.add((x, z, level))
        maps.append((key, hi, (0, ordered), (), (), False))
    return maps


class _Planner:
    def __init__(self, active: int, maps: list[MapState]):
        self.active = active
        self.maps = maps
        self.brush = 1
        self.shown: Shown | None = None
        self.pending: Pending | None = None
        self.last_revision = 0

    def state(self) -> State:
        key = self.maps[self.active][0]
        return key, self.brush, self.shown, self.pending, self.last_revision, tuple(self.maps)

    def cancel(self, commands: list[Command]) -> None:
        if self.pending is not None:
            commands.append(("Cancel", self.pending))
            self.pending = None

    def propose(self, i: int, fact: Fact, commands: list[Command]) -> Outcome:
        _, actor, epoch, u, v = fact
        shown = self.shown
        if shown is None or shown[0] != epoch:
            return "Refused", "Stale"
        if self.pending is not None:
            return "Refused", "Busy"
        _, _, _, brush, display = shown
        _, x0, z0, level, pitch, width, height, _, _ = display
        if u >= width or v >= height:
            return "Refused", "Outside"
        if pitch < 2 or not -12 <= level <= 12:
            return "Refused", "ReadOnly"
        x, z = x0 + u // pitch, z0 + v // pitch
        if not (_i32(x) and _i32(z)):
            return "Refused", "Outside"
        cells = tuple(
            (x + dx, z + dz, level)
            for dz in range(brush)
            for dx in range(brush)
            if _i32(x + dx) and _i32(z + dz)
        )
        self.pending = actor, i, shown, u, v, cells
        commands.append(("Stage", self.pending))
        return ("Staged",)

    def settle(self, proposal: Pending, commands: list[Command]) -> Outcome:
        self.pending = None
        commands.append(("Attempt", proposal))
        key, hi, now, past, _, _ = self.maps[self.active]
        targets = proposal[-1]
        free = set(targets)
        free.difference_update(tile[1:] for tile in now[1])
        if not free:
            return ("Same",)
        additions: list[Tile] = []
        for cell in targets:
            if cell in free:
                if hi == _MAX_ID:
                    return "Refused", "Exhausted", cell
                hi += 1
                additions.append((hi, *cell))
        self.last_revision += 1
        batch = tuple(additions)
        commands.append(("Paint", key, self.last_revision, batch))
        updated = self.last_revision, now[1] + batch
        self.maps[self.active] = key, hi, updated, (now,) + past[:49], (), True
        self.shown = None
        return ("Changed",)

    def travel(self, direction: str, commands: list[Command]) -> Outcome:
        key, hi, now, past, future, dirty = self.maps[self.active]
        if direction == "Undo":
            if not past:
                return "Refused", "Empty"
            next_map, past, future = past[0], past[1:], (now,) + future
        else:
            if not future:
                return "Refused", "Empty"
            next_map, past, future = future[0], (now,) + past, future[1:]
        commands.append(("Travel", key, direction, now[0], next_map[0]))
        # Every edit raises hi permanently, so even returning to revision zero stays dirty.
        self.maps[self.active] = key, hi, next_map, past, future, dirty
        self.shown = None
        return ("Changed",)

    def apply(self, i: int, fact: Fact, commands: list[Command]) -> Outcome:
        key, _, now, _, _, _ = self.maps[self.active]
        match fact:
            case ("Show", *_):
                self.shown = i, key, now[0], self.brush, fact
                return ("Shown",)
            case ("Tab", epoch, slot):
                if self.shown is None or self.shown[0] != epoch:
                    return "Refused", "Stale"
                offset, count = self.shown[4][-2:]
                index = offset + slot
                if slot >= count or index >= len(self.maps):
                    return "Refused", "Outside"
                if index == self.active:
                    return ("Same",)
                self.cancel(commands)
                commands.append(("Switch", key, self.maps[index][0]))
                self.active = index
            case ("Brush", width):
                if width == self.brush:
                    return ("Same",)
                self.cancel(commands)
                commands.append(("Resize", self.brush, width))
                self.brush = width
            case ("Propose", *_):
                return self.propose(i, fact, commands)
            case ("Settle" | "Revoke", actor, ordinal):
                if self.pending is None:
                    return "Refused", "Missing"
                if self.pending[:2] != (actor, ordinal):
                    return "Refused", "Foreign"
                if fact[0] == "Settle":
                    return self.settle(self.pending, commands)
                self.cancel(commands)
                return ("Cancelled",)
            case ("Undo" | "Redo",):
                if self.pending is None:
                    return self.travel(fact[0], commands)
                self.cancel(commands)
                return ("Cancelled",)
            case _:
                raise ValueError("Unknown fact")
        self.shown = None
        return ("Changed",)


def plan(seed: Seed, bursts: tuple[tuple[Fact, ...], ...]) -> Report:
    active, registry = seed
    if not 0 <= active < len(registry):
        return ("BadSeed",)
    maps = _open_maps(registry)
    if maps is None:
        return ("BadSeed",)
    planner = _Planner(active, maps)
    initial = planner.state()
    receipts: list[Receipt] = []
    for burst in bursts:
        for fact in burst:
            i = len(receipts) + 1
            commands: list[Command] = []
            outcome = planner.apply(i, fact, commands)
            receipts.append((i, fact, tuple(commands), outcome, planner.state()))
    return initial, tuple(receipts)
