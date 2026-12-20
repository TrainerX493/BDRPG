import Base

# A proof-only bridge for R3. The Boolean equality below is exactly
# the comparator used by U32.is_eq, not a replacement comparator.
def word_eq(n: Nat, a: Word(n), b: Word(n)) -> Bool:
  Cmp.is_eq(Word.cmp(n, a, b))

def max_word(+n: Nat) -> Word(n):
  Word.not(n, Word.zero(n))

def one_word(n: Nat) -> Word(n):
  match n:
    case 0n:
      WNil{}
    case 1n+p:
      WCon{True{}, Word.zero(p)}

# A borrow of one: add complemented zero, with no initial carry.
def borrow_word(+n: Nat, a: Word(n)) -> Word(n):
  Word.adc(n, a, Word.zero(n), True{}, False{})

# Rewrite toward smaller equalities. These are structural Nat inductions;
# no upper-bound-sized Nat numeral is materialized.
def twice_eq(x: Nat, y: Nat) ->
    {Nat.is_eq(x, y) == Nat.is_eq(Nat.double(x), Nat.double(y)) : Bool}:
  match x y:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      twice_eq(p, q)

def even_odd(x: Nat, y: Nat) ->
    {False{} == Nat.is_eq(Nat.double(x), 1n+Nat.double(y)) : Bool}:
  match x y:
    case 0n _:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      even_odd(p, q)

def odd_even(x: Nat, y: Nat) ->
    {False{} == Nat.is_eq(1n+Nat.double(x), Nat.double(y)) : Bool}:
  match x y:
    case _ 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 1n+q:
      odd_even(p, q)

def and_no(a: Bool) -> {False{} == Bool.and(a, False{}) : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

# Word.cmp checks the high tail first, then the current bit if tied.
def cmp00(c: Cmp) ->
    {Cmp.is_eq(c) == Cmp.is_eq(Word.cmp.fin(False{}, False{}, c)) : Bool}:
  match c:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      {==}

def cmp11(c: Cmp) ->
    {Cmp.is_eq(c) == Cmp.is_eq(Word.cmp.fin(True{}, True{}, c)) : Bool}:
  match c:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      {==}

def cmp01(c: Cmp) ->
    {False{} == Cmp.is_eq(Word.cmp.fin(False{}, True{}, c)) : Bool}:
  match c:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      {==}

def cmp10(c: Cmp) ->
    {False{} == Cmp.is_eq(Word.cmp.fin(True{}, False{}, c)) : Bool}:
  match c:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      {==}

def word_decode_eq(+n: Nat, a: Word(n), b: Word(n)) ->
    {Nat.is_eq(Word.to_nat(n, a), Word.to_nat(n, b)) == word_eq(n, a, b) : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      match a b:
        case WCon{False{}, +x} WCon{False{}, +y}:
          %twice_eq(Word.to_nat(p, x), Word.to_nat(p, y)) :
            {_ == word_eq(1n+p, WCon{False{}, x}, WCon{False{}, y}) : Bool}
          %cmp00(Word.cmp(p, x, y)) :
            {Nat.is_eq(Word.to_nat(p, x), Word.to_nat(p, y)) == _ : Bool}
          word_decode_eq(p, x, y)
        case WCon{False{}, +x} WCon{True{}, +y}:
          %even_odd(Word.to_nat(p, x), Word.to_nat(p, y)) :
            {_ == word_eq(1n+p, WCon{False{}, x}, WCon{True{}, y}) : Bool}
          cmp01(Word.cmp(p, x, y))
        case WCon{True{}, +x} WCon{False{}, +y}:
          %odd_even(Word.to_nat(p, x), Word.to_nat(p, y)) :
            {_ == word_eq(1n+p, WCon{True{}, x}, WCon{False{}, y}) : Bool}
          cmp10(Word.cmp(p, x, y))
        case WCon{True{}, +x} WCon{True{}, +y}:
          %twice_eq(Word.to_nat(p, x), Word.to_nat(p, y)) :
            {_ == word_eq(1n+p, WCon{True{}, x}, WCon{True{}, y}) : Bool}
          %cmp11(Word.cmp(p, x, y)) :
            {Nat.is_eq(Word.to_nat(p, x), Word.to_nat(p, y)) == _ : Bool}
          word_decode_eq(p, x, y)

def word_decode_inc(+n: Nat, +a: Word(n), b: Word(n)) ->
    {Nat.is_eq(1n+Word.to_nat(n, a), Word.to_nat(n, b)) ==
      Bool.and(Bool.not(word_eq(n, a, max_word(n))),
        word_eq(n, Word.inc(n, a), b)) : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      match a b:
        case WCon{False{}, +x} WCon{False{}, +y}:
          -lhs = Nat.is_eq(1n+Nat.double(Word.to_nat(p, x)), Nat.double(Word.to_nat(p, y)))
          %cmp01(Word.cmp(p, x, max_word(p))) :
            {lhs == Bool.and(Bool.not(_), word_eq(1n+p, WCon{True{}, x}, WCon{False{}, y})) : Bool}
          %cmp10(Word.cmp(p, x, y)) : {lhs == _ : Bool}
          Equal.sym(Bool, False{}, lhs, odd_even(Word.to_nat(p, x), Word.to_nat(p, y)))
        case WCon{False{}, +x} WCon{True{}, +y}:
          -lhs = Nat.is_eq(1n+Nat.double(Word.to_nat(p, x)), 1n+Nat.double(Word.to_nat(p, y)))
          %cmp01(Word.cmp(p, x, max_word(p))) :
            {lhs == Bool.and(Bool.not(_), word_eq(1n+p, WCon{True{}, x}, WCon{True{}, y})) : Bool}
          %cmp11(Word.cmp(p, x, y)) : {lhs == _ : Bool}
          %twice_eq(Word.to_nat(p, x), Word.to_nat(p, y)) : {_ == word_eq(p, x, y) : Bool}
          word_decode_eq(p, x, y)
        case WCon{True{}, +x} WCon{False{}, +y}:
          -lhs = Nat.is_eq(Nat.double(1n+Word.to_nat(p, x)), Nat.double(Word.to_nat(p, y)))
          %cmp11(Word.cmp(p, x, max_word(p))) :
            {lhs == Bool.and(Bool.not(_),
              word_eq(1n+p, WCon{False{}, Word.inc(p, x)}, WCon{False{}, y})) : Bool}
          %cmp00(Word.cmp(p, Word.inc(p, x), y)) :
            {lhs == Bool.and(Bool.not(word_eq(p, x, max_word(p))), _) : Bool}
          %twice_eq(1n+Word.to_nat(p, x), Word.to_nat(p, y)) :
            {_ == Bool.and(Bool.not(word_eq(p, x, max_word(p))),
              word_eq(p, Word.inc(p, x), y)) : Bool}
          word_decode_inc(p, x, y)
        case WCon{True{}, +x} WCon{True{}, +y}:
          -lhs = Nat.is_eq(Nat.double(1n+Word.to_nat(p, x)), 1n+Nat.double(Word.to_nat(p, y)))
          +guard = Bool.not(word_eq(1n+p, WCon{True{}, x}, max_word(1n+p)))
          %cmp01(Word.cmp(p, Word.inc(p, x), y)) :
            {lhs == Bool.and(guard, _) : Bool}
          %and_no(guard) : {lhs == _ : Bool}
          Equal.sym(Bool, False{}, lhs, even_odd(1n+Word.to_nat(p, x), Word.to_nat(p, y)))

# Subtracting structural zero sends a carry of one down every bit.
def carry_zero(+n: Nat, +a: Word(n)) ->
    {a == Word.adc(n, a, Word.zero(n), True{}, True{}) : Word(n)}:
  match n:
    case 0n:
      match a:
        case WNil{}:
          {==}
    case 1n+p:
      match a:
        case WCon{False{}, +t}:
          Equal.cong(Word(p), Word(1n+p), w => WCon{False{}, w},
            t, Word.adc(p, t, Word.zero(p), True{}, True{}), carry_zero(p, t))
        case WCon{True{}, +t}:
          Equal.cong(Word(p), Word(1n+p), w => WCon{True{}, w},
            t, Word.adc(p, t, Word.zero(p), True{}, True{}), carry_zero(p, t))

# In both low-bit cases, subtraction of the word one leaves the same
# tail ADC as borrow_word: a borrow persists at 0 and stops at 1.
def subtract_one_borrows(+n: Nat, +a: Word(n)) ->
    {borrow_word(n, a) == Word.sub(n, a, one_word(n)) : Word(n)}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      match a:
        case WCon{False{}, t}:
          {==}
        case WCon{True{}, t}:
          {==}

def word_decode_borrow(+n: Nat, +a: Word(n), b: Word(n)) ->
    {Nat.is_eq(Word.to_nat(n, a), 1n+Word.to_nat(n, b)) ==
      Bool.and(Bool.not(word_eq(n, a, Word.zero(n))),
        word_eq(n, borrow_word(n, a), b)) : Bool}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      match a b:
        case WCon{False{}, +x} WCon{False{}, +y}:
          -lhs = Nat.is_eq(Nat.double(Word.to_nat(p, x)), 1n+Nat.double(Word.to_nat(p, y)))
          +guard = Bool.not(word_eq(1n+p, WCon{False{}, x}, Word.zero(1n+p)))
          %cmp10(Word.cmp(p, borrow_word(p, x), y)) :
            {lhs == Bool.and(guard, _) : Bool}
          %and_no(guard) : {lhs == _ : Bool}
          Equal.sym(Bool, False{}, lhs, even_odd(Word.to_nat(p, x), Word.to_nat(p, y)))
        case WCon{False{}, +x} WCon{True{}, +y}:
          -lhs = Nat.is_eq(Nat.double(Word.to_nat(p, x)), Nat.double(1n+Word.to_nat(p, y)))
          %cmp00(Word.cmp(p, x, Word.zero(p))) :
            {lhs == Bool.and(Bool.not(_),
              word_eq(1n+p, WCon{True{}, borrow_word(p, x)}, WCon{True{}, y})) : Bool}
          %cmp11(Word.cmp(p, borrow_word(p, x), y)) :
            {lhs == Bool.and(Bool.not(word_eq(p, x, Word.zero(p))), _) : Bool}
          %twice_eq(Word.to_nat(p, x), 1n+Word.to_nat(p, y)) :
            {_ == Bool.and(Bool.not(word_eq(p, x, Word.zero(p))),
              word_eq(p, borrow_word(p, x), y)) : Bool}
          word_decode_borrow(p, x, y)
        case WCon{True{}, +x} WCon{False{}, +y}:
          -lhs = Nat.is_eq(1n+Nat.double(Word.to_nat(p, x)), 1n+Nat.double(Word.to_nat(p, y)))
          %cmp10(Word.cmp(p, x, Word.zero(p))) :
            {lhs == Bool.and(Bool.not(_),
              word_eq(1n+p, WCon{False{}, Word.adc(p, x, Word.zero(p), True{}, True{})},
                WCon{False{}, y})) : Bool}
          %cmp00(Word.cmp(p, Word.adc(p, x, Word.zero(p), True{}, True{}), y)) :
            {lhs == _ : Bool}
          %carry_zero(p, x) : {lhs == word_eq(p, _, y) : Bool}
          %twice_eq(Word.to_nat(p, x), Word.to_nat(p, y)) : {_ == word_eq(p, x, y) : Bool}
          word_decode_eq(p, x, y)
        case WCon{True{}, +x} WCon{True{}, +y}:
          -lhs = Nat.is_eq(1n+Nat.double(Word.to_nat(p, x)), Nat.double(1n+Word.to_nat(p, y)))
          +guard = Bool.not(word_eq(1n+p, WCon{True{}, x}, Word.zero(1n+p)))
          %cmp01(Word.cmp(p, Word.adc(p, x, Word.zero(p), True{}, True{}), y)) :
            {lhs == Bool.and(guard, _) : Bool}
          %and_no(guard) : {lhs == _ : Bool}
          Equal.sym(Bool, False{}, lhs, odd_even(Word.to_nat(p, x), 1n+Word.to_nat(p, y)))

def axis_eq(a: U32, b: U32) ->
    {Nat.is_eq(U32.to_nat(a), U32.to_nat(b)) == U32.is_eq(a, b) : Bool}:
  match a b:
    case U32{x} U32{y}:
      word_decode_eq(32n, x, y)

def axis_inc(a: U32, b: U32) ->
    {Nat.is_eq(1n+U32.to_nat(a), U32.to_nat(b)) ==
      Bool.and(Bool.not(U32.is_eq(a, U32.not(0))), U32.is_eq(U32.inc(a), b)) : Bool}:
  match a b:
    case U32{x} U32{y}:
      word_decode_inc(32n, x, y)

def axis_dec(a: U32, b: U32) ->
    {Nat.is_eq(U32.to_nat(a), 1n+U32.to_nat(b)) ==
      Bool.and(Bool.not(U32.is_zero(a)), U32.is_eq(U32.sub(a, 1), b)) : Bool}:
  match a b:
    case U32{+x} U32{+y}:
      -lhs = Nat.is_eq(Word.to_nat(32n, x), 1n+Word.to_nat(32n, y))
      %subtract_one_borrows(32n, x) :
        {lhs == Bool.and(Bool.not(word_eq(32n, x, Word.zero(32n))),
          word_eq(32n, _, y)) : Bool}
      word_decode_borrow(32n, x, y)
