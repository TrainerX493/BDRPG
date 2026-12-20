import Base
import ../wall-height-160/approved/apply_subject.bend as B3
import ./composition.bend as S
import ./admission.bend as D

# Local proof terms for the exact R2 comparison. The decoded-word equality
# induction is adapted from the equality slice of signed R3's axis_bridge.
# This module does not import that proof or redefine either operand.

def word_eq(n: Nat, a: Word(n), b: Word(n)) -> Bool:
  Cmp.is_eq(Word.cmp(n, a, b))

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
# U32.to_nat decodes the actual 32-bit value. There is no U32 arithmetic
# here, and no Nat-to-word narrowing or assumption about a future domain.
def height_eq(+left: U32, +right: U32) ->
    {Nat.is_eq(U32.to_nat(left), U32.to_nat(right)) == U32.is_eq(left, right) : Bool}:
  match left right:
    case U32{x} U32{y}:
      word_decode_eq(32n, x, y)

def nat_eq_sym(x: Nat, y: Nat) ->
    {Nat.is_eq(x, y) == Nat.is_eq(y, x) : Bool}:
  match x y:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      nat_eq_sym(p, q)

# The composed B3 membership tests (request, list head), whereas D2's
# admission membership tests (list head, request).
def height_eq_flipped(+left: U32, +right: U32) ->
    {Nat.is_eq(U32.to_nat(left), U32.to_nat(right)) == U32.is_eq(right, left) : Bool}:
  Equal.trans(Bool, Nat.is_eq(U32.to_nat(left), U32.to_nat(right)),
    Nat.is_eq(U32.to_nat(right), U32.to_nat(left)), U32.is_eq(right, left),
    nat_eq_sym(U32.to_nat(left), U32.to_nat(right)), height_eq(right, left))

def height_member(+values: List<&2,U32>, +height: U32) ->
    {B3.in_values(U32.to_nat(height), S.heights(values)) == D.has_height(values, height) : Bool}:
  match values:
    case Nil{}:
      {==}
    case +head <> +tail:
      -a = Nat.is_eq(U32.to_nat(height), U32.to_nat(head))
      -b = U32.is_eq(head, height)
      -rest_a = B3.in_values(U32.to_nat(height), S.heights(tail))
      -rest_b = D.has_height(tail, height)
      Equal.trans(Bool, Bool.or(a, rest_a), Bool.or(b, rest_a), Bool.or(b, rest_b),
        Equal.cong(Bool, Bool, h => Bool.or(h, rest_a), a, b, height_eq_flipped(height, head)),
        Equal.cong(Bool, Bool, t => Bool.or(b, t), rest_a, rest_b, height_member(tail, height)))
