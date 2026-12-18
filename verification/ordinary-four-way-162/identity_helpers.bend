import Base
import ./port.bend as P

# Generic structural Word/Bool proof block adapted from the accepted
# coplanar identity proof (f8efc97d…). No project proof is imported.
def false_is_unit(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def false_not_true(e: {False{} == True{} : Bool}) -> Empty:
  %e : false_is_unit(_)
  Unit{}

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
      Empty.absurd({False{} == True{} : Bool}, false_not_true(yes))
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, false_not_true(yes))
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
      Empty.absurd(Pair({a == b : Bool}, {LT{} == EQ{} : Cmp}), false_not_true(yes))
    case EQ{}:
      (bit_eq_sound(a, b, yes), {==})
    case GT{}:
      Empty.absurd(Pair({a == b : Bool}, {GT{} == EQ{} : Cmp}), false_not_true(yes))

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
def and_sound(a: Bool, b: Bool, yes: {Bool.and(a, b) == True{} : Bool}) ->
    Pair({a == True{} : Bool}, {b == True{} : Bool}):
  match a b:
    case True{} True{}:
      ({==}, {==})
    case True{} False{}:
      Empty.absurd(Pair({True{} == True{} : Bool}, {False{} == True{} : Bool}), false_not_true(yes))
    case False{} True{}:
      Empty.absurd(Pair({False{} == True{} : Bool}, {True{} == True{} : Bool}), false_not_true(yes))
    case False{} False{}:
      Empty.absurd(Pair({False{} == True{} : Bool}, {False{} == True{} : Bool}), false_not_true(yes))

def and_intro(-a: Bool, -b: Bool, yes_a: {a == True{} : Bool}, yes_b: {b == True{} : Bool}) ->
    {Bool.and(a, b) == True{} : Bool}:
  %Equal.sym(Bool, a, True{}, yes_a) : {Bool.and(_, b) == True{} : Bool}
  yes_b

# A proof-only module. The application and pure port supply the records;
# no declaration or implementation is changed here.

def axis_sound(a: U32, b: U32, yes: {U32.is_eq(a, b) == True{} : Bool}) ->
    {a == b : U32}:
  U32{+x} = a
  U32{+y} = b
  Equal.cong(Word(32n), U32, w => U32{w}, x, y, word_eq_sound(32n, x, y, yes))

def axis_self(a: U32) -> {U32.is_eq(a, a) == True{} : Bool}:
  U32{+x} = a
  cmp_truth(Word.cmp(32n, x, x), word_cmp_refl(32n, x))

def tile_sound(a: P.TileId, b: P.TileId, yes: {P.same_tile(a, b) == True{} : Bool}) ->
    {a == b : P.TileId}:
  P.TileId{+x} = a
  P.TileId{+y} = b
  Equal.cong(Word(64n), P.TileId, w => P.TileId{w}, x, y,
    word_eq_sound(64n, x, y, yes))

def tile_self(a: P.TileId) -> {P.same_tile(a, a) == True{} : Bool}:
  P.TileId{+x} = a
  cmp_truth(Word.cmp(64n, x, x), word_cmp_refl(64n, x))

def tile_complete(a: P.TileId, -b: P.TileId, eq: {a == b : P.TileId}) ->
    {P.same_tile(a, b) == True{} : Bool}:
  %eq : {P.same_tile(a, _) == True{} : Bool}
  tile_self(a)

def sites_inject(-x: U32, -z: U32, -u: U32, -v: U32,
    a: {x == u : U32}, b: {z == v : U32}) ->
    {P.Site{x, z} == P.Site{u, v} : P.Site}:
  %a : {P.Site{x, z} == P.Site{_, v} : P.Site}
  %b : {P.Site{x, z} == P.Site{x, _} : P.Site}
  {==}

def site_from_parts(+x: U32, +z: U32, +u: U32, +v: U32,
    parts: Pair({U32.is_eq(x, u) == True{} : Bool}, {U32.is_eq(z, v) == True{} : Bool})) ->
    {P.Site{x, z} == P.Site{u, v} : P.Site}:
  (ex, ez) = parts
  sites_inject(x, z, u, v, axis_sound(x, u, ex), axis_sound(z, v, ez))

def site_sound(a: P.Site, b: P.Site, yes: {P.same_site(a, b) == True{} : Bool}) ->
    {a == b : P.Site}:
  P.Site{+x, +z} = a
  P.Site{+u, +v} = b
  site_from_parts(x, z, u, v, and_sound(U32.is_eq(x, u), U32.is_eq(z, v), yes))

def site_self(a: P.Site) -> {P.same_site(a, a) == True{} : Bool}:
  P.Site{+x, +z} = a
  and_intro(U32.is_eq(x, x), U32.is_eq(z, z), axis_self(x), axis_self(z))

def site_complete(a: P.Site, -b: P.Site, eq: {a == b : P.Site}) ->
    {P.same_site(a, b) == True{} : Bool}:
  %eq : {P.same_site(a, _) == True{} : Bool}
  site_self(a)

def keys_inject(-u: P.TileId, -v: P.TileId, -a: P.TileId, -b: P.TileId,
    both_from: {u == a : P.TileId}, both_to: {v == b : P.TileId}) ->
    {P.Neighbor{u, v} == P.Neighbor{a, b} : P.Key}:
  %both_from : {P.Neighbor{u, v} == P.Neighbor{_, b} : P.Key}
  %both_to : {P.Neighbor{u, v} == P.Neighbor{u, _} : P.Key}
  {==}

def key_from_parts(+u: P.TileId, +v: P.TileId, +x: P.TileId, +z: P.TileId,
    parts: Pair({P.same_tile(u, x) == True{} : Bool}, {P.same_tile(v, z) == True{} : Bool})) ->
    {P.Neighbor{u, v} == P.Neighbor{x, z} : P.Key}:
  (from_eq, to_eq) = parts
  keys_inject(u, v, x, z, tile_sound(u, x, from_eq), tile_sound(v, z, to_eq))

def key_sound(a: P.Key, b: P.Key, yes: {P.same_key(a, b) == True{} : Bool}) ->
    {a == b : P.Key}:
  P.Neighbor{+u, +v} = a
  P.Neighbor{+x, +z} = b
  key_from_parts(u, v, x, z, and_sound(P.same_tile(u, x), P.same_tile(v, z), yes))

def key_self(a: P.Key) -> {P.same_key(a, a) == True{} : Bool}:
  P.Neighbor{+u, +v} = a
  and_intro(P.same_tile(u, u), P.same_tile(v, v), tile_self(u), tile_self(v))

def key_complete(a: P.Key, -b: P.Key, eq: {a == b : P.Key}) ->
    {P.same_key(a, b) == True{} : Bool}:
  %eq : {P.same_key(a, _) == True{} : Bool}
  key_self(a)
