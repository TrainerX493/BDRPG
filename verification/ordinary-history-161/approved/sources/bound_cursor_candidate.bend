import Base

# Private declaration candidate: already bound one-step effects, not admission or proof.
# Both lists are stored next-first. Frame identity and display label are distinct.
type CursorFrame is Data:
  HeightFrame{frame_id: Nat, label: Nat, millimeters: U32}

type CursorMap is Data:
  MapCursor{key: Nat, door_mm: U32, past: List<&2, CursorFrame>,
    current: CursorFrame, future: List<&2, CursorFrame>}

type BoundCursorView is Data:
  CursorView{target: CursorMap, peers: List<&2, CursorMap>}

type BoundCursorAction is Data:
  BoundHeight{millimeters: U32, frame_id: Nat, label: Nat}
  BoundUndo{}
  BoundRedo{}

type CursorStatus is Data:
  HeightChanged{}
  SameHeight{}
  InvalidHeight{}
  UndoMoved{}
  RedoMoved{}
  NoUndoEntry{}
  NoRedoEntry{}

type MapCursorReadback is Data:
  MapReadback{cursor: CursorMap, can_undo: Bool, can_redo: Bool}

type TargetEffect is Data:
  TargetReply{status: CursorStatus, target: MapCursorReadback}

type CursorReceipt is Data:
  CursorReceipt{effect: TargetEffect, peers: List<&2, MapCursorReadback>}

def height_v1(door: U32, +h: U32) -> Bool:
  Bool.and(U32.is_lt(door, h), U32.is_le(h, 100000))

def frame_height(frame: CursorFrame) -> U32:
  HeightFrame{_, _, h} = frame
  h

def heights_v1(+door: U32, frames: List<&2, CursorFrame>) -> Bool:
  match frames:
    case Nil{}:
      True{}
    case Con{f, rest}:
      Bool.and(height_v1(door, frame_height(f)), heights_v1(door, rest))

def token_used(+id: Nat, +label: Nat, frames: List<&2, CursorFrame>) -> Bool:
  match frames:
    case Nil{}:
      False{}
    case Con{HeightFrame{old_id, old_label, _}, rest}:
      Bool.or(Bool.or(Nat.is_eq(id, old_id), Nat.is_eq(label, old_label)),
        token_used(id, label, rest))

def distinct_tokens(frames: List<&2, CursorFrame>) -> Bool:
  match frames:
    case Nil{}:
      True{}
    case Con{HeightFrame{id, label, _}, +rest}:
      Bool.and(Bool.not(token_used(id, label, rest)), distinct_tokens(rest))

# Reachable bound: truncating a changed edit's past and clearing its future maintains it;
# Undo/Redo only move frames, so no separate Redo-trimming rule is used.
def cursor_admitted(m: CursorMap) -> Bool:
  match m:
    case MapCursor{_, +door, +past, f, +future}:
      +all = {List.append(&2, CursorFrame, past, f <> future) : List<&2, CursorFrame>}
      used = Nat.add(List.length(&2, CursorFrame, past), List.length(&2, CursorFrame, future))
      Bool.and(U32.is_lt(0, door),
        Bool.and(Nat.is_lt(used, 51n),
          Bool.and(heights_v1(door, all), distinct_tokens(all))))

def map_key(m: CursorMap) -> Nat:
  MapCursor{k, _, _, _, _} = m
  k

def key_present(+key: Nat, maps: List<&2, CursorMap>) -> Bool:
  match maps:
    case Nil{}:
      False{}
    case Con{m, rest}:
      Bool.or(Nat.is_eq(key, map_key(m)), key_present(key, rest))

def peers_admitted(maps: List<&2, CursorMap>) -> Bool:
  match maps:
    case Nil{}:
      True{}
    case Con{+m, +rest}:
      Bool.and(cursor_admitted(m),
        Bool.and(Bool.not(key_present(map_key(m), rest)), peers_admitted(rest)))

def admitted_view(view: BoundCursorView) -> Bool:
  match view:
    case CursorView{+m, +peers}:
      Bool.and(cursor_admitted(m),
        Bool.and(Bool.not(key_present(map_key(m), peers)), peers_admitted(peers)))

def bound_map(view: BoundCursorView) -> CursorMap:
  CursorView{m, _} = view
  m

def fresh_tokens_if_changed(changed: Bool, new_id: Nat, new_label: Nat,
    past: List<&2, CursorFrame>, f: CursorFrame, future: List<&2, CursorFrame>) -> Bool:
  match changed:
    case False{}:
      True{}
    case True{}:
      Bool.not(token_used(new_id, new_label, List.append(&2, CursorFrame, past, f <> future)))

# Only a changed, numerically valid Apply needs new tokens.
# Fresh relative to represented frames, not every abandoned revision of a session.
def supplied_tokens_admitted(m: CursorMap, op: BoundCursorAction) -> Bool:
  match m op:
    case MapCursor{_, door, past, HeightFrame{id, label, +h}, future} BoundHeight{+new_h, new_id, new_label}:
      f = {HeightFrame{id, label, h} : CursorFrame}
      fresh_tokens_if_changed(Bool.and(height_v1(door, new_h), U32.is_ne(h, new_h)),
        new_id, new_label, past, f, future)
    case _ BoundUndo{}:
      True{}
    case _ BoundRedo{}:
      True{}

def readback_map(m: CursorMap) -> MapCursorReadback:
  match m:
    case MapCursor{key, door, +past, f, +future}:
      same = {MapCursor{key, door, past, f, future} : CursorMap}
      MapReadback{same,
        Bool.not(List.is_empty(&2, CursorFrame, past)),
        Bool.not(List.is_empty(&2, CursorFrame, future))}

def readback_peers(peers: List<&2, CursorMap>) -> List<&2, MapCursorReadback>:
  match peers:
    case Nil{}:
      Nil{}
    case Con{m, rest}:
      readback_map(m) <> readback_peers(rest)

def target_reply(status: CursorStatus, m: CursorMap) -> TargetEffect:
  TargetReply{status, readback_map(m)}

# Independent expected outcomes; this block never invokes the candidate operand.
def changed_height_reply(m: CursorMap, h: U32, id: Nat, label: Nat) -> TargetEffect:
  MapCursor{key, door, past, f, _} = m
  g = {HeightFrame{id, label, h} : CursorFrame}
  kept = List.take(&2, CursorFrame, f <> past, 50n)
  next = {MapCursor{key, door, kept, g, Nil{}} : CursorMap}
  target_reply(HeightChanged{}, next)

def height_decision(m: CursorMap, h: U32, id: Nat, label: Nat, valid: Bool, same: Bool) -> TargetEffect:
  match valid same:
    case False{} _:
      target_reply(InvalidHeight{}, m)
    case True{} True{}:
      target_reply(SameHeight{}, m)
    case True{} False{}:
      changed_height_reply(m, h, id, label)

def cursor_door(m: CursorMap) -> U32:
  MapCursor{_, door, _, _, _} = m
  door

def cursor_height(m: CursorMap) -> U32:
  MapCursor{_, _, _, f, _} = m
  frame_height(f)

def expected_height(+m: CursorMap, +h: U32, id: Nat, label: Nat) -> TargetEffect:
  height_decision(m, h, id, label, height_v1(cursor_door(m), h), U32.is_eq(cursor_height(m), h))

def expected_undo(m: CursorMap) -> TargetEffect:
  match m:
    case MapCursor{key, door, Nil{}, f, future}:
      target_reply(NoUndoEntry{}, MapCursor{key, door, Nil{}, f, future})
    case MapCursor{key, door, Con{p, past}, f, future}:
      target_reply(UndoMoved{}, MapCursor{key, door, past, p, f <> future})

def expected_redo(m: CursorMap) -> TargetEffect:
  match m:
    case MapCursor{key, door, past, f, Nil{}}:
      target_reply(NoRedoEntry{}, MapCursor{key, door, past, f, Nil{}})
    case MapCursor{key, door, past, f, Con{n, future}}:
      target_reply(RedoMoved{}, MapCursor{key, door, f <> past, n, future})

def expected_target(m: CursorMap, op: BoundCursorAction) -> TargetEffect:
  match op:
    case BoundHeight{h, id, label}:
      expected_height(m, h, id, label)
    case BoundUndo{}:
      expected_undo(m)
    case BoundRedo{}:
      expected_redo(m)

def expected_cursor_effect(view: BoundCursorView, op: BoundCursorAction) -> CursorReceipt:
  CursorView{m, peers} = view
  CursorReceipt{expected_target(m, op), readback_peers(peers)}

# Candidate is an uninstantiated, separate subject; neither input premise constrains its output.
def BoundCursorEffectObligation(
    -candidate: BoundCursorView -> BoundCursorAction -> CursorReceipt,
    -view: BoundCursorView, -op: BoundCursorAction,
    -domain: {admitted_view(view) == True{} : Bool},
    -fresh: {supplied_tokens_admitted(bound_map(view), op) == True{} : Bool}) -> Type:
  {candidate(view, op) == expected_cursor_effect(view, op) : CursorReceipt}
