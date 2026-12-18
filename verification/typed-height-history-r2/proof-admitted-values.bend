import Base
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ./admission.bend as D
import ./proof-step-invariants.bend as I
import ./proof-height-arithmetic.bend as N

def wordComparativeIdentity(+n: Nat, +a: Word(n), +b: Word(n),
    yes: {N.word_eq(n, a, b) == True{} : Bool}) -> {a == b : Word(n)}:
  match n:
    case 0n:
      match a b:
        case WNil{} WNil{}:
          {==}
    case 1n+p:
      match a b:
        case WCon{False{}, +x} WCon{False{}, +y}:
          Equal.cong(Word(p), Word(1n+p), t => WCon{False{}, t}, x, y,
            wordComparativeIdentity(p, x, y, Equal.trans(Bool, N.word_eq(p, x, y),
              N.word_eq(1n+p, a, b), True{}, N.cmp00(Word.cmp(p, x, y)), yes)))
        case WCon{False{}, +x} WCon{True{}, +y}:
          I.bool_clash({a == b : Word(n)}, Equal.trans(Bool, False{}, N.word_eq(1n+p, a, b),
            True{}, N.cmp01(Word.cmp(p, x, y)), yes))
        case WCon{True{}, +x} WCon{False{}, +y}:
          I.bool_clash({a == b : Word(n)}, Equal.trans(Bool, False{}, N.word_eq(1n+p, a, b),
            True{}, N.cmp10(Word.cmp(p, x, y)), yes))
        case WCon{True{}, +x} WCon{True{}, +y}:
          Equal.cong(Word(p), Word(1n+p), t => WCon{True{}, t}, x, y,
            wordComparativeIdentity(p, x, y, Equal.trans(Bool, N.word_eq(p, x, y),
              N.word_eq(1n+p, a, b), True{}, N.cmp11(Word.cmp(p, x, y)), yes)))

def equal_word_value(+a: U32, +b: U32, yes: {U32.is_eq(a, b) == True{} : Bool}) -> {a == b : U32}:
  match a b:
    case U32{+x} U32{+y}:
      Equal.cong(Word(32n), U32, word => U32{word}, x, y, wordComparativeIdentity(32n, x, y, yes))

def valid_first_and_rest(+lower: Bool, +upper: Bool, -remaining: Bool,
    all: {Bool.and(lower, Bool.and(upper, remaining)) == True{} : Bool}) ->
    Pair({Bool.and(lower, upper) == True{} : Bool}, {remaining == True{} : Bool}):
  match lower upper:
    case True{} True{}:
      ({==}, all)
    case False{} _:
      I.bool_clash(Pair({Bool.and(lower, upper) == True{} : Bool}, {remaining == True{} : Bool}), all)
    case True{} False{}:
      I.bool_clash(Pair({Bool.and(lower, upper) == True{} : Bool}, {remaining == True{} : Bool}), all)

def inspect_true_or(-T: Type, +left: Bool, -right: Bool, condition: {Bool.or(left,right) == True{} : Bool},
    on_left: {left == True{} : Bool} -> T, on_right: {right == True{} : Bool} -> T) -> T:
  match left:
    case False{}:
      on_right(condition)
    case True{}:
      on_left({==})

def select_known_valid(+xs: List<&2, U32>, +head: U32, +h: U32, +door: U32,
    in_list: {D.has_height(head <> xs, h) == True{} : Bool},
    both: Pair({C.height_v1(door, head) == True{} : Bool}, {D.valid_values(xs, door) == True{} : Bool}),
    rest_validity: {D.valid_values(xs, door) == True{} : Bool} -> {D.has_height(xs, h) == True{} : Bool} ->
      {C.height_v1(door, h) == True{} : Bool}) ->
    {C.height_v1(door,h) == True{} : Bool}:
  (head_policy, tail_policy) = both
  inspect_true_or({C.height_v1(door,h) == True{} : Bool}, U32.is_eq(head, h), D.has_height(xs, h), in_list,
    hit => %equal_word_value(head, h, hit) : {C.height_v1(door, _) == True{} : Bool}; head_policy,
    later => rest_validity(tail_policy, later))

def listed_height_is_valid(+xs: List<&2, U32>, +h: U32, +door: U32,
    all: {D.valid_values(xs, door) == True{} : Bool},
    given: {D.has_height(xs, h) == True{} : Bool}) ->
    {C.height_v1(door, h) == True{} : Bool}:
  match xs:
    case Nil{}:
      I.bool_clash({C.height_v1(door, h) == True{} : Bool}, given)
    case +head <> +tail:
      select_known_valid(tail, head, h, door, given,
        valid_first_and_rest(U32.is_lt(door, head), U32.is_le(head, 100000), D.valid_values(tail, door), all),
        properties => member => listed_height_is_valid(tail, h, door, properties, member))
