import Base
import ./arithmetic.bend as A
import ./axis.bend as X
import ./clamp.bend as C
import ./contact.bend as M
import ./contact_spec.bend as S
import ./entry.bend as E
import ./events.bend as B
import ./midpoint.bend as I
import ./motion.bend as D

def flat(p: Nat, u: Nat, lo: Nat, span: Nat, w: Nat) -> Bool:
  S.within(Nat.add(p, u), Nat.double(1n+w), lo, span)

def tall(p: Nat, u: Nat, lo: Nat, span: Nat, +h: Nat) -> Bool:
  S.within(Nat.add(1n+h, Nat.add(p, u)), 1n+h, lo, span)

def fixed(+p: Nat, +lo: Nat, +k: Nat, +a: Nat) ->
    {E.choose(C.window(Nat.add(p, p), lo, k, a), 0n) == X.cut(p, p, lo, k, a) : Maybe<&2, Nat>}:
  %I.still(p, lo, k, a) : {E.choose(_, 0n) == X.cut(p, p, lo, k, a) : Maybe<&2, Nat>}
  X.still(p, lo, k, a)

def fixed_flat(+p: Nat, +lo: Nat, +span: Nat, +w: Nat) ->
    {E.choose(flat(p, p, lo, span, w), 0n) == X.cut(p, p, lo, Nat.add(span, 1n+w), w) : Maybe<&2, Nat>}:
  %C.horizontal(Nat.add(p, p), lo, span, w) :
    {E.choose(_, 0n) == X.cut(p, p, lo, Nat.add(span, 1n+w), w) : Maybe<&2, Nat>}
  fixed(p, lo, Nat.add(span, 1n+w), w)

def fixed_tall(+p: Nat, +lo: Nat, +span: Nat, +h: Nat) ->
    {E.choose(tall(p, p, lo, span, h), 0n) == X.cut(p, p, lo, Nat.add(span, 0n), h) : Maybe<&2, Nat>}:
  %C.vertical(Nat.add(p, p), lo, span, h) :
    {E.choose(_, 0n) == X.cut(p, p, lo, Nat.add(span, 0n), h) : Maybe<&2, Nat>}
  fixed(p, lo, Nat.add(span, 0n), h)

def step_flat(+p: Nat, +q: Nat, +lo: Nat, +span: Nat, +w: Nat) ->
    {E.tick(flat(p, S.towards(p, q), lo, span, w), D.left(p, q),
      X.cut(S.towards(p, q), q, lo, Nat.add(span, 1n+w), w)) ==
      X.cut(p, q, lo, Nat.add(span, 1n+w), w) : Maybe<&2, Nat>}:
  +k = Nat.add(span, 1n+w)
  +u = S.towards(p, q)
  %C.horizontal(Nat.add(p, u), lo, span, w) :
    {E.tick(_, D.left(p, q), X.cut(u, q, lo, k, w)) == X.cut(p, q, lo, k, w) : Maybe<&2, Nat>}
  D.axis(p, q, lo, k, w)

def step_tall(+p: Nat, +q: Nat, +lo: Nat, +span: Nat, +h: Nat) ->
    {E.tick(tall(p, S.towards(p, q), lo, span, h), D.left(p, q),
      X.cut(S.towards(p, q), q, lo, Nat.add(span, 0n), h)) ==
      X.cut(p, q, lo, Nat.add(span, 0n), h) : Maybe<&2, Nat>}:
  +k = Nat.add(span, 0n)
  +u = S.towards(p, q)
  %C.vertical(Nat.add(p, u), lo, span, h) :
    {E.tick(_, D.left(p, q), X.cut(u, q, lo, k, h)) == X.cut(p, q, lo, k, h) : Maybe<&2, Nat>}
  D.axis(p, q, lo, k, h)

# The two fixed axes can rule the solid out, but never add distance.
def lock(ok: Bool, gap: Maybe<&2, Nat>, r: Nat, t: Nat) -> M.Answer:
  match ok gap:
    case False{} _:
      M.Clear{}
    case True{} None{}:
      M.Clear{}
    case True{} Some{d}:
      M.Blocked{0n, d, r, t}

def active(on: Bool, ok: Bool, n: Nat, tail: Maybe<&2, Nat>, -r: Nat, -t: Nat) ->
    {B.tick(B.at(on && ok, r, t), n, lock(ok, tail, r, t)) == lock(ok, E.tick(on, n, tail), r, t) : M.Answer}:
  match on ok n tail:
    case False{} False{} 0n _:
      {==}
    case False{} False{} 1n+_ _:
      {==}
    case False{} True{} 0n _:
      {==}
    case False{} True{} 1n+_ None{}:
      {==}
    case False{} True{} 1n+_ Some{_}:
      {==}
    case True{} False{} 0n _:
      {==}
    case True{} False{} 1n+_ _:
      {==}
    case True{} True{} _ _:
      {==}

def lock_x(g: Maybe<&2, Nat>, y: Bool, z: Bool, -r: Nat, -t: Nat) ->
    {lock(y && z, g, r, t) == M.contact(g, E.choose(y, 0n), E.choose(z, 0n), 0n, r, t) : M.Answer}:
  match g y z:
    case None{} False{} _:
      {==}
    case None{} True{} False{}:
      {==}
    case None{} True{} True{}:
      {==}
    case Some{_} False{} _:
      {==}
    case Some{_} True{} False{}:
      {==}
    case Some{d} True{} True{}:
      %A.zero(d) : {M.Blocked{0n, _, r, t} == M.Blocked{0n, Nat.add(d, 0n), r, t} : M.Answer}
      {==}

def lock_y(g: Maybe<&2, Nat>, x: Bool, z: Bool, -r: Nat, -t: Nat) ->
    {lock(x && z, g, r, t) == M.contact(E.choose(x, 0n), g, E.choose(z, 0n), 0n, r, t) : M.Answer}:
  match g x z:
    case None{} False{} _:
      {==}
    case None{} True{} False{}:
      {==}
    case None{} True{} True{}:
      {==}
    case Some{_} False{} _:
      {==}
    case Some{_} True{} False{}:
      {==}
    case Some{d} True{} True{}:
      %A.zero(d) : {M.Blocked{0n, _, r, t} == M.Blocked{0n, Nat.add(d, 0n), r, t} : M.Answer}
      {==}

def lock_z(g: Maybe<&2, Nat>, x: Bool, y: Bool, -r: Nat, -t: Nat) ->
    {lock(x && y, g, r, t) == M.contact(E.choose(x, 0n), E.choose(y, 0n), g, 0n, r, t) : M.Answer}:
  match g x y:
    case _ False{} _:
      {==}
    case _ True{} False{}:
      {==}
    case None{} True{} True{}:
      {==}
    case Some{_} True{} True{}:
      {==}

def x_first(x: Bool, y: Bool, -z: Bool) -> {(x && (y && z)) == (x && y && z) : Bool}:
  match x:
    case False{}:
      {==}
    case True{}:
      {==}

def along_x(+x: Bool, +y: Bool, +z: Bool, +n: Nat, +tail: Maybe<&2, Nat>, -r: Nat, -t: Nat,
    -ux: Maybe<&2, Nat>, -uy: Maybe<&2, Nat>, -uz: Maybe<&2, Nat>,
    moving: {E.tick(x, n, tail) == ux : Maybe<&2, Nat>},
    fixed1: {E.choose(y, 0n) == uy : Maybe<&2, Nat>},
    fixed2: {E.choose(z, 0n) == uz : Maybe<&2, Nat>}) ->
    {B.tick(B.at(x && y && z, r, t), n, M.contact(tail, uy, uz, 0n, r, t)) ==
      M.contact(ux, uy, uz, 0n, r, t) : M.Answer}:
  -on = B.at(x && y && z, r, t)
  -hit = E.tick(x, n, tail)
  %moving : {B.tick(on, n, M.contact(tail, uy, uz, 0n, r, t)) ==
    M.contact(_, uy, uz, 0n, r, t) : M.Answer}
  %fixed1 : {B.tick(on, n, M.contact(tail, _, uz, 0n, r, t)) ==
    M.contact(hit, _, uz, 0n, r, t) : M.Answer}
  %fixed2 : {B.tick(on, n, M.contact(tail, E.choose(y, 0n), _, 0n, r, t)) ==
    M.contact(hit, E.choose(y, 0n), _, 0n, r, t) : M.Answer}
  %lock_x(tail, y, z, r, t) : {B.tick(on, n, _) ==
    M.contact(hit, E.choose(y, 0n), E.choose(z, 0n), 0n, r, t) : M.Answer}
  %lock_x(E.tick(x, n, tail), y, z, r, t) : {B.tick(on, n, lock(y && z, tail, r, t)) == _ : M.Answer}
  %x_first(x, y, z) : {B.tick(B.at(_, r, t), n, lock(y && z, tail, r, t)) ==
    lock(y && z, hit, r, t) : M.Answer}
  active(x, y && z, n, tail, r, t)

def y_first(x: Bool, y: Bool, -z: Bool) -> {(y && (x && z)) == (x && y && z) : Bool}:
  match x y:
    case False{} False{}:
      {==}
    case False{} True{}:
      {==}
    case True{} _:
      {==}

def along_y(+x: Bool, +y: Bool, +z: Bool, +n: Nat, +tail: Maybe<&2, Nat>, -r: Nat, -t: Nat,
    -ux: Maybe<&2, Nat>, -uy: Maybe<&2, Nat>, -uz: Maybe<&2, Nat>,
    moving: {E.tick(y, n, tail) == uy : Maybe<&2, Nat>},
    fixed1: {E.choose(x, 0n) == ux : Maybe<&2, Nat>},
    fixed2: {E.choose(z, 0n) == uz : Maybe<&2, Nat>}) ->
    {B.tick(B.at(x && y && z, r, t), n, M.contact(ux, tail, uz, 0n, r, t)) ==
      M.contact(ux, uy, uz, 0n, r, t) : M.Answer}:
  -on = B.at(x && y && z, r, t)
  -hit = E.tick(y, n, tail)
  %moving : {B.tick(on, n, M.contact(ux, tail, uz, 0n, r, t)) ==
    M.contact(ux, _, uz, 0n, r, t) : M.Answer}
  %fixed1 : {B.tick(on, n, M.contact(_, tail, uz, 0n, r, t)) ==
    M.contact(_, hit, uz, 0n, r, t) : M.Answer}
  %fixed2 : {B.tick(on, n, M.contact(E.choose(x, 0n), tail, _, 0n, r, t)) ==
    M.contact(E.choose(x, 0n), hit, _, 0n, r, t) : M.Answer}
  %lock_y(tail, x, z, r, t) : {B.tick(on, n, _) ==
    M.contact(E.choose(x, 0n), hit, E.choose(z, 0n), 0n, r, t) : M.Answer}
  %lock_y(E.tick(y, n, tail), x, z, r, t) : {B.tick(on, n, lock(x && z, tail, r, t)) == _ : M.Answer}
  %y_first(x, y, z) : {B.tick(B.at(_, r, t), n, lock(x && z, tail, r, t)) ==
    lock(x && z, hit, r, t) : M.Answer}
  active(y, x && z, n, tail, r, t)

def z_first(x: Bool, y: Bool, z: Bool) -> {(z && (x && y)) == (x && y && z) : Bool}:
  %X.swap(z, x && y) : {(z && (x && y)) == _ : Bool}
  {==}

def along_z(+x: Bool, +y: Bool, +z: Bool, +n: Nat, +tail: Maybe<&2, Nat>, -r: Nat, -t: Nat,
    -ux: Maybe<&2, Nat>, -uy: Maybe<&2, Nat>, -uz: Maybe<&2, Nat>,
    moving: {E.tick(z, n, tail) == uz : Maybe<&2, Nat>},
    fixed1: {E.choose(x, 0n) == ux : Maybe<&2, Nat>},
    fixed2: {E.choose(y, 0n) == uy : Maybe<&2, Nat>}) ->
    {B.tick(B.at(x && y && z, r, t), n, M.contact(ux, uy, tail, 0n, r, t)) ==
      M.contact(ux, uy, uz, 0n, r, t) : M.Answer}:
  -on = B.at(x && y && z, r, t)
  -hit = E.tick(z, n, tail)
  %moving : {B.tick(on, n, M.contact(ux, uy, tail, 0n, r, t)) ==
    M.contact(ux, uy, _, 0n, r, t) : M.Answer}
  %fixed1 : {B.tick(on, n, M.contact(_, uy, tail, 0n, r, t)) ==
    M.contact(_, uy, hit, 0n, r, t) : M.Answer}
  %fixed2 : {B.tick(on, n, M.contact(E.choose(x, 0n), _, tail, 0n, r, t)) ==
    M.contact(E.choose(x, 0n), _, hit, 0n, r, t) : M.Answer}
  %lock_z(tail, x, y, r, t) : {B.tick(on, n, _) ==
    M.contact(E.choose(x, 0n), E.choose(y, 0n), hit, 0n, r, t) : M.Answer}
  %lock_z(E.tick(z, n, tail), x, y, r, t) : {B.tick(on, n, lock(x && y, tail, r, t)) == _ : M.Answer}
  %z_first(x, y, z) : {B.tick(B.at(_, r, t), n, lock(x && y, tail, r, t)) ==
    lock(x && y, hit, r, t) : M.Answer}
  active(z, x && y, n, tail, r, t)
