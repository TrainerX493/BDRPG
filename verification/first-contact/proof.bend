import Base
import ./contact.bend as M
import ./contact_law.bend as L
import ./contact_spec.bend as S
import ./motion.bend as D
import ./ranking.bend as R
import ./route.bend as T
import ./segment.bend as G
import ./sweep.bend as W

def empty(scene: List<&2, M.Solid>, -b: M.Body, -r: Nat) ->
    {M.Clear{} == M.scan(scene, b, M.EmptyRoute{}, r) : M.Answer}:
  match scene:
    case Nil{}:
      {==}
    case Con{_, rest}:
      %empty(rest, b, 1n+r) : {M.Clear{} == M.earlier(M.Clear{}, _) : M.Answer}
      {==}

def stand(scene: List<&2, M.Solid>, -b: M.Body, -p: M.Point, -r: Nat) ->
    {R.world(scene, b, p, p, r) == M.scan(scene, b, M.Stand{p}, r) : M.Answer}:
  match scene:
    case Nil{}:
      {==}
    case Con{s, rest}:
      %stand(rest, b, p, 1n+r) :
        {R.world(scene, b, p, p, r) == M.earlier(M.segment(b, s, p, p, 0n, r), _) : M.Answer}
      {==}

# Stand tests one pose, exactly the sample of a stationary X leg.
def pose(+x: Nat, +y: Nat, +z: Nat, -b: M.Body, -scene: List<&2, M.Solid>) ->
    {S.samples(Nat.max(1n, S.length(M.Point{x, y, z}, M.Point{x, y, z})), M.Clear{},
      M.Point{x, y, z}, M.Point{x, y, z}, b, scene, 0n, 0n) ==
      S.sample(b, scene, M.Point{x, y, z}, M.Point{x, y, z}, 0n, 0n) : M.Answer}:
  -p = {M.Point{x, y, z} : M.Point}
  -rhs = S.sample(b, scene, p, p, 0n, 0n)
  %G.length_x(x, y, z, x) : {S.samples(Nat.max(1n, _), M.Clear{}, p, p, b, scene, 0n, 0n) == rhs : M.Answer}
  %Equal.sym(Nat, S.distance(x, x), 0n, D.stationary(x)) :
    {S.samples(Nat.max(1n, _), M.Clear{}, p, p, b, scene, 0n, 0n) == rhs : M.Answer}
  %G.advance_x(x, y, z, x) : {S.sample(b, scene, p, _, 0n, 0n) == rhs : M.Answer}
  %D.fixed(x) : {S.sample(b, scene, p, M.Point{S.towards(x, x), y, z}, 0n, 0n) ==
    S.sample(b, scene, p, M.Point{_, y, z}, 0n, 0n) : M.Answer}
  {==}

def standing(+b: M.Body, +scene: List<&2, M.Solid>, +p: M.Point) ->
    {M.first(b, scene, M.Stand{p}) == S.exact(b, scene, M.Stand{p}) : M.Answer}:
  match p:
    case M.Point{x, y, z}:
      %stand(scene, b, p, 0n) : {_ == S.sample(b, scene, p, p, 0n, 0n) : M.Answer}
      %R.one_leg(scene, b, p, p, 0n) :
        {_ == S.sample(b, scene, p, p, 0n, 0n) : M.Answer}
      %pose(x, y, z, b, scene) : {R.level(R.world(scene, b, p, p, 0n)) == _ : M.Answer}
      W.all(p, M.X{x}, b, scene, 0n)

def L.first_contact_equivalence(body, scene, q):
  match q:
    case M.Stand{p}:
      standing(body, scene, p)
    case M.EmptyRoute{}:
      Equal.sym(M.Answer, M.Clear{}, M.scan(scene, body, M.EmptyRoute{}, 0n), empty(scene, body, 0n))
    case M.Route{p, steps}:
      T.travel(body, scene, p, steps)
