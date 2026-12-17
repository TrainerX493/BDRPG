import Base
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/bound_cursor_candidate.bend as C

def impossible_bit(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def absurd(-P: Type, e: {False{} == True{} : Bool}) -> P:
  Empty.absurd(P, %e : impossible_bit(_); Unit{})

def absurd_rev(-P: Type, e: {True{} == False{} : Bool}) -> P:
  absurd(P, Equal.sym(Bool, True{}, False{}, e))

def and_l(a: Bool, -b: Bool, e: {Bool.and(a, b) == True{} : Bool}) -> {a == True{} : Bool}:
  match a:
    case False{}:
      e
    case True{}:
      {==}

def and_r(a: Bool, b: Bool, e: {Bool.and(a, b) == True{} : Bool}) -> {b == True{} : Bool}:
  match a b:
    case False{} False{}:
      e
    case False{} True{}:
      {==}
    case True{} _:
      e

def eq_self(+x: Nat) -> {Nat.is_eq(x, x) == True{} : Bool}:
  match x:
    case 0n:
      {==}
    case 1n+p:
      eq_self(p)

def eq_yes(+a: Nat, +b: Nat, e: {Nat.is_eq(a, b) == True{} : Bool}) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+y:
      absurd({a == b : Nat}, e)
    case 1n+x 0n:
      absurd({a == b : Nat}, e)
    case 1n+x 1n+y:
      Equal.cong(Nat, Nat, n => 1n+n, x, y, eq_yes(x, y, e))

def eq_order(+a: Nat, +b: Nat) -> {Nat.is_eq(a, b) == Nat.is_eq(b, a) : Bool}:
  match a b:
    case 0n _:
      match b:
        case 0n:
          {==}
        case 1n+_:
          {==}
    case 1n+_ 0n:
      {==}
    case 1n+x 1n+y:
      eq_order(x, y)

def add_zero(+a: Nat) -> {Nat.add(a, 0n) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 0n), p, add_zero(p))

def add_succ(+a: Nat, +b: Nat) -> {Nat.add(a, 1n+b) == 1n+Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 1n+b), 1n+Nat.add(p, b), add_succ(p, b))

def add_one(+a: Nat) -> {Nat.add(a, 1n) == 1n+a : Nat}:
  Equal.trans(Nat, Nat.add(a, 1n), 1n+Nat.add(a, 0n), 1n+a,
    add_succ(a, 0n), Equal.cong(Nat, Nat, n => 1n+n, Nat.add(a, 0n), a, add_zero(a)))

def zero_le(+n: Nat) -> {Nat.is_le(0n, n) == True{} : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+_:
      {==}

def below_if_not_equal(+a: Nat, +b: Nat, ne: {Nat.is_eq(a, b) == False{} : Bool},
    le: {Nat.is_le(a, b) == True{} : Bool}) -> {Nat.is_le(1n+a, b) == True{} : Bool}:
  match a b:
    case 0n 0n:
      absurd_rev({Nat.is_le(1n+a, b) == True{} : Bool}, ne)
    case 0n 1n+q:
      zero_le(q)
    case 1n+p 0n:
      absurd({Nat.is_le(1n+a, b) == True{} : Bool}, le)
    case 1n+p 1n+q:
      below_if_not_equal(p, q, ne, le)

def flip(c: Cmp) -> Cmp:
  match c:
    case LT{}:
      GT{}
    case GT{}:
      LT{}
    case EQ{}:
      EQ{}

def fin_dual(+a: Bool, +b: Bool, +q: Cmp) ->
    {Word.cmp.fin(a, b, flip(q)) == flip(Word.cmp.fin(b, a, q)) : Cmp}:
  match a b q:
    case _ _ LT{}:
      {==}
    case _ _ GT{}:
      {==}
    case False{} False{} EQ{}:
      {==}
    case False{} True{} EQ{}:
      {==}
    case True{} False{} EQ{}:
      {==}
    case True{} True{} EQ{}:
      {==}

def word_dual(+n: Nat, +a: Word(n), +b: Word(n)) ->
    {Word.cmp(n, a, b) == flip(Word.cmp(n, b, a)) : Cmp}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      match a b:
        case WCon{+ab, +at} WCon{+bb, +bt}:
          -q = Word.cmp(p, bt, at)
          Equal.trans(Cmp, Word.cmp(n, a, b), Word.cmp.fin(ab, bb, flip(q)), flip(Word.cmp(n, b, a)),
            Equal.cong(Cmp, Cmp, c => Word.cmp.fin(ab, bb, c), Word.cmp(p, at, bt), flip(q),
              word_dual(p, at, bt)),
            fin_dual(ab, bb, Word.cmp(p, bt, at)))

def u32_dual(+a: U32, +b: U32) -> {U32.cmp(a, b) == flip(U32.cmp(b, a)) : Cmp}:
  match a b:
    case U32{x} U32{y}:
      word_dual(32n, x, y)

def gt_flipped(+q: Cmp) -> {Cmp.is_gt(flip(q)) == Cmp.is_lt(q) : Bool}:
  match q:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      {==}

def not_gt(+q: Cmp) -> {Bool.not(Cmp.is_gt(q)) == Cmp.is_le(q) : Bool}:
  match q:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      {==}

def gt_lt(+a: U32, +b: U32) -> {U32.is_gt(a, b) == U32.is_lt(b, a) : Bool}:
  -q = U32.cmp(b, a)
  Equal.trans(Bool, U32.is_gt(a, b), Cmp.is_gt(flip(q)), U32.is_lt(b, a),
    Equal.cong(Cmp, Bool, Cmp.is_gt, U32.cmp(a, b), flip(q), u32_dual(a, b)),
    gt_flipped(U32.cmp(b, a)))

def authored_agrees(+door: U32, +wall: U32) ->
    {T.accepts_height(door, wall) == C.height_v1(door, wall) : Bool}:
  -tail = Bool.not(U32.is_gt(wall, 100000))
  -gap = U32.is_lt(door, wall)
  Equal.trans(Bool, T.accepts_height(door, wall), Bool.and(gap, tail), C.height_v1(door, wall),
    Equal.cong(Bool, Bool, b => Bool.and(b, tail), U32.is_gt(wall, door), gap, gt_lt(wall, door)),
    Equal.cong(Bool, Bool, b => Bool.and(gap, b), tail, U32.is_le(wall, 100000),
      not_gt(U32.cmp(wall, 100000))))
