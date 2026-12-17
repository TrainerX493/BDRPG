import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_support_law.bend as S
import ./proof_support_nat.bend as N

def bit_cmp_refl(b: Bool) -> {Bool.cmp(b, b) == EQ{} : Cmp}:
  match b:
    case False{}:
      {==}
    case True{}:
      {==}

def bit_eq_sound(a: Bool, b: Bool, yes: {Cmp.is_eq(Bool.cmp(a, b)) == True{} : Bool}) -> {a == b : Bool}:
  match a b:
    case False{} False{}:
      {==}
    case False{} True{}:
      Empty.absurd({False{} == True{} : Bool}, N.false_not_true(yes))
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, N.false_not_true(yes))
    case True{} True{}:
      {==}

def word_cmp_refl(n: Nat, w: Word(n)) -> {Word.cmp(n, w, w) == EQ{} : Cmp}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      match w:
        case WCon{h, t}:
          %Equal.sym(Cmp, Word.cmp(p, t, t), EQ{}, word_cmp_refl(p, t)) :
            {Word.cmp.fin(h, h, _) == EQ{} : Cmp}
          bit_cmp_refl(h)

# Word.cmp compares the higher bits first. An EQ result forces the recursive
# comparison to be EQ, and then forces the low bits to agree too.
def word_step(a: Bool, b: Bool, c: Cmp,
    yes: {Cmp.is_eq(Word.cmp.fin(a, b, c)) == True{} : Bool}) ->
    Pair({a == b : Bool}, {c == EQ{} : Cmp}):
  match c:
    case LT{}:
      Empty.absurd(Pair({a == b : Bool}, {LT{} == EQ{} : Cmp}), N.false_not_true(yes))
    case EQ{}:
      (bit_eq_sound(a, b, yes), {==})
    case GT{}:
      Empty.absurd(Pair({a == b : Bool}, {GT{} == EQ{} : Cmp}), N.false_not_true(yes))

def cmp_truth(-c: Cmp, same: {c == EQ{} : Cmp}) -> {Cmp.is_eq(c) == True{} : Bool}:
  Equal.cong(Cmp, Bool, x => Cmp.is_eq(x), c, EQ{}, same)

def word_cons_eq(-n: Nat, -x: Bool, -y: Bool, -a: Word(n), -b: Word(n),
    h: {x == y : Bool}, t: {a == b : Word(n)}) -> {WCon{x, a} == WCon{y, b} : Word(1n+n)}:
  %h : {WCon{x, a} == WCon{_, b} : Word(1n+n)}
  %t : {WCon{x, a} == WCon{x, _} : Word(1n+n)}
  {==}

def join_word_step(-n: Nat, -x: Bool, -y: Bool, -a: Word(n), -b: Word(n),
    parts: Pair({x == y : Bool}, {Word.cmp(n, a, b) == EQ{} : Cmp}),
    tail: {Cmp.is_eq(Word.cmp(n, a, b)) == True{} : Bool} -> {a == b : Word(n)}) ->
    {WCon{x, a} == WCon{y, b} : Word(1n+n)}:
  (h, t) = parts
  word_cons_eq(n, x, y, a, b, h, tail(cmp_truth(Word.cmp(n, a, b), t)))

def word_eq_sound(+n: Nat, a: Word(n), b: Word(n),
    yes: {Cmp.is_eq(Word.cmp(n, a, b)) == True{} : Bool}) -> {a == b : Word(n)}:
  match n:
    case 0n:
      match a b:
        case WNil{} WNil{}:
          {==}
    case 1n+p:
      match a b:
        case WCon{+x, +at} WCon{+y, +bt}:
          join_word_step(p, x, y, at, bt, word_step(x, y, Word.cmp(p, at, bt), yes),
            pass => word_eq_sound(p, at, bt, pass))

def word_eq_complete(+n: Nat, a: Word(n), -b: Word(n), same: {a == b : Word(n)}) ->
    {Cmp.is_eq(Word.cmp(n, a, b)) == True{} : Bool}:
  %same : {Cmp.is_eq(Word.cmp(n, a, _)) == True{} : Bool}
  cmp_truth(Word.cmp(n, a, a), word_cmp_refl(n, a))

def cmp_impl_bridge(c: Cmp) -> {A.is_equal(c) == Cmp.is_eq(c) : Bool}:
  match c:
    case LT{}:
      {==}
    case EQ{}:
      {==}
    case GT{}:
      {==}

def impl_cmp_sound(c: Cmp, yes: {A.is_equal(c) == True{} : Bool}) -> {Cmp.is_eq(c) == True{} : Bool}:
  %cmp_impl_bridge(c) : {_ == True{} : Bool}
  yes

def impl_cmp_complete(c: Cmp, yes: {Cmp.is_eq(c) == True{} : Bool}) -> {A.is_equal(c) == True{} : Bool}:
  %Equal.sym(Bool, A.is_equal(c), Cmp.is_eq(c), cmp_impl_bridge(c)) : {_ == True{} : Bool}
  yes

def tile_eq_sound(a: T.TileId, b: T.TileId, yes: {A.tile_equal(a, b) == True{} : Bool}) ->
    {a == b : T.TileId}:
  T.TileId{+x} = a
  T.TileId{+y} = b
  Equal.cong(Word(64n), T.TileId, w => T.TileId{w}, x, y,
    word_eq_sound(64n, x, y, impl_cmp_sound(Word.cmp(64n, x, y), yes)))

def tile_self(a: T.TileId) -> {A.tile_equal(a, a) == True{} : Bool}:
  T.TileId{+x} = a
  impl_cmp_complete(Word.cmp(64n, x, x), cmp_truth(Word.cmp(64n, x, x), word_cmp_refl(64n, x)))

def tile_eq_complete(a: T.TileId, -b: T.TileId, same: {a == b : T.TileId}) ->
    {A.tile_equal(a, b) == True{} : Bool}:
  %same : {A.tile_equal(a, _) == True{} : Bool}
  tile_self(a)

def tile_equality(+a: T.TileId, +b: T.TileId) -> S.TileEquality(a, b):
  (yes => tile_eq_sound(a, b, yes), same => tile_eq_complete(a, b, same))

def and_sound(a: Bool, b: Bool, yes: {Bool.and(a, b) == True{} : Bool}) ->
    Pair({a == True{} : Bool}, {b == True{} : Bool}):
  match a b:
    case True{} True{}:
      ({==}, {==})
    case True{} False{}:
      Empty.absurd(Pair({True{} == True{} : Bool}, {False{} == True{} : Bool}), N.false_not_true(yes))
    case False{} True{}:
      Empty.absurd(Pair({False{} == True{} : Bool}, {True{} == True{} : Bool}), N.false_not_true(yes))
    case False{} False{}:
      Empty.absurd(Pair({False{} == True{} : Bool}, {False{} == True{} : Bool}), N.false_not_true(yes))

def and_intro(-a: Bool, -b: Bool, yes_a: {a == True{} : Bool}, yes_b: {b == True{} : Bool}) ->
    {Bool.and(a, b) == True{} : Bool}:
  %Equal.sym(Bool, a, True{}, yes_a) : {Bool.and(_, b) == True{} : Bool}
  yes_b

def and3_attach(-a: Bool, -b: Bool, -c: Bool, left: Pair({a == True{} : Bool}, {b == True{} : Bool}),
    right: {c == True{} : Bool}) -> Pair({a == True{} : Bool}, Pair({b == True{} : Bool}, {c == True{} : Bool})):
  (x, y) = left
  (x, (y, right))

def and3_parts(a: Bool, b: Bool, -c: Bool, both: Pair({Bool.and(a, b) == True{} : Bool}, {c == True{} : Bool})) ->
    Pair({a == True{} : Bool}, Pair({b == True{} : Bool}, {c == True{} : Bool})):
  (left, right) = both
  and3_attach(a, b, c, and_sound(a, b, left), right)

def and3_sound(+a: Bool, +b: Bool, c: Bool, both: {Bool.and(Bool.and(a, b), c) == True{} : Bool}) ->
    Pair({a == True{} : Bool}, Pair({b == True{} : Bool}, {c == True{} : Bool})):
  and3_parts(a, b, c, and_sound(Bool.and(a, b), c, both))

def bytes_cons_eq(-x: Word(8n), -y: Word(8n), -a: List<&2, Word(8n)>, -b: List<&2, Word(8n)>,
    h: {x == y : Word(8n)}, t: {a == b : List<&2, Word(8n)>}) ->
    {Con{x, a} == Con{y, b} : List<&2, Word(8n)>}:
  %h : {Con{x, a} == Con{_, b} : List<&2, Word(8n)>}
  %t : {Con{x, a} == Con{x, _} : List<&2, Word(8n)>}
  {==}

def join_bytes_step(+x: Word(8n), +y: Word(8n), -a: List<&2, Word(8n)>, -b: List<&2, Word(8n)>,
    parts: Pair({A.is_equal(Word.cmp(8n, x, y)) == True{} : Bool}, {A.octets_equal(a, b) == True{} : Bool}),
    tail: {A.octets_equal(a, b) == True{} : Bool} -> {a == b : List<&2, Word(8n)>}) ->
    {Con{x, a} == Con{y, b} : List<&2, Word(8n)>}:
  (h, t) = parts
  bytes_cons_eq(x, y, a, b,
    word_eq_sound(8n, x, y, impl_cmp_sound(Word.cmp(8n, x, y), h)), tail(t))

def octets_sound(a: List<&2, Word(8n)>, b: List<&2, Word(8n)>,
    yes: {A.octets_equal(a, b) == True{} : Bool}) -> {a == b : List<&2, Word(8n)>}:
  match a b:
    case Nil{} Nil{}:
      {==}
    case Nil{} Con{y, more}:
      Empty.absurd({Nil{} == Con{y, more} : List<&2, Word(8n)>}, N.false_not_true(yes))
    case Con{x, xs} Nil{}:
      Empty.absurd({Con{x, xs} == Nil{} : List<&2, Word(8n)>}, N.false_not_true(yes))
    case Con{+x, +xs} Con{+y, +ys}:
      join_bytes_step(x, y, xs, ys,
        and_sound(A.is_equal(Word.cmp(8n, x, y)), A.octets_equal(xs, ys), yes),
        pass => octets_sound(xs, ys, pass))

def impl_word_refl(+n: Nat, +x: Word(n)) -> {A.is_equal(Word.cmp(n, x, x)) == True{} : Bool}:
  impl_cmp_complete(Word.cmp(n, x, x), cmp_truth(Word.cmp(n, x, x), word_cmp_refl(n, x)))

def octets_self(a: List<&2, Word(8n)>) -> {A.octets_equal(a, a) == True{} : Bool}:
  match a:
    case Nil{}:
      {==}
    case Con{x, xs}:
      and_intro(A.is_equal(Word.cmp(8n, x, x)), A.octets_equal(xs, xs),
        impl_word_refl(8n, x), octets_self(xs))

def frame_cong(-w: List<&2, Word(8n)>, -v: List<&2, Word(8n)>,
    -x: Word(64n), -y: Word(64n), -s: List<&2, Word(8n)>, -t: List<&2, Word(8n)>,
    world: {w == v : List<&2, Word(8n)>}, map: {x == y : Word(64n)},
    snap: {s == t : List<&2, Word(8n)>}) ->
    {T.Frame{w, T.MapId{x}, s} == T.Frame{v, T.MapId{y}, t} : T.Frame}:
  %world : {T.Frame{w, T.MapId{x}, s} == T.Frame{_, T.MapId{y}, t} : T.Frame}
  %map : {T.Frame{w, T.MapId{x}, s} == T.Frame{w, T.MapId{_}, t} : T.Frame}
  %snap : {T.Frame{w, T.MapId{x}, s} == T.Frame{w, T.MapId{x}, _} : T.Frame}
  {==}

def assemble_frame(w: List<&2, Word(8n)>, v: List<&2, Word(8n)>,
    +x: Word(64n), +y: Word(64n), s: List<&2, Word(8n)>, t: List<&2, Word(8n)>,
    parts: Pair({A.octets_equal(w, v) == True{} : Bool},
      Pair({A.is_equal(Word.cmp(64n, x, y)) == True{} : Bool}, {A.octets_equal(s, t) == True{} : Bool}))) ->
    {T.Frame{w, T.MapId{x}, s} == T.Frame{v, T.MapId{y}, t} : T.Frame}:
  (world, (map, snapshot)) = parts
  frame_cong(w, v, x, y, s, t, octets_sound(w, v, world),
    word_eq_sound(64n, x, y, impl_cmp_sound(Word.cmp(64n, x, y), map)), octets_sound(s, t, snapshot))

def frame_eq_sound(a: T.Frame, b: T.Frame, yes: {A.frame_equal(a, b) == True{} : Bool}) -> {a == b : T.Frame}:
  T.Frame{+w, T.MapId{+x}, +s} = a
  T.Frame{+v, T.MapId{+y}, +t} = b
  assemble_frame(w, v, x, y, s, t,
    and3_sound(A.octets_equal(w, v), A.is_equal(Word.cmp(64n, x, y)), A.octets_equal(s, t), yes))

def frame_self(f: T.Frame) -> {A.frame_equal(f, f) == True{} : Bool}:
  T.Frame{w, T.MapId{x}, s} = f
  and_intro(Bool.and(A.octets_equal(w, w), A.is_equal(Word.cmp(64n, x, x))), A.octets_equal(s, s),
    and_intro(A.octets_equal(w, w), A.is_equal(Word.cmp(64n, x, x)), octets_self(w), impl_word_refl(64n, x)),
    octets_self(s))

def frame_eq_complete(a: T.Frame, -b: T.Frame, same: {a == b : T.Frame}) ->
    {A.frame_equal(a, b) == True{} : Bool}:
  %same : {A.frame_equal(a, _) == True{} : Bool}
  frame_self(a)

def frame_equality(+a: T.Frame, +b: T.Frame) -> S.FrameEquality(a, b):
  (yes => frame_eq_sound(a, b, yes), same => frame_eq_complete(a, b, same))

def address_equality() -> S.AddressEquality():
  (a => b => frame_equality(a, b), a => b => tile_equality(a, b))
