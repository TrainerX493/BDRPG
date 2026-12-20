import Base
import ./approved/apply_port.bend as P
import ./approved/apply_subject.bend as M
import ./approved/apply_contract.bend as S
import ./decision.bend as D

def ge_zero(+n: Nat) -> {Nat.is_ge(n, 0n) == True{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+k:
      {==}

def ge_trans(+a: Nat, +b: Nat, +c: Nat,
    ab: {Nat.is_ge(a, b) == True{} : Bool}, bc: {Nat.is_ge(b, c) == True{} : Bool}) ->
    {Nat.is_ge(a, c) == True{} : Bool}:
  match a b c:
    case _ _ 0n:
      ge_zero(a)
    case 0n 0n 1n+k:
      Empty.absurd({Nat.is_ge(a, c) == True{} : Bool}, D.clash(bc))
    case 0n 1n+j 1n+k:
      Empty.absurd({Nat.is_ge(a, c) == True{} : Bool}, D.clash(ab))
    case 1n+i 0n 1n+k:
      Empty.absurd({Nat.is_ge(a, c) == True{} : Bool}, D.clash(bc))
    case 1n+i 1n+j 1n+k:
      ge_trans(i, j, k, ab, bc)

def bound_contains_current(+issued: List<&2, Nat>, +current: Nat) ->
    {Nat.is_ge(M.upper_bound(issued, current), current) == True{} : Bool}:
  match issued:
    case Nil{}:
      Nat.ge_refl(current)
    case +item <> +rest:
      +next = Nat.max(item, current)
      ge_trans(M.upper_bound(rest, next), next, current,
        bound_contains_current(rest, next), Nat.max_ge_r(item, current))

def bound_contains_issued(+issued: List<&2, Nat>, +current: Nat, +value: Nat,
    entry: S.Member(value, issued)) ->
    {Nat.is_ge(M.upper_bound(issued, current), value) == True{} : Bool}:
  match issued:
    case Nil{}:
      Empty.absurd({Nat.is_ge(M.upper_bound(issued, current), value) == True{} : Bool}, entry)
    case +item <> +rest:
      match entry:
        case Inl{e}:
          +next = Nat.max(item, current)
          %Equal.sym(Nat, value, item, e) : {Nat.is_ge(M.upper_bound(rest, next), _) == True{} : Bool}
          ge_trans(M.upper_bound(rest, next), next, item,
            bound_contains_current(rest, next), Nat.max_ge_l(item, current))
        case Inr{tail}:
          bound_contains_issued(rest, Nat.max(item, current), value, tail)

def successor_not_below(+bound: Nat, +value: Nat,
    ge: {Nat.is_ge(bound, value) == True{} : Bool}, same: {1n+bound == value : Nat}) -> Empty:
  match bound value:
    case _ 0n:
      D.zero_clash(bound, Equal.sym(Nat, 1n+bound, 0n, same))
    case 0n 1n+p:
      D.clash(ge)
    case 1n+p 1n+q:
      successor_not_below(p, q, ge, Equal.cong(Nat, Nat, D.pred, 1n+bound, value, same))

def not_in_issued(+issued: List<&2, Nat>, +current: Nat,
    entry: S.Member(1n+M.upper_bound(issued, current), issued)) -> Empty:
  +bound = M.upper_bound(issued, current)
  successor_not_below(bound, 1n+bound, bound_contains_issued(issued, current, 1n+bound, entry), {==})

def fresh_ledger(+current: Nat, +issued: List<&2, Nat>) ->
    S.FreshLedger(1n+M.upper_bound(issued, current), current, issued,
      (1n+M.upper_bound(issued, current)) <> issued):
  +bound = M.upper_bound(issued, current)
  (e => successor_not_below(bound, current, bound_contains_current(issued, current), e),
    (entry => not_in_issued(issued, current, entry), {==}))

# The subject uses Base's List.take. The contract instead asks for the exact
# retained prefix inductively, including an empty result at cap zero.
def keeps_newest(+cap: Nat, +raw: List<&2, P.UndoEntry>) ->
    S.KeepsNewest(cap, raw, List.take(&2, P.UndoEntry, raw, cap)):
  match cap raw:
    case 0n Nil{}:
      {==}
    case 0n _ <> _:
      {==}
    case 1n+k Nil{}:
      {==}
    case 1n+k item <> rest:
      ({==}, keeps_newest(k, rest))

def commit_sound(+before: P.Snapshot, +value: Nat, +cap_pred: Nat) ->
    S.CommitState(before, M.committed(before, value, cap_pred), value, cap_pred):
  match before:
    case P.Book{+old_height, +old_revision, +issued, +old_undo, _, _, _}:
      +new_revision = Nat.add(1n, M.upper_bound(issued, old_revision))
      new_entry = {P.HeightEntry{old_height, value, old_revision, new_revision} : P.UndoEntry}
      ({==}, ({==}, (fresh_ledger(old_revision, issued),
        (keeps_newest(Nat.add(1n, cap_pred), new_entry <> old_undo), ({==}, {==})))))
