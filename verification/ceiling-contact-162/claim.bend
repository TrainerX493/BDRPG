import Base
import ./contact.bend as M

def actor() -> M.Body:
  M.Body{0n, 2n}

def roof(bottom: Nat) -> List<&2, M.Solid>:
  [M.Solid{7n, M.Point{6n, bottom, 1n}, 1n, 1n, 1n}]

def beneath_roof() -> M.Query:
  M.Stand{M.Point{7n, 2n, 2n}}

def along_x() -> M.Query:
  M.Route{M.Point{2n, 2n, 2n}, [M.X{9n}]}

def stand_touch_clear() -> Type:
  {M.first(actor(), roof(5n), beneath_roof()) == M.Clear{} : M.Answer}

def stand_overlap_blocked() -> Type:
  {M.first(actor(), roof(4n), beneath_roof()) == M.Blocked{0n, 0n, 0n, 7n} : M.Answer}

def sweep_touch_clear() -> Type:
  {M.first(actor(), roof(5n), along_x()) == M.Clear{} : M.Answer}

def sweep_overlap_blocked() -> Type:
  {M.first(actor(), roof(4n), along_x()) == M.Blocked{0n, 3n, 0n, 7n} : M.Answer}
