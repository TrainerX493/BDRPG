import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_semantics.bend as S
import ./proof_support_identity.bend as F
import ./proof_support_nat.bend as N
import ./proof_canonical_adjacency.bend as J
import ./proof_canonical_integer.bend as K

def delta(a: T.Signed, b: T.Signed) -> T.Rat:
  A.minus(A.of_signed(b), A.of_signed(a))

def Cross(a: T.Signed, b: T.Signed, c: T.Signed, d: T.Signed) -> Type:
  Or(Pair({A.eq(delta(a, b), A.nat(1n)) == True{} : Bool}, {A.eq(delta(c, d), A.nat(0n)) == True{} : Bool}),
    Or(Pair({A.eq(delta(a, b), A.negative(A.nat(1n))) == True{} : Bool}, {A.eq(delta(c, d), A.nat(0n)) == True{} : Bool}),
      Or(Pair({A.eq(delta(a, b), A.nat(0n)) == True{} : Bool}, {A.eq(delta(c, d), A.nat(1n)) == True{} : Bool}),
         Pair({A.eq(delta(a, b), A.nat(0n)) == True{} : Bool}, {A.eq(delta(c, d), A.negative(A.nat(1n))) == True{} : Bool}))))

def Coordinates(p: T.RectPair) -> Type:
  T.RectPair{_, T.FloorRow{a, x, z, h}, T.FloorRow{b, u, v, y}, _, _, _} = p
  Pair({Bool.not(A.tile_equal(a, b)) == True{} : Bool},
    Pair({A.eq(A.of_signed(h), A.of_signed(y)) == True{} : Bool}, Cross(x, u, z, v)))

def choose_or(a: Bool, +b: Bool, pass: {(a || b) == True{} : Bool}) ->
    Or({a == True{} : Bool}, {b == True{} : Bool}):
  match a:
    case True{}:
      Inl{{==}}
    case False{}:
      Inr{pass}

def choose_x(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed,
    result: Or({A.eq(delta(a, b), A.nat(1n)) == True{} : Bool},
               {A.eq(delta(a, b), A.negative(A.nat(1n))) == True{} : Bool}),
    still: {A.eq(delta(c, d), A.nat(0n)) == True{} : Bool}) -> Cross(a, b, c, d):
  match result:
    case Inl{yes}:
      Inl{(yes, still)}
    case Inr{yes}:
      Inr{Inl{(yes, still)}}

def choose_z(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed,
    result: Or({A.eq(delta(c, d), A.nat(1n)) == True{} : Bool},
               {A.eq(delta(c, d), A.negative(A.nat(1n))) == True{} : Bool}),
    still: {A.eq(delta(a, b), A.nat(0n)) == True{} : Bool}) -> Cross(a, b, c, d):
  match result:
    case Inl{yes}:
      Inr{Inr{Inl{(still, yes)}}}
    case Inr{yes}:
      Inr{Inr{Inr{(still, yes)}}}

def x_pair(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed,
    pass: Pair({I.one_step(delta(a, b)) == True{} : Bool}, {A.eq(delta(c, d), A.nat(0n)) == True{} : Bool})) ->
    Cross(a, b, c, d):
  (along, fixed) = pass
  choose_x(a, b, c, d, choose_or(A.eq(delta(a, b), A.nat(1n)), A.eq(delta(a, b), A.negative(A.nat(1n))), along), fixed)

def z_pair(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed,
    pass: Pair({A.eq(delta(a, b), A.nat(0n)) == True{} : Bool}, {I.one_step(delta(c, d)) == True{} : Bool})) ->
    Cross(a, b, c, d):
  (fixed, along) = pass
  choose_z(a, b, c, d, choose_or(A.eq(delta(c, d), A.nat(1n)), A.eq(delta(c, d), A.negative(A.nat(1n))), along), fixed)

def cardinal(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed,
    which: Or({(I.one_step(delta(a, b)) && A.eq(delta(c, d), A.nat(0n))) == True{} : Bool},
              {(A.eq(delta(a, b), A.nat(0n)) && I.one_step(delta(c, d))) == True{} : Bool})) ->
    Cross(a, b, c, d):
  match which:
    case Inl{yes}:
      x_pair(a, b, c, d, F.and_sound(I.one_step(delta(a, b)), A.eq(delta(c, d), A.nat(0n)), yes))
    case Inr{yes}:
      z_pair(a, b, c, d, F.and_sound(A.eq(delta(a, b), A.nat(0n)), I.one_step(delta(c, d)), yes))

def cardinal_components(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed,
    which: {((I.one_step(delta(a, b)) && A.eq(delta(c, d), A.nat(0n))) ||
             (A.eq(delta(a, b), A.nat(0n)) && I.one_step(delta(c, d)))) == True{} : Bool}) -> Cross(a, b, c, d):
  cardinal(a, b, c, d, choose_or(I.one_step(delta(a, b)) && A.eq(delta(c, d), A.nat(0n)),
    A.eq(delta(a, b), A.nat(0n)) && I.one_step(delta(c, d)), which))

def unpack(+a: T.TileId, +b: T.TileId, +x: T.Signed, +z: T.Signed, +h: T.Signed,
    +u: T.Signed, +v: T.Signed, +y: T.Signed,
    facts: Pair({Bool.not(A.tile_equal(a, b)) == True{} : Bool},
      Pair({A.eq(A.of_signed(h), A.of_signed(y)) == True{} : Bool},
        {((I.one_step(delta(x, u)) && A.eq(delta(z, v), A.nat(0n))) ||
          (A.eq(delta(x, u), A.nat(0n)) && I.one_step(delta(z, v)))) == True{} : Bool}))) ->
    Pair({Bool.not(A.tile_equal(a, b)) == True{} : Bool},
      Pair({A.eq(A.of_signed(h), A.of_signed(y)) == True{} : Bool}, Cross(x, u, z, v))):
  (different, (level, steps)) = facts
  (different, (level, cardinal_components(x, u, z, v, steps)))

def from_plain(p: T.RectPair, good: {I.plain_pair(p) == True{} : Bool}) -> Coordinates(p):
  T.RectPair{_, T.FloorRow{+a, +x, +z, +h}, T.FloorRow{+b, +u, +v, +y}, _, _, _} = p
  unpack(a, b, x, z, h, u, v, y, F.and3_sound(Bool.not(A.tile_equal(a, b)), A.eq(A.of_signed(h), A.of_signed(y)),
     (I.one_step(delta(x, u)) && A.eq(delta(z, v), A.nat(0n))) ||
       (A.eq(delta(x, u), A.nat(0n)) && I.one_step(delta(z, v))), good))

def coords_from_adjacent(+p: T.RectPair, yes: {S.adjacent_pair(p) == True{} : Bool}) -> Coordinates(p):
  from_plain(p, Equal.trans(Bool, I.plain_pair(p), S.adjacent_pair(p), True{},
    Equal.sym(Bool, S.adjacent_pair(p), I.plain_pair(p), J.adjacency(p)), yes))

def coords_from_valid(+p: T.RectPair, yes: {S.valid_pair(p) == True{} : Bool}) -> Coordinates(p):
  coords_from_adjacent(p,
    Pair.snd({S.body_fits(p) == True{} : Bool}, {S.adjacent_pair(p) == True{} : Bool},
      F.and_sound(S.body_fits(p), S.adjacent_pair(p), yes)))

