import Base

# Reference model of deletion, queried one node or directed link at a time.
# Deleted is the selected ID. Each remaining stable ID has a distinct Kept key.
type Key is Data:
  Deleted{}
  Kept{id: Nat}

def node_after(key: Key, was_present: Bool) -> Bool:
  match key:
    case Deleted{}:
      False{}
    case Kept{id}:
      was_present

def link_after(source: Key, target: Key, was_present: Bool) -> Bool:
  match source target:
    case Deleted{} _:
      False{}
    case Kept{s} Deleted{}:
      False{}
    case Kept{s} Kept{t}:
      was_present

law deleted_node_absent:
  for present: Bool
  {node_after(Deleted{}, present) == False{} : Bool}

def deleted_node_absent(present):
  {==}

law unrelated_node_preserved:
  for id: Nat
  for present: Bool
  {node_after(Kept{id}, present) == present : Bool}

def unrelated_node_preserved(id, present):
  {==}

law outgoing_absent:
  for dst: Key
  for present: Bool
  {link_after(Deleted{}, dst, present) == False{} : Bool}

def outgoing_absent(dst, present):
  match dst:
    case Deleted{}:
      {==}
    case Kept{id}:
      {==}

law incoming_absent:
  for src: Key
  for present: Bool
  {link_after(src, Deleted{}, present) == False{} : Bool}

def incoming_absent(src, present):
  match src:
    case Deleted{}:
      {==}
    case Kept{id}:
      {==}

law unrelated_link_preserved:
  for src: Nat
  for dst: Nat
  for present: Bool
  {link_after(Kept{src}, Kept{dst}, present) == present : Bool}

def unrelated_link_preserved(src, dst, present):
  {==}
