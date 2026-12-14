import Base
import ./arithmetic.bend as A
import ./arms.bend as F
import ./axis.bend as X
import ./contact.bend as M
import ./contact_spec.bend as S
import ./events.bend as B
import ./motion.bend as D

def advance_x(+x: Nat, +y: Nat, +z: Nat, -u: Nat) ->
    {M.Point{S.towards(x, u), y, z} == S.advance(M.Point{x, y, z}, M.Point{u, y, z}) : M.Point}:
  %D.fixed(y) : {M.Point{S.towards(x, u), _, z} ==
    S.advance(M.Point{x, y, z}, M.Point{u, y, z}) : M.Point}
  %D.fixed(z) : {M.Point{S.towards(x, u), S.towards(y, y), _} ==
    S.advance(M.Point{x, y, z}, M.Point{u, y, z}) : M.Point}
  {==}

def advance_y(+x: Nat, +y: Nat, +z: Nat, -u: Nat) ->
    {M.Point{x, S.towards(y, u), z} == S.advance(M.Point{x, y, z}, M.Point{x, u, z}) : M.Point}:
  %D.fixed(x) : {M.Point{_, S.towards(y, u), z} == S.advance(M.Point{x, y, z}, M.Point{x, u, z}) : M.Point}
  %D.fixed(z) : {M.Point{S.towards(x, x), S.towards(y, u), _} ==
    S.advance(M.Point{x, y, z}, M.Point{x, u, z}) : M.Point}
  {==}

def advance_z(+x: Nat, +y: Nat, +z: Nat, -u: Nat) ->
    {M.Point{x, y, S.towards(z, u)} == S.advance(M.Point{x, y, z}, M.Point{x, y, u}) : M.Point}:
  %D.fixed(x) : {M.Point{_, y, S.towards(z, u)} == S.advance(M.Point{x, y, z}, M.Point{x, y, u}) : M.Point}
  %D.fixed(y) : {M.Point{S.towards(x, x), _, S.towards(z, u)} ==
    S.advance(M.Point{x, y, z}, M.Point{x, y, u}) : M.Point}
  {==}

def length_x(x: Nat, y: Nat, z: Nat, u: Nat) ->
    {S.distance(x, u) == S.length(M.Point{x, y, z}, M.Point{u, y, z}) : Nat}:
  -dx = S.distance(x, u)
  -rhs = S.length(M.Point{x, y, z}, M.Point{u, y, z})
  %A.zero(S.distance(x, u)) : {_ == rhs : Nat}
  %D.stationary(y) : {Nat.add(dx, Nat.add(_, 0n)) == rhs : Nat}
  %D.stationary(z) : {Nat.add(dx, Nat.add(S.distance(y, y), _)) == rhs : Nat}
  {==}

def length_y(x: Nat, y: Nat, z: Nat, u: Nat) ->
    {S.distance(y, u) == S.length(M.Point{x, y, z}, M.Point{x, u, z}) : Nat}:
  -dy = S.distance(y, u)
  -rhs = S.length(M.Point{x, y, z}, M.Point{x, u, z})
  %A.zero(S.distance(y, u)) : {_ == rhs : Nat}
  %D.stationary(x) : {Nat.add(_, Nat.add(dy, 0n)) == rhs : Nat}
  %D.stationary(z) : {Nat.add(S.distance(x, x), Nat.add(dy, _)) == rhs : Nat}
  {==}

def length_z(x: Nat, y: Nat, z: Nat, -u: Nat) ->
    {S.distance(z, u) == S.length(M.Point{x, y, z}, M.Point{x, y, u}) : Nat}:
  -dz = S.distance(z, u)
  -rhs = S.length(M.Point{x, y, z}, M.Point{x, y, u})
  %D.stationary(x) : {Nat.add(_, dz) == rhs : Nat}
  %D.stationary(y) : {Nat.add(S.distance(x, x), Nat.add(_, dz)) == rhs : Nat}
  {==}

def advance(+p: M.Point, step: M.Step) ->
    {S.goal(S.advance(p, S.goal(p, step)), step) == S.goal(p, step) : M.Point}:
  match p step:
    case M.Point{x, y, z} M.X{u}:
      %advance_x(x, y, z, u) : {S.goal(_, M.X{u}) == M.Point{u, y, z} : M.Point}
      {==}
    case M.Point{x, y, z} M.Y{u}:
      %advance_y(x, y, z, u) : {S.goal(_, M.Y{u}) == M.Point{x, u, z} : M.Point}
      {==}
    case M.Point{x, y, z} M.Z{u}:
      %advance_z(x, y, z, u) : {S.goal(_, M.Z{u}) == M.Point{x, y, u} : M.Point}
      {==}

def countdown(+p: M.Point, +step: M.Step) ->
    {S.length(S.advance(p, S.goal(p, step)), S.goal(p, step)) == Nat.sub(S.length(p, S.goal(p, step)), 1n) : Nat}:
  match p step:
    case M.Point{x, y, z} M.X{u}:
      %advance_x(x, y, z, u) : {S.length(_, M.Point{u, y, z}) == Nat.sub(S.length(p, M.Point{u, y, z}), 1n) : Nat}
      %length_x(x, y, z, u) : {S.length(M.Point{S.towards(x, u), y, z}, M.Point{u, y, z}) == Nat.sub(_, 1n) : Nat}
      %length_x(S.towards(x, u), y, z, u) : {_ == D.left(x, u) : Nat}
      D.reduce(x, u)
    case M.Point{x, y, z} M.Y{u}:
      %advance_y(x, y, z, u) : {S.length(_, M.Point{x, u, z}) == Nat.sub(S.length(p, M.Point{x, u, z}), 1n) : Nat}
      %length_y(x, y, z, u) : {S.length(M.Point{x, S.towards(y, u), z}, M.Point{x, u, z}) == Nat.sub(_, 1n) : Nat}
      %length_y(x, S.towards(y, u), z, u) : {_ == D.left(y, u) : Nat}
      D.reduce(y, u)
    case M.Point{x, y, z} M.Z{u}:
      %advance_z(x, y, z, u) : {S.length(_, M.Point{x, y, u}) == Nat.sub(S.length(p, M.Point{x, y, u}), 1n) : Nat}
      %length_z(x, y, z, u) : {S.length(M.Point{x, y, S.towards(z, u)}, M.Point{x, y, u}) == Nat.sub(_, 1n) : Nat}
      %length_z(x, y, S.towards(z, u), u) : {_ == D.left(z, u) : Nat}
      D.reduce(z, u)

def along_x(body: M.Body, s: M.Solid, +x: Nat, +y: Nat, +z: Nat, +u: Nat, -r: Nat) ->
    B.unfolds(body, s, M.Point{x, y, z}, M.Point{u, y, z}, r, M.Point{S.towards(x, u), y, z}, D.left(x, u)):
  match body s:
    case M.Body{+w, +h} M.Solid{t, M.Point{+a, +b, +c}, +dx, +dy, +dz}:
      F.along_x(F.flat(x, S.towards(x, u), a, 1n+dx, w),
        F.tall(y, y, b, dy, h),
        F.flat(z, z, c, 1n+dz, w),
        D.left(x, u), X.cut(S.towards(x, u), u, a, Nat.add(1n+dx, 1n+w), w), r, t,
        X.cut(x, u, a, Nat.add(1n+dx, 1n+w), w),
        X.cut(y, y, b, Nat.add(dy, 0n), h),
        X.cut(z, z, c, Nat.add(1n+dz, 1n+w), w),
        F.step_flat(x, u, a, 1n+dx, w),
        F.fixed_tall(y, b, dy, h),
        F.fixed_flat(z, c, 1n+dz, w))

def along_y(body: M.Body, s: M.Solid, +x: Nat, +y: Nat, +z: Nat, +u: Nat, -r: Nat) ->
    B.unfolds(body, s, M.Point{x, y, z}, M.Point{x, u, z}, r, M.Point{x, S.towards(y, u), z}, D.left(y, u)):
  match body s:
    case M.Body{+w, +h} M.Solid{t, M.Point{+a, +b, +c}, +dx, +dy, +dz}:
      F.along_y(F.flat(x, x, a, 1n+dx, w),
        F.tall(y, S.towards(y, u), b, dy, h),
        F.flat(z, z, c, 1n+dz, w),
        D.left(y, u), X.cut(S.towards(y, u), u, b, Nat.add(dy, 0n), h), r, t,
        X.cut(x, x, a, Nat.add(1n+dx, 1n+w), w),
        X.cut(y, u, b, Nat.add(dy, 0n), h),
        X.cut(z, z, c, Nat.add(1n+dz, 1n+w), w),
        F.step_tall(y, u, b, dy, h),
        F.fixed_flat(x, a, 1n+dx, w),
        F.fixed_flat(z, c, 1n+dz, w))

def along_z(body: M.Body, s: M.Solid, +x: Nat, +y: Nat, +z: Nat, +u: Nat, -r: Nat) ->
    B.unfolds(body, s, M.Point{x, y, z}, M.Point{x, y, u}, r, M.Point{x, y, S.towards(z, u)}, D.left(z, u)):
  match body s:
    case M.Body{+w, +h} M.Solid{t, M.Point{+a, +b, +c}, +dx, +dy, +dz}:
      F.along_z(F.flat(x, x, a, 1n+dx, w),
        F.tall(y, y, b, dy, h),
        F.flat(z, S.towards(z, u), c, 1n+dz, w),
        D.left(z, u), X.cut(S.towards(z, u), u, c, Nat.add(1n+dz, 1n+w), w), r, t,
        X.cut(x, x, a, Nat.add(1n+dx, 1n+w), w),
        X.cut(y, y, b, Nat.add(dy, 0n), h),
        X.cut(z, u, c, Nat.add(1n+dz, 1n+w), w),
        F.step_flat(z, u, c, 1n+dz, w),
        F.fixed_flat(x, a, 1n+dx, w),
        F.fixed_tall(y, b, dy, h))

def segment(body: M.Body, s: M.Solid, +p: M.Point, +step: M.Step, -r: Nat) ->
    B.unfolds(body, s, p, S.goal(p, step), r, S.advance(p, S.goal(p, step)), Nat.sub(S.length(p, S.goal(p, step)), 1n)):
  match p step:
    case M.Point{x, y, z} M.X{u}:
      %advance_x(x, y, z, u) : B.unfolds(body, s, p, M.Point{u, y, z}, r, _, Nat.sub(S.length(p, M.Point{u, y, z}), 1n))
      %length_x(x, y, z, u) : B.unfolds(body, s, p, M.Point{u, y, z}, r, M.Point{S.towards(x, u), y, z}, Nat.sub(_, 1n))
      along_x(body, s, x, y, z, u, r)
    case M.Point{x, y, z} M.Y{u}:
      %advance_y(x, y, z, u) : B.unfolds(body, s, p, M.Point{x, u, z}, r, _, Nat.sub(S.length(p, M.Point{x, u, z}), 1n))
      %length_y(x, y, z, u) : B.unfolds(body, s, p, M.Point{x, u, z}, r, M.Point{x, S.towards(y, u), z}, Nat.sub(_, 1n))
      along_y(body, s, x, y, z, u, r)
    case M.Point{x, y, z} M.Z{u}:
      %advance_z(x, y, z, u) : B.unfolds(body, s, p, M.Point{x, y, u}, r, _, Nat.sub(S.length(p, M.Point{x, y, u}), 1n))
      %length_z(x, y, z, u) : B.unfolds(body, s, p, M.Point{x, y, u}, r, M.Point{x, y, S.towards(z, u)}, Nat.sub(_, 1n))
      along_z(body, s, x, y, z, u, r)
