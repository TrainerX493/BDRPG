import Base
import ./source/port.bend as K
import ./source/admission.bend as D
import ./source/subject.bend as S
import ./source/reference.bend as R
import ./proof_logic.bend as L

def equal_bits(+a: Bool, +b: Bool, +later: Cmp,
    e: {Cmp.is_eq(Word.cmp.fin(a, b, later)) == True{} : Bool}) ->
    {a == b : Bool} & {Cmp.is_eq(later) == True{} : Bool}:
  match a b later:
    case _ _ LT{}:
      L.impossible({a == b : Bool} & {Cmp.is_eq(later) == True{} : Bool}, e)
    case _ _ GT{}:
      L.impossible({a == b : Bool} & {Cmp.is_eq(later) == True{} : Bool}, e)
    case False{} False{} EQ{}:
      ({==}, {==})
    case True{} True{} EQ{}:
      ({==}, {==})
    case False{} True{} EQ{}:
      L.impossible({a == b : Bool} & {Cmp.is_eq(later) == True{} : Bool}, e)
    case True{} False{} EQ{}:
      L.impossible({a == b : Bool} & {Cmp.is_eq(later) == True{} : Bool}, e)

def equal_cons(-n: Nat, -a: Bool, -b: Bool, -p: Word(n), -q: Word(n),
    bit: {a == b : Bool}, rest: {p == q : Word(n)}) ->
    {WCon{a, p} == WCon{b, q} : Word(1n+n)}:
  Equal.trans(Word(1n+n), WCon{a, p}, WCon{b, p}, WCon{b, q},
    Equal.cong(Bool, Word(1n+n), h => WCon{h, p}, a, b, bit),
    Equal.cong(Word(n), Word(1n+n), t => WCon{b, t}, p, q, rest))

def finish_word(-n: Nat, -a: Bool, -b: Bool, -p: Word(n), -q: Word(n),
    pieces: {a == b : Bool} & {Cmp.is_eq(Word.cmp(n, p, q)) == True{} : Bool},
    recurse: {Cmp.is_eq(Word.cmp(n, p, q)) == True{} : Bool} -> {p == q : Word(n)}) ->
    {WCon{a, p} == WCon{b, q} : Word(1n+n)}:
  (head, tail) = pieces
  equal_cons(n, a, b, p, q, head, recurse(tail))

def word_yes(+n: Nat, +a: Word(n), +b: Word(n),
    e: {Cmp.is_eq(Word.cmp(n, a, b)) == True{} : Bool}) -> {a == b : Word(n)}:
  match n:
    case 0n:
      match a b:
        case WNil{} WNil{}:
          {==}
    case 1n+p:
      match a b:
        case WCon{+ah, +at} WCon{+bh, +bt}:
          finish_word(p, ah, bh, at, bt, equal_bits(ah, bh, Word.cmp(p, at, bt), e),
            tail => word_yes(p, at, bt, tail))

def u32_yes(+a: U32, +b: U32, e: {U32.is_eq(a, b) == True{} : Bool}) ->
    {a == b : U32}:
  match a b:
    case U32{+x} U32{+y}:
      Equal.cong(Word(32n), U32, bits => U32{bits}, x, y, word_yes(32n, x, y, e))

def finish_refl(+bit: Bool) -> {Word.cmp.fin(bit, bit, EQ{}) == EQ{} : Cmp}:
  match bit:
    case False{}:
      {==}
    case True{}:
      {==}

def word_refl(+n: Nat, +a: Word(n)) -> {Word.cmp(n, a, a) == EQ{} : Cmp}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      match a:
        case WCon{+head, +tail}:
          Equal.trans(Cmp, Word.cmp.fin(head, head, Word.cmp(p, tail, tail)),
            Word.cmp.fin(head, head, EQ{}), EQ{},
            Equal.cong(Cmp, Cmp, q => Word.cmp.fin(head, head, q),
              Word.cmp(p, tail, tail), EQ{}, word_refl(p, tail)), finish_refl(head))

def u32_refl(+a: U32) -> {U32.is_eq(a, a) == True{} : Bool}:
  match a:
    case U32{+bits}:
      Equal.cong(Cmp, Bool, Cmp.is_eq, Word.cmp(32n, bits, bits), EQ{}, word_refl(32n, bits))

def valid_height(+h: U32) -> Bool:
  Bool.and(U32.is_gt(h, 2200), U32.is_le(h, 100000))

def HeightAgreement(-h: U32) -> Type:
  {valid_height(h) == Bool.not(U32.is_eq(h, 100001)) : Bool}

def literal_agreement(-h: U32, -lit: U32, e: {h == lit : U32},
    checked: HeightAgreement(lit)) -> HeightAgreement(h):
  %Equal.sym(U32, h, lit, e) : HeightAgreement(_)
  checked

def high_pair(+h: U32, e: {Bool.or(U32.is_eq(h, 3860), U32.is_eq(h, 100001)) == True{} : Bool}) ->
    HeightAgreement(h):
  L.when_or(U32.is_eq(h, 3860), U32.is_eq(h, 100001), HeightAgreement(h), e,
    yes => literal_agreement(h, 3860, u32_yes(h, 3860, yes), {==}),
    yes => literal_agreement(h, 100001, u32_yes(h, 100001, yes), {==}))

def high_triple(+h: U32,
    e: {Bool.or(U32.is_eq(h, 3550),
      Bool.or(U32.is_eq(h, 3860), U32.is_eq(h, 100001))) == True{} : Bool}) ->
    HeightAgreement(h):
  L.when_or(U32.is_eq(h, 3550), Bool.or(U32.is_eq(h, 3860), U32.is_eq(h, 100001)),
    HeightAgreement(h), e,
    yes => literal_agreement(h, 3550, u32_yes(h, 3550, yes), {==}),
    yes => high_pair(h, yes))

def four_heights(+h: U32, e: {Bool.or(U32.is_eq(h, 3375),
    Bool.or(U32.is_eq(h, 3550), Bool.or(U32.is_eq(h, 3860), U32.is_eq(h, 100001)))) == True{} : Bool}) ->
    HeightAgreement(h):
  L.when_or(U32.is_eq(h, 3375),
    Bool.or(U32.is_eq(h, 3550), Bool.or(U32.is_eq(h, 3860), U32.is_eq(h, 100001))),
    HeightAgreement(h), e,
    yes => literal_agreement(h, 3375, u32_yes(h, 3375, yes), {==}),
    yes => high_triple(h, yes))

def admitted_height(+h: U32, e: {D.height_arg(h) == True{} : Bool}) -> HeightAgreement(h):
  L.when_or(U32.is_eq(h, 3000),
    Bool.or(U32.is_eq(h, 3375), Bool.or(U32.is_eq(h, 3550),
      Bool.or(U32.is_eq(h, 3860), U32.is_eq(h, 100001)))),
    HeightAgreement(h), e,
    yes => literal_agreement(h, 3000, u32_yes(h, 3000, yes), {==}),
    yes => four_heights(h, yes))

def directions_agree(+a: K.Facing, +b: K.Facing) ->
    {S.same_direction(a, b) == Nat.is_eq(R.side_ordinal(a), R.side_ordinal(b)) : Bool}:
  match a b:
    case K.North{} K.North{}:
      {==}
    case K.North{} K.East{}:
      {==}
    case K.North{} K.South{}:
      {==}
    case K.North{} K.West{}:
      {==}
    case K.East{} K.North{}:
      {==}
    case K.East{} K.East{}:
      {==}
    case K.East{} K.South{}:
      {==}
    case K.East{} K.West{}:
      {==}
    case K.South{} K.North{}:
      {==}
    case K.South{} K.East{}:
      {==}
    case K.South{} K.South{}:
      {==}
    case K.South{} K.West{}:
      {==}
    case K.West{} K.North{}:
      {==}
    case K.West{} K.East{}:
      {==}
    case K.West{} K.South{}:
      {==}
    case K.West{} K.West{}:
      {==}

def heading_refl(+direction: K.Facing) ->
    {Nat.is_eq(R.side_ordinal(direction), R.side_ordinal(direction)) == True{} : Bool}:
  match direction:
    case K.North{}:
      {==}
    case K.East{}:
      {==}
    case K.South{}:
      {==}
    case K.West{}:
      {==}
