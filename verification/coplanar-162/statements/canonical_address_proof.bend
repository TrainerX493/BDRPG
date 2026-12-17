import Base
import ./coplanar_canonical_law.bend as C
import ./coplanar_witnesses.bend as W

def wrong_world() -> C.RejectWrongAddress(W.replace_world(W.straight())):
  ({==}, ({==}, {==}))

def wrong_snapshot() -> C.RejectWrongAddress(W.replace_snapshot(W.straight())):
  ({==}, ({==}, {==}))

def wrong_map() -> C.RejectWrongAddress(W.replace_map(W.straight())):
  ({==}, ({==}, {==}))

def wrong_origin() -> C.RejectWrongAddress(W.replace_origin(W.straight())):
  ({==}, ({==}, {==}))

def wrong_destination() -> C.RejectWrongAddress(W.replace_destination(W.straight())):
  ({==}, ({==}, {==}))

def swapped_address() -> C.RejectWrongAddress(W.swap_address_order(W.straight())):
  ({==}, ({==}, {==}))

def reject_wrong_addresses() ->
    Pair(C.RejectWrongAddress(W.replace_world(W.straight())),
      Pair(C.RejectWrongAddress(W.replace_snapshot(W.straight())),
        Pair(C.RejectWrongAddress(W.replace_map(W.straight())),
          Pair(C.RejectWrongAddress(W.replace_origin(W.straight())),
            Pair(C.RejectWrongAddress(W.replace_destination(W.straight())),
                 C.RejectWrongAddress(W.swap_address_order(W.straight()))))))):
  (wrong_world(), (wrong_snapshot(), (wrong_map(),
    (wrong_origin(), (wrong_destination(), swapped_address())))))
