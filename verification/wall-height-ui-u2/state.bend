import Base
import ./ui_port.bend as P
import ./ui_subject.bend as M
import ./ui_contract.bend as C
import ./b3_projection.bend as X
import ./gate.bend as G
import ./signed_b3/approved/apply_port.bend as B
import ./signed_b3/approved/apply_subject.bend as BS
import ./signed_b3/decision.bend as D

# The symbolic vectors are complete equality carriers, not fingerprints.
def OnlyNil(xs: List<&2, Nat>) -> Type:
  match xs:
    case Nil{}:
      Unit
    case _ <> _:
      Empty

def nil_clash(-head: Nat, -tail: List<&2, Nat>,
    e: {Nil{} == (head <> tail) : List<&2, Nat>}) -> Empty:
  %e : OnlyNil(_)
  Unit{}

def word_head(xs: List<&2, Nat>) -> Nat:
  match xs:
    case Nil{}:
      0n
    case n <> _:
      n

def word_tail(xs: List<&2, Nat>) -> List<&2, Nat>:
  match xs:
    case Nil{}:
      Nil{}
    case _ <> rest:
      rest

def cons_equal(+x: Nat, +xs: List<&2, Nat>, +y: Nat, +ys: List<&2, Nat>,
    observations: Pair({x == y : Nat}, {xs == ys : List<&2, Nat>})) ->
    {(x <> xs) == (y <> ys) : List<&2, Nat>}:
  (head, tail) = observations
  %head : {(x <> xs) == (_ <> ys) : List<&2, Nat>}
  %tail : {(x <> xs) == (x <> _) : List<&2, Nat>}
  {==}

def cons_fields(+x: Nat, +xs: List<&2, Nat>, +y: Nat, +ys: List<&2, Nat>,
    +e: {(x <> xs) == (y <> ys) : List<&2, Nat>}) ->
    Pair({x == y : Nat}, {xs == ys : List<&2, Nat>}):
  (Equal.cong(List<&2, Nat>, Nat, word_head, x <> xs, y <> ys, e),
    Equal.cong(List<&2, Nat>, List<&2, Nat>, word_tail, x <> xs, y <> ys, e))

def words_equal(+a: List<&2, Nat>, +b: List<&2, Nat>) ->
    D.Decision(M.same_words(a, b), {a == b : List<&2, Nat>}):
  match a b:
    case Nil{} Nil{}:
      {==}
    case Nil{} y <> ys:
      e => nil_clash(y, ys, e)
    case x <> xs Nil{}:
      e => nil_clash(x, xs, Equal.sym(List<&2, Nat>, a, b, e))
    case +x <> +xs +y <> +ys:
      D.convert(M.same_words(a, b), Pair({x == y : Nat}, {xs == ys : List<&2, Nat>}),
        {a == b : List<&2, Nat>},
        e => cons_equal(x, xs, y, ys, e), e => cons_fields(x, xs, y, ys, e),
        D.and_decision(Nat.is_eq(x, y), M.same_words(xs, ys),
          {x == y : Nat}, {xs == ys : List<&2, Nat>}, D.nat_decision(x, y), words_equal(xs, ys)))

def DungeonFields(a: P.Dungeon, b: P.Dungeon) -> Type:
  P.FullDungeon{ah, af, aa} = a
  P.FullDungeon{bh, bf, ba} = b
  Pair({ah == bh : P.Height}, Pair({af == bf : List<&2, Nat>}, {aa == ba : List<&2, Nat>}))

def dungeon_from_fields(+a: P.Dungeon, +b: P.Dungeon, fields: DungeonFields(a, b)) ->
    {a == b : P.Dungeon}:
  match a b:
    case P.FullDungeon{ah, af, aa} P.FullDungeon{bh, bf, ba}:
      (height, (other, alloc)) = fields
      %height : {a == P.FullDungeon{_, bf, ba} : P.Dungeon}
      %other : {a == P.FullDungeon{ah, _, ba} : P.Dungeon}
      %alloc : {a == P.FullDungeon{ah, af, _} : P.Dungeon}
      {==}

def dungeon_fields_refl(+a: P.Dungeon) -> DungeonFields(a, a):
  match a:
    case P.FullDungeon{_, _, _}:
      ({==}, ({==}, {==}))

def dungeon_fields(+a: P.Dungeon, -b: P.Dungeon, e: {a == b : P.Dungeon}) -> DungeonFields(a, b):
  %e : DungeonFields(a, _)
  dungeon_fields_refl(a)

def dungeon_equal(+a: P.Dungeon, +b: P.Dungeon) ->
    D.Decision(M.same_dungeon(a, b), {a == b : P.Dungeon}):
  match a b:
    case P.FullDungeon{+ah, +af, +aa} P.FullDungeon{+bh, +bf, +ba}:
      -heights = {ah == bh : P.Height}
      -other = {af == bf : List<&2, Nat>}
      -alloc = {aa == ba : List<&2, Nat>}
      D.convert(M.same_dungeon(a, b), DungeonFields(a, b), {a == b : P.Dungeon},
        e => dungeon_from_fields(a, b, e), e => dungeon_fields(a, b, e),
        D.and_decision(Nat.is_eq(X.mm(ah), X.mm(bh)), Bool.and(M.same_words(af, bf), M.same_words(aa, ba)),
          heights, Pair(other, alloc), G.height_eq(ah, bh),
          D.and_decision(M.same_words(af, bf), M.same_words(aa, ba),
            other, alloc, words_equal(af, bf), words_equal(aa, ba))))

def dirty_case(flag: Bool, -saved: P.Baseline, -new: P.Dungeon,
    observation: D.Decision(flag, C.BaselineEqual(saved, new))) ->
    C.DirtyRule(Bool.not(flag), saved, new):
  match flag:
    case True{}:
      observation
    case False{}:
      observation

def dirty_sound(+saved: P.Baseline, +new: P.Dungeon) ->
    C.DirtyRule(M.is_dirty(saved, new), saved, new):
  match saved:
    case P.NoBaseline{}:
      e => e
    case P.SavedDungeon{+base}:
      dirty_case(M.same_dungeon(new, base), saved, new,
        D.convert(M.same_dungeon(new, base), {new == base : P.Dungeon}, C.BaselineEqual(saved, new),
          e => Equal.sym(P.Dungeon, new, base, e), e => Equal.sym(P.Dungeon, base, new, e),
          dungeon_equal(new, base)))

def peers_dirty(+peers: List<&2, P.Peer>) ->
    D.Decision(M.any_peer_dirty(peers), C.SomePeerDirty(peers)):
  match peers:
    case Nil{}:
      e => e
    case P.PeerMap{_, _, _, +dirty} <> +rest:
      D.or_decision(dirty, M.any_peer_dirty(rest), {dirty == True{} : Bool}, C.SomePeerDirty(rest),
        D.bool_decision(dirty), peers_dirty(rest))

def badge_case(flag: Bool, -frame: P.Frame, proof: D.Decision(flag, C.ProjectDirty(frame))) ->
    C.BadgeRule(M.badge_of_flag(flag), frame):
  match flag:
    case True{}:
      proof
    case False{}:
      proof

def badge_sound(+frame: P.Frame) -> C.BadgeRule(M.badge(frame), frame):
  match frame:
    case P.InProject{P.TargetMap{_, _, _, _, _, _, _, +dirty}, +peers, +flag}:
      +inner = Bool.or(dirty, M.any_peer_dirty(peers))
      -middle = {dirty == True{} : Bool}
      -some = C.SomePeerDirty(peers)
      badge_case(Bool.or(flag, inner), frame,
        D.or_decision(flag, inner, {flag == True{} : Bool}, Or(middle, some),
          D.bool_decision(flag),
          D.or_decision(dirty, M.any_peer_dirty(peers), middle, some,
            D.bool_decision(dirty), peers_dirty(peers))))

def changed_book(before: P.Frame, entered: P.Height, abstract_unsaved: Bool, cap_pred: Nat) -> B.Snapshot:
  BS.committed(X.snapshot(before, abstract_unsaved), X.mm(entered), cap_pred)

def changed_frame(+before: P.Frame, entered: P.Height, abstract_unsaved: Bool, cap_pred: Nat) -> P.Frame:
  M.publish(before, changed_book(before, entered, abstract_unsaved, cap_pred))

def full_publication(+before: P.Frame, +entered: P.Height, -abstract_unsaved: Bool, -cap_pred: Nat) ->
    C.FullCommit(before, changed_frame(before, entered, abstract_unsaved, cap_pred), entered):
  match before entered:
    case P.InProject{P.TargetMap{P.FullDungeon{_, +fields, +alloc}, _, _, _, _, _, +baseline, _}, _, _}
        P.Millimetres{_}:
      ({==}, ({==}, ({==}, ({==}, ({==}, dirty_sound(baseline, P.FullDungeon{entered, fields, alloc}))))))

def projected_publication(+before: P.Frame, +entered: P.Height, -abstract_unsaved: Bool, -cap_pred: Nat) ->
    {changed_book(before, entered, abstract_unsaved, cap_pred)
      == X.snapshot(changed_frame(before, entered, abstract_unsaved, cap_pred), True{}) : B.Snapshot}:
  match before entered:
    case P.InProject{P.TargetMap{P.FullDungeon{_, _, _}, _, _, _, _, _, _, _}, _, _} P.Millimetres{_}:
      {==}
