import Base

# Reference model of deletion, queried one node or directed link at a time.
# Key.Focus is the selected ID. Each remaining stable ID has a distinct Key.Other key.
type Key is Data:
  Key.Focus{}
  Key.Other{id: Nat}

def node_after(key: Key, was_present: Bool) -> Bool:
  match key:
    case Key.Focus{}:
      False{}
    case Key.Other{id}:
      was_present

def link_after(source: Key, target: Key, was_present: Bool) -> Bool:
  match source target:
    case Key.Focus{} _:
      False{}
    case Key.Other{s} Key.Focus{}:
      False{}
    case Key.Other{s} Key.Other{t}:
      was_present

law deleted_node_absent:
  for present: Bool
  {node_after(Key.Focus{}, present) == False{} : Bool}

def deleted_node_absent(present):
  {==}

law unrelated_node_preserved:
  for id: Nat
  for present: Bool
  {node_after(Key.Other{id}, present) == present : Bool}

def unrelated_node_preserved(id, present):
  {==}

law outgoing_absent:
  for dst: Key
  for present: Bool
  {link_after(Key.Focus{}, dst, present) == False{} : Bool}

def outgoing_absent(dst, present):
  match dst:
    case Key.Focus{}:
      {==}
    case Key.Other{id}:
      {==}

law incoming_absent:
  for src: Key
  for present: Bool
  {link_after(src, Key.Focus{}, present) == False{} : Bool}

def incoming_absent(src, present):
  match src:
    case Key.Focus{}:
      {==}
    case Key.Other{id}:
      {==}

law unrelated_link_preserved:
  for src: Nat
  for dst: Nat
  for present: Bool
  {link_after(Key.Other{src}, Key.Other{dst}, present) == present : Bool}

def unrelated_link_preserved(src, dst, present):
  {==}
