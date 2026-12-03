import Base

# Reference model of deletion, queried one node or directed link at a time.
# Focus is the selected ID. Each remaining stable ID has a distinct Other key.
type Key is Data:
  Focus{}
  Other{id: Nat}

def node_after(key: Key, was_present: Bool) -> Bool:
  match key:
    case Focus{}:
      False{}
    case Other{id}:
      was_present

def link_after(source: Key, target: Key, was_present: Bool) -> Bool:
  match source target:
    case Focus{} _:
      False{}
    case Other{s} Focus{}:
      False{}
    case Other{s} Other{t}:
      was_present

law deleted_node_absent:
  for present: Bool
  {node_after(Focus{}, present) == False{} : Bool}

def deleted_node_absent(present):
  {==}

law unrelated_node_preserved:
  for id: Nat
  for present: Bool
  {node_after(Other{id}, present) == present : Bool}

def unrelated_node_preserved(id, present):
  {==}

law outgoing_absent:
  for dst: Key
  for present: Bool
  {link_after(Focus{}, dst, present) == False{} : Bool}

def outgoing_absent(dst, present):
  match dst:
    case Focus{}:
      {==}
    case Other{id}:
      {==}

law incoming_absent:
  for src: Key
  for present: Bool
  {link_after(src, Focus{}, present) == False{} : Bool}

def incoming_absent(src, present):
  match src:
    case Focus{}:
      {==}
    case Other{id}:
      {==}

law unrelated_link_preserved:
  for src: Nat
  for dst: Nat
  for present: Bool
  {link_after(Other{src}, Other{dst}, present) == present : Bool}

def unrelated_link_preserved(src, dst, present):
  {==}
