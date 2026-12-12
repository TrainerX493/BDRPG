import Base
import ./connections.bend as C
import ./CONNECTION_LAWS.bend as L

# Bool algebra
# ------------

def clash.motive(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def clash(e: {False{} == True{} : Bool}) -> Empty:
  %e : clash.motive(_)
  Unit{}

law or_false:
  for a: Bool
  {Bool.or(a, False{}) == a : Bool}

def or_false(a):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law and_true:
  for a: Bool
  {Bool.and(a, True{}) == a : Bool}

def and_true(a):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law or_assoc:
  for a: Bool
  for -b: Bool
  for -c: Bool
  {Bool.or(a, Bool.or(b, c)) == Bool.or(Bool.or(a, b), c) : Bool}

def or_assoc(a, b, c):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law and_assoc:
  for a: Bool
  for -b: Bool
  for -c: Bool
  {Bool.and(a, Bool.and(b, c)) == Bool.and(Bool.and(a, b), c) : Bool}

def and_assoc(a, b, c):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

# Nat
# ---

law eq_refl:
  for a: Nat
  {Nat.is_eq(a, a) == True{} : Bool}

def eq_refl(a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      eq_refl(p)

law eq_sound:
  for a: Nat
  for b: Nat
  for e: {Nat.is_eq(a, b) == True{} : Bool}
  {a == b : Nat}

def eq_sound(a, b, e):
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, clash(e))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, clash(e))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, n => 1n+n, p, q, eq_sound(p, q, e))

law add_zero:
  for a: Nat
  {Nat.add(a, 0n) == a : Nat}

def add_zero(a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      %add_zero(p) : {1n+Nat.add(p, 0n) == 1n+_ : Nat}
      {==}

law add_assoc:
  for a: Nat
  for -b: Nat
  for -c: Nat
  {Nat.add(a, Nat.add(b, c)) == Nat.add(Nat.add(a, b), c) : Nat}

def add_assoc(a, b, c):
  match a:
    case 0n:
      {==}
    case 1n+p:
      %add_assoc(p, b, c) : {1n+Nat.add(p, Nat.add(b, c)) == 1n+_ : Nat}
      {==}

# Integers
# --------

def L.int_succ_pos(n):
  {==}

def L.int_pred_neg(n):
  {==}

def L.int_pred_succ(a):
  match a:
    case C.Pos{n}:
      {==}
    case C.Neg{0n}:
      {==}
    case C.Neg{1n+n}:
      {==}

def L.int_succ_pred(a):
  match a:
    case C.Pos{0n}:
      {==}
    case C.Pos{1n+n}:
      {==}
    case C.Neg{n}:
      {==}

law gap_self:
  for a: Nat
  {Nat.is_eq(C.gap(a, a), 0n) == True{} : Bool}

def gap_self(a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      gap_self(p)

law gap_zero:
  for a: Nat
  for b: Nat
  for e: {Nat.is_eq(C.gap(a, b), 0n) == True{} : Bool}
  {a == b : Nat}

def gap_zero(a, b, e):
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, clash(e))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, clash(e))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, n => 1n+n, p, q, gap_zero(p, q, e))

def L.int_same_refl(a):
  match a:
    case C.Pos{n}:
      gap_self(n)
    case C.Neg{n}:
      gap_self(n)

def L.int_same_eq(a, b, e):
  match a b:
    case C.Pos{m} C.Pos{n}:
      Equal.cong(Nat, C.Int, k => C.Pos{k}, m, n, gap_zero(m, n, e))
    case C.Neg{m} C.Neg{n}:
      Equal.cong(Nat, C.Int, k => C.Neg{k}, m, n, gap_zero(m, n, e))
    case C.Pos{m} C.Neg{n}:
      Empty.absurd({C.Pos{m} == C.Neg{n} : C.Int}, clash(e))
    case C.Neg{m} C.Pos{n}:
      Empty.absurd({C.Neg{m} == C.Pos{n} : C.Int}, clash(e))

# Bool steps
# ----------

law both:
  for -p: Bool
  for -q: Bool
  for ep: {p == True{} : Bool}
  for eq: {q == True{} : Bool}
  {Bool.and(p, q) == True{} : Bool}

def both(p, q, ep, eq):
  %Equal.sym(Bool, p, True{}, ep) : {Bool.and(_, q) == True{} : Bool}
  eq

law and_l:
  for p: Bool
  for -q: Bool
  for e: {Bool.and(p, q) == True{} : Bool}
  {p == True{} : Bool}

def and_l(p, q, e):
  match p:
    case False{}:
      Empty.absurd({False{} == True{} : Bool}, clash(e))
    case True{}:
      {==}

law and_r:
  for p: Bool
  for -q: Bool
  for e: {Bool.and(p, q) == True{} : Bool}
  {q == True{} : Bool}

def and_r(p, q, e):
  match p:
    case False{}:
      Empty.absurd({q == True{} : Bool}, clash(e))
    case True{}:
      e

law bool_same_refl:
  for u: Bool
  {C.Bool.same(u, u) == True{} : Bool}

def bool_same_refl(u):
  match u:
    case False{}:
      {==}
    case True{}:
      {==}

law bool_same_eq:
  for u: Bool
  for v: Bool
  for e: {C.Bool.same(u, v) == True{} : Bool}
  {u == v : Bool}

def bool_same_eq(u, v, e):
  match u v:
    case True{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, clash(e))
    case False{} True{}:
      Empty.absurd({False{} == True{} : Bool}, clash(e))

# Headings
# --------

def L.member_one(a, y):
  or_false(Nat.is_eq(a, y))

law member_append:
  for xs: List<&2, Nat>
  for +ys: List<&2, Nat>
  for +y: Nat
  {C.member(List.append(&2, Nat, xs, ys), y) == Bool.or(C.member(xs, y), C.member(ys, y)) : Bool}

def member_append(xs, ys, y):
  match xs:
    case Nil{}:
      {==}
    case Con{+h, +t}:
      +lhs = Bool.or(Nat.is_eq(h, y), C.member(List.append(&2, Nat, t, ys), y))
      %or_assoc(Nat.is_eq(h, y), C.member(t, y), C.member(ys, y)) : {lhs == _ : Bool}
      %member_append(t, ys, y) : {lhs == Bool.or(Nat.is_eq(h, y), _) : Bool}
      {==}

def L.member_append(xs, ys, y):
  +ys2 = ys
  +y2 = y
  member_append(xs, ys2, y2)

law sub_zero:
  for a: Nat
  {Nat.sub(a, 0n) == a : Nat}

def sub_zero(a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      {==}

law gap_sym:
  for a: Nat
  for b: Nat
  {C.gap(a, b) == C.gap(b, a) : Nat}

def gap_sym(a, b):
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      %add_zero(q) : {1n+_ == 1n+Nat.add(q, 0n) : Nat}
      {==}
    case 1n+p 0n:
      %add_zero(p) : {1n+Nat.add(p, 0n) == 1n+_ : Nat}
      {==}
    case 1n+p 1n+q:
      gap_sym(p, q)

def L.arc_sym(a, b):
  %gap_sym(a, b) : {C.arc(a, b) == Nat.min(_, Nat.sub(32n, _)) : Nat}
  {==}

law gap_ahead:
  for a: Nat
  for k: Nat
  {C.gap(a, Nat.add(a, k)) == k : Nat}

def gap_ahead(a, k):
  match a:
    case 0n:
      sub_zero(k)
    case 1n+p:
      gap_ahead(p, k)

def L.arc_ahead(a, k, below):
  %gap_ahead(a, k) : {C.arc(a, Nat.add(a, k)) == Nat.min(_, Nat.sub(32n, _)) : Nat}
  {==}

def L.matches_dist(r, a, b):
  {==}

# Edges
# -----

def L.edge_north(i, x, z, l):
  {==}

def L.edge_east(i, x, z, l):
  {==}

def L.edge_south(i, x, z, l):
  {==}

def L.edge_west(i, x, z, l):
  {==}

def L.edge_same_refl(e):
  match e:
    case C.Edge{x, z, l, u}:
      both(Bool.and(C.Int.same(x, x), C.Int.same(z, z)), Bool.and(C.Int.same(l, l), C.Bool.same(u, u)),
        both(C.Int.same(x, x), C.Int.same(z, z), L.int_same_refl(x), L.int_same_refl(z)),
        both(C.Int.same(l, l), C.Bool.same(u, u), L.int_same_refl(l), bool_same_refl(u)))

law edge_same_eq:
  for e: C.Edge
  for d: C.Edge
  for +h: {C.edge_same(e, d) == True{} : Bool}
  {e == d : C.Edge}

def edge_same_eq(e, d, h):
  match e d:
    case C.Edge{+x, +z, +l, +u} C.Edge{+x2, +z2, +l2, +u2}:
      +xz = Bool.and(C.Int.same(x, x2), C.Int.same(z, z2))
      +lu = Bool.and(C.Int.same(l, l2), C.Bool.same(u, u2))
      +h1 = and_l(xz, lu, h)
      +h2 = and_r(xz, lu, h)
      %L.int_same_eq(x, x2, and_l(C.Int.same(x, x2), C.Int.same(z, z2), h1)) : {C.Edge{x, z, l, u} == C.Edge{_, z2, l2, u2} : C.Edge}
      %L.int_same_eq(z, z2, and_r(C.Int.same(x, x2), C.Int.same(z, z2), h1)) : {C.Edge{x, z, l, u} == C.Edge{x, _, l2, u2} : C.Edge}
      %L.int_same_eq(l, l2, and_l(C.Int.same(l, l2), C.Bool.same(u, u2), h2)) : {C.Edge{x, z, l, u} == C.Edge{x, z, _, u2} : C.Edge}
      %bool_same_eq(u, u2, and_r(C.Int.same(l, l2), C.Bool.same(u, u2), h2)) : {C.Edge{x, z, l, u} == C.Edge{x, z, l, _} : C.Edge}
      {==}

def L.edge_same_eq(e, d, hit):
  +h = hit
  edge_same_eq(e, d, h)

# Faces
# -----

def L.is_wall_wall():
  {==}

def L.is_wall_only(f, hit):
  match f:
    case None{}:
      Empty.absurd({None{} == Some{C.Wall{}} : Maybe<&2, C.Face>}, clash(hit))
    case Some{C.Wall{}}:
      {==}
    case Some{C.Door{}}:
      Empty.absurd({Some{C.Door{}} == Some{C.Wall{}} : Maybe<&2, C.Face>}, clash(hit))
    case Some{C.Opening{}}:
      Empty.absurd({Some{C.Opening{}} == Some{C.Wall{}} : Maybe<&2, C.Face>}, clash(hit))

def L.is_door_door():
  {==}

def L.is_door_only(f, hit):
  match f:
    case None{}:
      Empty.absurd({None{} == Some{C.Door{}} : Maybe<&2, C.Face>}, clash(hit))
    case Some{C.Wall{}}:
      Empty.absurd({Some{C.Wall{}} == Some{C.Door{}} : Maybe<&2, C.Face>}, clash(hit))
    case Some{C.Door{}}:
      {==}
    case Some{C.Opening{}}:
      Empty.absurd({Some{C.Opening{}} == Some{C.Door{}} : Maybe<&2, C.Face>}, clash(hit))

def L.floor_at_hit(i, x, z, l):
  %Equal.sym(Bool, Nat.is_eq(i, i), True{}, eq_refl(i)) : {C.floor_at.pick(C.Floor{i, x, z, l}, _, None{}) == Some{C.Floor{i, x, z, l}} : Maybe<&2, C.Floor>}
  {==}

def L.floor_at_miss(i, x, z, l, n, miss):
  %Equal.sym(Bool, Nat.is_eq(i, n), False{}, miss) : {C.floor_at.pick(C.Floor{i, x, z, l}, _, None{}) == None{} : Maybe<&2, C.Floor>}
  {==}

law floor_pick_or:
  for f: C.Floor
  for hit: Bool
  for r: Maybe<&2, C.Floor>
  for s: Maybe<&2, C.Floor>
  {C.floor_at.pick(f, hit, Maybe.or(&2, C.Floor, r, s)) == Maybe.or(&2, C.Floor, C.floor_at.pick(f, hit, r), s) : Maybe<&2, C.Floor>}

def floor_pick_or(f, hit, r, s):
  match hit:
    case False{}:
      {==}
    case True{}:
      {==}

law floor_at_append:
  for fs: List<&2, C.Floor>
  for +gs: List<&2, C.Floor>
  for +n: Nat
  {C.floor_at(List.append(&2, C.Floor, fs, gs), n)
    == Maybe.or(&2, C.Floor, C.floor_at(fs, n), C.floor_at(gs, n)) : Maybe<&2, C.Floor>}

def floor_at_append(fs, gs, n):
  match fs:
    case Nil{}:
      {==}
    case Con{+f, +t}:
      +hit = Nat.is_eq(C.Floor.id(f), n)
      +lhs = C.floor_at.pick(f, hit, C.floor_at(List.append(&2, C.Floor, t, gs), n))
      %floor_pick_or(f, hit, C.floor_at(t, n), C.floor_at(gs, n)) : {lhs == _ : Maybe<&2, C.Floor>}
      %floor_at_append(t, gs, n) : {lhs == C.floor_at.pick(f, hit, _) : Maybe<&2, C.Floor>}
      {==}

def L.floor_at_append(fs, gs, n):
  +gs2 = gs
  +n2 = n
  floor_at_append(fs, gs2, n2)

def L.face_on_hit(m, n, s, f, g, e, at, on):
  %Equal.sym(Maybe<&2, C.Floor>, C.floor_at(C.Plan.floors(m), n), Some{g}, at) : {C.face_on.pick(f, C.face_on.at(_, s, e), None{}) == Some{f} : Maybe<&2, C.Face>}
  %Equal.sym(Bool, C.edge_same(C.edge(g, s), e), True{}, on) : {C.face_on.pick(f, _, None{}) == Some{f} : Maybe<&2, C.Face>}
  {==}

def L.face_on_off_edge(m, n, s, f, g, e, at, off):
  %Equal.sym(Maybe<&2, C.Floor>, C.floor_at(C.Plan.floors(m), n), Some{g}, at) : {C.face_on.pick(f, C.face_on.at(_, s, e), None{}) == None{} : Maybe<&2, C.Face>}
  %Equal.sym(Bool, C.edge_same(C.edge(g, s), e), False{}, off) : {C.face_on.pick(f, _, None{}) == None{} : Maybe<&2, C.Face>}
  {==}

def L.face_on_no_floor(m, n, s, f, e, none):
  %Equal.sym(Maybe<&2, C.Floor>, C.floor_at(C.Plan.floors(m), n), None{}, none) : {C.face_on.pick(f, C.face_on.at(_, s, e), None{}) == None{} : Maybe<&2, C.Face>}
  {==}

law face_pick_or:
  for f: C.Face
  for hit: Bool
  for r: Maybe<&2, C.Face>
  for s: Maybe<&2, C.Face>
  {C.face_on.pick(f, hit, Maybe.or(&2, C.Face, r, s)) == Maybe.or(&2, C.Face, C.face_on.pick(f, hit, r), s) : Maybe<&2, C.Face>}

def face_pick_or(f, hit, r, s):
  match hit:
    case False{}:
      {==}
    case True{}:
      {==}

law face_on_append:
  for +m: C.Plan
  for bs: List<&2, C.Boundary>
  for +cs: List<&2, C.Boundary>
  for +e: C.Edge
  {C.face_on(m, List.append(&2, C.Boundary, bs, cs), e)
    == Maybe.or(&2, C.Face, C.face_on(m, bs, e), C.face_on(m, cs, e)) : Maybe<&2, C.Face>}

def face_on_append(m, bs, cs, e):
  match bs:
    case Nil{}:
      {==}
    case Con{C.Boundary{+n, +s, +f}, +t}:
      +hit = C.face_on.hit(m, n, s, e)
      +lhs = C.face_on.pick(f, hit, C.face_on(m, List.append(&2, C.Boundary, t, cs), e))
      %face_pick_or(f, hit, C.face_on(m, t, e), C.face_on(m, cs, e)) : {lhs == _ : Maybe<&2, C.Face>}
      %face_on_append(m, t, cs, e) : {lhs == C.face_on.pick(f, hit, _) : Maybe<&2, C.Face>}
      {==}

def L.face_on_append(m, bs, cs, e):
  +m2 = m
  +cs2 = cs
  +e2 = e
  face_on_append(m2, bs, cs2, e2)

# Fields
# ------

def L.floor_fields(i, x, z, l):
  {==}

def L.plan_fields(m):
  match m:
    case C.Plan{r, fs, bs, js}:
      {==}

# Counting
# --------

law travel_same_refl:
  for t: C.Travel
  {L.travel_same(t, t) == True{} : Bool}

def travel_same_refl(t):
  match t:
    case C.Walk{}:
      {==}
    case C.Through{}:
      {==}
    case C.Portal{}:
      {==}

law travel_same_eq:
  for u: C.Travel
  for t: C.Travel
  for e: {L.travel_same(u, t) == True{} : Bool}
  {u == t : C.Travel}

def travel_same_eq(u, t, e):
  match u t:
    case C.Walk{} C.Walk{}:
      {==}
    case C.Through{} C.Through{}:
      {==}
    case C.Portal{} C.Portal{}:
      {==}
    case C.Walk{} C.Through{}:
      Empty.absurd({C.Walk{} == C.Through{} : C.Travel}, clash(e))
    case C.Walk{} C.Portal{}:
      Empty.absurd({C.Walk{} == C.Portal{} : C.Travel}, clash(e))
    case C.Through{} C.Walk{}:
      Empty.absurd({C.Through{} == C.Walk{} : C.Travel}, clash(e))
    case C.Through{} C.Portal{}:
      Empty.absurd({C.Through{} == C.Portal{} : C.Travel}, clash(e))
    case C.Portal{} C.Walk{}:
      Empty.absurd({C.Portal{} == C.Walk{} : C.Travel}, clash(e))
    case C.Portal{} C.Through{}:
      Empty.absurd({C.Portal{} == C.Through{} : C.Travel}, clash(e))

law not_true:
  for b: Bool
  for no: {b == True{} : Bool} -> Empty
  {b == False{} : Bool}

def not_true(b, no):
  match b:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, no({==}))

law and_false2:
  for p: Bool
  for q: Bool
  {False{} == Bool.and(p, Bool.and(q, False{})) : Bool}

def and_false2(p, q):
  match p q:
    case False{} _:
      {==}
    case True{} False{}:
      {==}
    case True{} True{}:
      {==}

def L.count_hit(a, b, t):
  %Equal.sym(Bool, Nat.is_eq(a, a), True{}, eq_refl(a)) : {Nat.add(L.one_if(Bool.and(_, Bool.and(Nat.is_eq(b, b), L.travel_same(t, t)))), 0n) == 1n : Nat}
  %Equal.sym(Bool, Nat.is_eq(b, b), True{}, eq_refl(b)) : {Nat.add(L.one_if(Bool.and(_, L.travel_same(t, t))), 0n) == 1n : Nat}
  %Equal.sym(Bool, L.travel_same(t, t), True{}, travel_same_refl(t)) : {Nat.add(L.one_if(_), 0n) == 1n : Nat}
  {==}

law link_eq:
  for +s: Nat
  for +d: Nat
  for +u: C.Travel
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  for +h: {Bool.and(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), L.travel_same(u, t))) == True{} : Bool}
  {C.Link{s, d, u} == C.Link{a, b, t} : C.Link}

def link_eq(s, d, u, a, b, t, h):
  +h2 = and_r(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), L.travel_same(u, t)), h)
  %eq_sound(s, a, and_l(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), L.travel_same(u, t)), h)) : {C.Link{s, d, u} == C.Link{_, b, t} : C.Link}
  %eq_sound(d, b, and_l(Nat.is_eq(d, b), L.travel_same(u, t), h2)) : {C.Link{s, d, u} == C.Link{s, _, t} : C.Link}
  %travel_same_eq(u, t, and_r(Nat.is_eq(d, b), L.travel_same(u, t), h2)) : {C.Link{s, d, u} == C.Link{s, d, _} : C.Link}
  {==}

law count_miss:
  for +s: Nat
  for +d: Nat
  for +u: C.Travel
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  for other: {C.Link{s, d, u} != C.Link{a, b, t} : C.Link}
  {L.count([C.Link{s, d, u}], a, b, t) == 0n : Nat}

def count_miss(s, d, u, a, b, t, other):
  +test = Bool.and(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), L.travel_same(u, t)))
  %Equal.sym(Bool, test, False{}, not_true(test, h => other(link_eq(s, d, u, a, b, t, h)))) : {Nat.add(L.one_if(_), 0n) == 0n : Nat}
  {==}

def L.count_miss(s, d, u, a, b, t, other):
  +s2 = s
  +d2 = d
  +u2 = u
  +a2 = a
  +b2 = b
  +t2 = t
  count_miss(s2, d2, u2, a2, b2, t2, other)

law count_append:
  for ls: List<&2, C.Link>
  for +ks: List<&2, C.Link>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.count(List.append(&2, C.Link, ls, ks), a, b, t) == Nat.add(L.count(ls, a, b, t), L.count(ks, a, b, t)) : Nat}

def count_append(ls, ks, a, b, t):
  match ls:
    case Nil{}:
      {==}
    case Con{+l, +r}:
      +c = L.count.one(a, b, t, l)
      +lhs = Nat.add(c, L.count(List.append(&2, C.Link, r, ks), a, b, t))
      %add_assoc(c, L.count(r, a, b, t), L.count(ks, a, b, t)) : {lhs == _ : Nat}
      %count_append(r, ks, a, b, t) : {lhs == Nat.add(c, _) : Nat}
      {==}

def L.count_append(ls, ks, a, b, t):
  +ks2 = ks
  +a2 = a
  +b2 = b
  +t2 = t
  count_append(ls, ks2, a2, b2, t2)

def L.jump_count_hit(a, b):
  %Equal.sym(Bool, Nat.is_eq(a, a), True{}, eq_refl(a)) : {Nat.add(L.one_if(Bool.and(_, Nat.is_eq(b, b))), 0n) == 1n : Nat}
  %Equal.sym(Bool, Nat.is_eq(b, b), True{}, eq_refl(b)) : {Nat.add(L.one_if(_), 0n) == 1n : Nat}
  {==}

law jump_eq:
  for +s: Nat
  for +d: Nat
  for +a: Nat
  for +b: Nat
  for +h: {Bool.and(Nat.is_eq(s, a), Nat.is_eq(d, b)) == True{} : Bool}
  {C.Jump{s, d} == C.Jump{a, b} : C.Jump}

def jump_eq(s, d, a, b, h):
  %eq_sound(s, a, and_l(Nat.is_eq(s, a), Nat.is_eq(d, b), h)) : {C.Jump{s, d} == C.Jump{_, b} : C.Jump}
  %eq_sound(d, b, and_r(Nat.is_eq(s, a), Nat.is_eq(d, b), h)) : {C.Jump{s, d} == C.Jump{s, _} : C.Jump}
  {==}

law jump_count_miss:
  for +s: Nat
  for +d: Nat
  for +a: Nat
  for +b: Nat
  for other: {C.Jump{s, d} != C.Jump{a, b} : C.Jump}
  {L.jump_count([C.Jump{s, d}], a, b) == 0n : Nat}

def jump_count_miss(s, d, a, b, other):
  +test = Bool.and(Nat.is_eq(s, a), Nat.is_eq(d, b))
  %Equal.sym(Bool, test, False{}, not_true(test, h => other(jump_eq(s, d, a, b, h)))) : {Nat.add(L.one_if(_), 0n) == 0n : Nat}
  {==}

def L.jump_count_miss(s, d, a, b, other):
  +s2 = s
  +d2 = d
  +a2 = a
  +b2 = b
  jump_count_miss(s2, d2, a2, b2, other)

law jump_count_append:
  for js: List<&2, C.Jump>
  for +ks: List<&2, C.Jump>
  for +a: Nat
  for +b: Nat
  {L.jump_count(List.append(&2, C.Jump, js, ks), a, b) == Nat.add(L.jump_count(js, a, b), L.jump_count(ks, a, b)) : Nat}

def jump_count_append(js, ks, a, b):
  match js:
    case Nil{}:
      {==}
    case Con{C.Jump{+s, +d}, +r}:
      +c = L.one_if(Bool.and(Nat.is_eq(s, a), Nat.is_eq(d, b)))
      +lhs = Nat.add(c, L.jump_count(List.append(&2, C.Jump, r, ks), a, b))
      %add_assoc(c, L.jump_count(r, a, b), L.jump_count(ks, a, b)) : {lhs == _ : Nat}
      %jump_count_append(r, ks, a, b) : {lhs == Nat.add(c, _) : Nat}
      {==}

def L.jump_count_append(js, ks, a, b):
  +ks2 = ks
  +a2 = a
  +b2 = b
  jump_count_append(js, ks2, a2, b2)

law pair_count_append:
  for +m: C.Plan
  for fas: List<&2, C.Floor>
  for +gas: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.pair_count(m, List.append(&2, C.Floor, fas, gas), a, b, t)
    == Nat.add(L.pair_count(m, fas, a, b, t), L.pair_count(m, gas, a, b, t)) : Nat}

def pair_count_append(m, fas, gas, a, b, t):
  match fas:
    case Nil{}:
      {==}
    case Con{+fa, +r}:
      +c = L.pair_count.from(m, fa, C.Plan.floors(m), a, b, t)
      +lhs = Nat.add(c, L.pair_count(m, List.append(&2, C.Floor, r, gas), a, b, t))
      %add_assoc(c, L.pair_count(m, r, a, b, t), L.pair_count(m, gas, a, b, t)) : {lhs == _ : Nat}
      %pair_count_append(m, r, gas, a, b, t) : {lhs == Nat.add(c, _) : Nat}
      {==}

def L.pair_count_append(m, fas, gas, a, b, t):
  +m2 = m
  +gas2 = gas
  +a2 = a
  +b2 = b
  +t2 = t
  pair_count_append(m2, fas, gas2, a2, b2, t2)

def L.pair_count_one(m, fa, a, b, t):
  +m2 = m
  add_zero(L.pair_count.from(m2, fa, C.Plan.floors(m2), a, b, t))

law pair_count_from_append:
  for +m: C.Plan
  for +fa: C.Floor
  for fbs: List<&2, C.Floor>
  for +gbs: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.pair_count.from(m, fa, List.append(&2, C.Floor, fbs, gbs), a, b, t)
    == Nat.add(L.pair_count.from(m, fa, fbs, a, b, t), L.pair_count.from(m, fa, gbs, a, b, t)) : Nat}

def pair_count_from_append(m, fa, fbs, gbs, a, b, t):
  match fbs:
    case Nil{}:
      {==}
    case Con{+fb, +r}:
      +c = L.pair_count.one(m, fa, fb, a, b, t)
      +lhs = Nat.add(c, L.pair_count.from(m, fa, List.append(&2, C.Floor, r, gbs), a, b, t))
      %add_assoc(c, L.pair_count.from(m, fa, r, a, b, t), L.pair_count.from(m, fa, gbs, a, b, t)) : {lhs == _ : Nat}
      %pair_count_from_append(m, fa, r, gbs, a, b, t) : {lhs == Nat.add(c, _) : Nat}
      {==}

def L.pair_count_from_append(m, fa, fbs, gbs, a, b, t):
  +m2 = m
  +fa2 = fa
  +gbs2 = gbs
  +a2 = a
  +b2 = b
  +t2 = t
  pair_count_from_append(m2, fa2, fbs, gbs2, a2, b2, t2)

def L.pair_count_from_linked(m, fa, fb, u, a, b, t, linked):
  %Equal.sym(Maybe<&2, C.Travel>, C.step(m, fa, fb), Some{u}, linked) : {Nat.add(L.one_if(Bool.and(Nat.is_eq(C.Floor.id(fa), a),
    Bool.and(Nat.is_eq(C.Floor.id(fb), b), L.travel_is(_, t)))), 0n)
    == L.count([C.Link{C.Floor.id(fa), C.Floor.id(fb), u}], a, b, t) : Nat}
  {==}

def L.pair_count_from_unlinked(m, fa, fb, a, b, t, unlinked):
  %Equal.sym(Maybe<&2, C.Travel>, C.step(m, fa, fb), None{}, unlinked) : {Nat.add(L.one_if(Bool.and(Nat.is_eq(C.Floor.id(fa), a),
    Bool.and(Nat.is_eq(C.Floor.id(fb), b), L.travel_is(_, t)))), 0n) == 0n : Nat}
  %and_false2(Nat.is_eq(C.Floor.id(fa), a), Nat.is_eq(C.Floor.id(fb), b)) : {Nat.add(L.one_if(_), 0n) == 0n : Nat}
  {==}

# Validity
# --------

law and_false:
  for a: Bool
  {Bool.and(a, False{}) == False{} : Bool}

def and_false(a):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law and_true2:
  for a: Bool
  {Bool.and(Bool.and(a, True{}), True{}) == a : Bool}

def and_true2(a):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

# Both pairwise checks unfold to this shape.
law split4:
  for p: Bool
  for q: Bool
  for r: Bool
  for s: Bool
  {Bool.and(Bool.and(p, q), Bool.and(r, s))
    == Bool.and(Bool.and(Bool.and(p, True{}), True{}), Bool.and(Bool.and(q, s), Bool.and(r, s))) : Bool}

def split4(p, q, r, s):
  match p q r s:
    case False{} _ _ _:
      {==}
    case True{} False{} _ _:
      {==}
    case True{} True{} False{} False{}:
      {==}
    case True{} True{} False{} True{}:
      {==}
    case True{} True{} True{} False{}:
      {==}
    case True{} True{} True{} True{}:
      {==}

def L.has_id_one(i, x, z, l, n):
  or_false(Nat.is_eq(i, n))

law has_id_append:
  for fs: List<&2, C.Floor>
  for +gs: List<&2, C.Floor>
  for +n: Nat
  {C.has_id(List.append(&2, C.Floor, fs, gs), n) == Bool.or(C.has_id(fs, n), C.has_id(gs, n)) : Bool}

def has_id_append(fs, gs, n):
  match fs:
    case Nil{}:
      {==}
    case Con{+f, +t}:
      +hit = Nat.is_eq(C.Floor.id(f), n)
      +lhs = Bool.or(hit, C.has_id(List.append(&2, C.Floor, t, gs), n))
      %or_assoc(hit, C.has_id(t, n), C.has_id(gs, n)) : {lhs == _ : Bool}
      %has_id_append(t, gs, n) : {lhs == Bool.or(hit, _) : Bool}
      {==}

def L.has_id_append(fs, gs, n):
  +gs2 = gs
  +n2 = n
  has_id_append(fs, gs2, n2)

def L.jumps_ok_nil(fs):
  {==}

def L.jumps_ok_one(fs, s, d):
  +fs2 = fs
  and_true(Bool.and(C.has_id(fs2, s), C.has_id(fs2, d)))

law jumps_ok_append:
  for +fs: List<&2, C.Floor>
  for js: List<&2, C.Jump>
  for +ks: List<&2, C.Jump>
  {C.jumps_ok(fs, List.append(&2, C.Jump, js, ks)) == Bool.and(C.jumps_ok(fs, js), C.jumps_ok(fs, ks)) : Bool}

def jumps_ok_append(fs, js, ks):
  match js:
    case Nil{}:
      {==}
    case Con{C.Jump{+s, +d}, +t}:
      +j = Bool.and(C.has_id(fs, s), C.has_id(fs, d))
      +lhs = Bool.and(j, C.jumps_ok(fs, List.append(&2, C.Jump, t, ks)))
      %and_assoc(j, C.jumps_ok(fs, t), C.jumps_ok(fs, ks)) : {lhs == _ : Bool}
      %jumps_ok_append(fs, t, ks) : {lhs == Bool.and(j, _) : Bool}
      {==}

def L.jumps_ok_append(fs, js, ks):
  +fs2 = fs
  +ks2 = ks
  jumps_ok_append(fs2, js, ks2)

def L.floors_ok_nil():
  {==}

def L.floors_ok_pair(i, x, z, l, j, x2, z2, l2):
  and_true2(Bool.and(Bool.not(Nat.is_eq(i, j)),
    Bool.not(Bool.and(C.Int.same(x, x2), Bool.and(C.Int.same(z, z2), C.Int.same(l, l2))))))

def L.floors_ok_split(f, g, hs):
  +f2 = f
  +g2 = g
  +hs2 = hs
  split4(Bool.and(Bool.not(Nat.is_eq(C.Floor.id(f2), C.Floor.id(g2))), Bool.not(C.same_cell(f2, g2))),
    C.clear_of(f2, hs2), C.clear_of(g2, hs2), C.floors_ok(hs2))

def L.boundaries_ok_nil(fs):
  {==}

law one_pick:
  for f: C.Floor
  for hit: Bool
  for -r: Maybe<&2, C.Floor>
  for -s: C.Side
  for -fs: List<&2, C.Floor>
  for -h: Bool
  for ih: {C.boundaries_ok.one(C.boundary_edge.at(r, s), fs, Nil{}) == h : Bool}
  {C.boundaries_ok.one(C.boundary_edge.at(C.floor_at.pick(f, hit, r), s), fs, Nil{}) == Bool.or(hit, h) : Bool}

def one_pick(f, hit, r, s, fs, h, ih):
  match hit:
    case True{}:
      {==}
    case False{}:
      ih

law found_one:
  for fs: List<&2, C.Floor>
  for +n: Nat
  for +s: C.Side
  for +gs: List<&2, C.Floor>
  {C.boundaries_ok.one(C.boundary_edge.at(C.floor_at(fs, n), s), gs, Nil{}) == C.has_id(fs, n) : Bool}

def found_one(fs, n, s, gs):
  match fs:
    case Nil{}:
      {==}
    case Con{+f, +t}:
      one_pick(f, Nat.is_eq(C.Floor.id(f), n), C.floor_at(t, n), s, gs, C.has_id(t, n), found_one(t, n, s, gs))

def L.boundaries_ok_one(fs, n, s, f):
  +fs2 = fs
  +n2 = n
  +s2 = s
  +x = C.boundaries_ok.one(C.boundary_edge.at(C.floor_at(fs2, n2), s2), fs2, Nil{})
  Equal.trans(Bool, Bool.and(x, True{}), x, C.has_id(fs2, n2), and_true(x), found_one(fs2, n2, s2, fs2))

def L.boundaries_ok_pair(fs, n, s, f, g, n2, s2, f2, g2, at, at2):
  +s3 = s2
  +b2 = {[C.Boundary{n2, s3, f2}] : List<&2, C.Boundary>}
  +es = Bool.not(C.edge_same(C.edge(g, s), C.edge(g2, s3)))
  %Equal.sym(Maybe<&2, C.Floor>, C.floor_at(fs, n), Some{g}, at) : {Bool.and(C.boundaries_ok.one(C.boundary_edge.at(_, s), fs, b2),
    C.boundaries_ok(fs, b2)) == es : Bool}
  %Equal.sym(Maybe<&2, C.Floor>, C.floor_at(fs, n2), Some{g2}, at2) : {Bool.and(Bool.and(C.edge_free.one(C.edge(g, s), C.boundary_edge.at(_, s2)), True{}),
    Bool.and(C.boundaries_ok.one(C.boundary_edge.at(_, s2), fs, Nil{}), True{})) == es : Bool}
  and_true2(es)

law bsplit2:
  for +d: C.Edge
  for mc: Maybe<&2, C.Edge>
  for +q: Bool
  for +fs: List<&2, C.Floor>
  for +rest: List<&2, C.Boundary>
  for +s: Bool
  {Bool.and(Bool.and(C.edge_free.one(d, mc), q), Bool.and(C.boundaries_ok.one(mc, fs, rest), s))
    == Bool.and(Bool.and(Bool.and(C.edge_free.one(d, mc), True{}), Bool.and(C.boundaries_ok.one(mc, fs, Nil{}), True{})),
      Bool.and(Bool.and(q, s), Bool.and(C.boundaries_ok.one(mc, fs, rest), s))) : Bool}

def bsplit2(d, mc, q, fs, rest, s):
  match mc:
    case None{}:
      and_false(q)
    case Some{+dc}:
      split4(Bool.not(C.edge_same(d, dc)), q, C.edge_free(dc, fs, rest), s)

law bsplit:
  for mb: Maybe<&2, C.Edge>
  for +fs: List<&2, C.Floor>
  for +c: C.Boundary
  for +rest: List<&2, C.Boundary>
  {Bool.and(C.boundaries_ok.one(mb, fs, c <> rest), C.boundaries_ok(fs, c <> rest))
    == Bool.and(Bool.and(C.boundaries_ok.one(mb, fs, [c]), C.boundaries_ok(fs, [c])),
      Bool.and(Bool.and(C.boundaries_ok.one(mb, fs, rest), C.boundaries_ok(fs, rest)), C.boundaries_ok(fs, c <> rest))) : Bool}

def bsplit(mb, fs, c, rest):
  match mb:
    case None{}:
      {==}
    case Some{+d}:
      bsplit2(d, C.boundary_edge(fs, c), C.edge_free(d, fs, rest), fs, rest, C.boundaries_ok(fs, rest))

def L.boundaries_ok_split(fs, b, c, rest):
  +fs2 = fs
  +c2 = c
  +rest2 = rest
  bsplit(C.boundary_edge(fs2, b), fs2, c2, rest2)

def L.valid_parts(r, fs, bs, js):
  {==}

# Columns
# -------

def clash2(e: {True{} == False{} : Bool}) -> Empty:
  clash(Equal.sym(Bool, True{}, False{}, e))

law gap_next:
  for n: Nat
  {Nat.is_eq(C.gap(n, 1n+n), 0n) == False{} : Bool}

def gap_next(n):
  match n:
    case 0n:
      {==}
    case 1n+p:
      gap_next(p)

law gap_prev:
  for n: Nat
  {Nat.is_eq(C.gap(1n+n, n), 0n) == False{} : Bool}

def gap_prev(n):
  match n:
    case 0n:
      {==}
    case 1n+p:
      gap_prev(p)

law gap_next2:
  for n: Nat
  {Nat.is_eq(C.gap(n, 2n+n), 0n) == False{} : Bool}

def gap_next2(n):
  match n:
    case 0n:
      {==}
    case 1n+p:
      gap_next2(p)

law gap_prev2:
  for n: Nat
  {Nat.is_eq(C.gap(2n+n, n), 0n) == False{} : Bool}

def gap_prev2(n):
  match n:
    case 0n:
      {==}
    case 1n+p:
      gap_prev2(p)

law same_succ:
  for x: C.Int
  {C.Int.same(x, C.Int.succ(x)) == False{} : Bool}

def same_succ(x):
  match x:
    case C.Pos{n}:
      gap_next(n)
    case C.Neg{0n}:
      {==}
    case C.Neg{1n+n}:
      gap_prev(n)

law same_pred:
  for x: C.Int
  {C.Int.same(x, C.Int.pred(x)) == False{} : Bool}

def same_pred(x):
  match x:
    case C.Pos{0n}:
      {==}
    case C.Pos{1n+n}:
      gap_prev(n)
    case C.Neg{n}:
      gap_next(n)

law same_succ_pred:
  for x: C.Int
  {C.Int.same(C.Int.succ(x), C.Int.pred(x)) == False{} : Bool}

def same_succ_pred(x):
  match x:
    case C.Pos{0n}:
      {==}
    case C.Pos{1n+n}:
      gap_prev2(n)
    case C.Neg{0n}:
      {==}
    case C.Neg{1n+n}:
      gap_next2(n)

law pick_north:
  for sz: Bool
  for e: Bool
  for w: Bool
  {C.side_to.pick(True{}, sz, e, w, False{}, True{}) == Some{C.North{}} : Maybe<&2, C.Side>}

def pick_north(sz, e, w):
  match sz e w:
    case True{} True{} True{}:
      {==}
    case True{} True{} False{}:
      {==}
    case True{} False{} True{}:
      {==}
    case True{} False{} False{}:
      {==}
    case False{} True{} True{}:
      {==}
    case False{} True{} False{}:
      {==}
    case False{} False{} True{}:
      {==}
    case False{} False{} False{}:
      {==}

law pick_south:
  for sz: Bool
  for e: Bool
  for w: Bool
  for n: Bool
  {C.side_to.pick(True{}, sz, e, w, True{}, n) == Some{C.South{}} : Maybe<&2, C.Side>}

def pick_south(sz, e, w, n):
  match sz e w n:
    case True{} True{} True{} True{}:
      {==}
    case True{} True{} True{} False{}:
      {==}
    case True{} True{} False{} True{}:
      {==}
    case True{} True{} False{} False{}:
      {==}
    case True{} False{} True{} True{}:
      {==}
    case True{} False{} True{} False{}:
      {==}
    case True{} False{} False{} True{}:
      {==}
    case True{} False{} False{} False{}:
      {==}
    case False{} True{} True{} True{}:
      {==}
    case False{} True{} True{} False{}:
      {==}
    case False{} True{} False{} True{}:
      {==}
    case False{} True{} False{} False{}:
      {==}
    case False{} False{} True{} True{}:
      {==}
    case False{} False{} True{} False{}:
      {==}
    case False{} False{} False{} True{}:
      {==}
    case False{} False{} False{} False{}:
      {==}

law pick_east:
  for w: Bool
  for s: Bool
  for n: Bool
  {C.side_to.pick(False{}, True{}, True{}, w, s, n) == Some{C.East{}} : Maybe<&2, C.Side>}

def pick_east(w, s, n):
  match w s n:
    case True{} True{} True{}:
      {==}
    case True{} True{} False{}:
      {==}
    case True{} False{} True{}:
      {==}
    case True{} False{} False{}:
      {==}
    case False{} True{} True{}:
      {==}
    case False{} True{} False{}:
      {==}
    case False{} False{} True{}:
      {==}
    case False{} False{} False{}:
      {==}

law pick_west:
  for s: Bool
  for n: Bool
  {C.side_to.pick(False{}, True{}, False{}, True{}, s, n) == Some{C.West{}} : Maybe<&2, C.Side>}

def pick_west(s, n):
  match s n:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

def cond(side: C.Side, sx: Bool, sz: Bool, e: Bool, w: Bool, s: Bool, n: Bool) -> Bool:
  match side:
    case C.North{}:
      Bool.and(sx, n)
    case C.East{}:
      Bool.and(sz, e)
    case C.South{}:
      Bool.and(sx, s)
    case C.West{}:
      Bool.and(sz, w)

def cond_of(m: Maybe<&2, C.Side>, sx: Bool, sz: Bool, e: Bool, w: Bool, s: Bool, n: Bool) -> Bool:
  match m:
    case None{}:
      True{}
    case Some{side}:
      cond(side, sx, sz, e, w, s, n)

# Whatever side pick names, the two tests for that side hold.
law pick_cond:
  for +sx: Bool
  for +sz: Bool
  for +e: Bool
  for +w: Bool
  for +s: Bool
  for +n: Bool
  {cond_of(C.side_to.pick(sx, sz, e, w, s, n), sx, sz, e, w, s, n) == True{} : Bool}

def pick_cond(sx, sz, e, w, s, n):
  match sx sz e w s n:
    case True{} True{} True{} True{} True{} True{}:
      {==}
    case True{} True{} True{} True{} True{} False{}:
      {==}
    case True{} True{} True{} True{} False{} True{}:
      {==}
    case True{} True{} True{} True{} False{} False{}:
      {==}
    case True{} True{} True{} False{} True{} True{}:
      {==}
    case True{} True{} True{} False{} True{} False{}:
      {==}
    case True{} True{} True{} False{} False{} True{}:
      {==}
    case True{} True{} True{} False{} False{} False{}:
      {==}
    case True{} True{} False{} True{} True{} True{}:
      {==}
    case True{} True{} False{} True{} True{} False{}:
      {==}
    case True{} True{} False{} True{} False{} True{}:
      {==}
    case True{} True{} False{} True{} False{} False{}:
      {==}
    case True{} True{} False{} False{} True{} True{}:
      {==}
    case True{} True{} False{} False{} True{} False{}:
      {==}
    case True{} True{} False{} False{} False{} True{}:
      {==}
    case True{} True{} False{} False{} False{} False{}:
      {==}
    case True{} False{} True{} True{} True{} True{}:
      {==}
    case True{} False{} True{} True{} True{} False{}:
      {==}
    case True{} False{} True{} True{} False{} True{}:
      {==}
    case True{} False{} True{} True{} False{} False{}:
      {==}
    case True{} False{} True{} False{} True{} True{}:
      {==}
    case True{} False{} True{} False{} True{} False{}:
      {==}
    case True{} False{} True{} False{} False{} True{}:
      {==}
    case True{} False{} True{} False{} False{} False{}:
      {==}
    case True{} False{} False{} True{} True{} True{}:
      {==}
    case True{} False{} False{} True{} True{} False{}:
      {==}
    case True{} False{} False{} True{} False{} True{}:
      {==}
    case True{} False{} False{} True{} False{} False{}:
      {==}
    case True{} False{} False{} False{} True{} True{}:
      {==}
    case True{} False{} False{} False{} True{} False{}:
      {==}
    case True{} False{} False{} False{} False{} True{}:
      {==}
    case True{} False{} False{} False{} False{} False{}:
      {==}
    case False{} True{} True{} True{} True{} True{}:
      {==}
    case False{} True{} True{} True{} True{} False{}:
      {==}
    case False{} True{} True{} True{} False{} True{}:
      {==}
    case False{} True{} True{} True{} False{} False{}:
      {==}
    case False{} True{} True{} False{} True{} True{}:
      {==}
    case False{} True{} True{} False{} True{} False{}:
      {==}
    case False{} True{} True{} False{} False{} True{}:
      {==}
    case False{} True{} True{} False{} False{} False{}:
      {==}
    case False{} True{} False{} True{} True{} True{}:
      {==}
    case False{} True{} False{} True{} True{} False{}:
      {==}
    case False{} True{} False{} True{} False{} True{}:
      {==}
    case False{} True{} False{} True{} False{} False{}:
      {==}
    case False{} True{} False{} False{} True{} True{}:
      {==}
    case False{} True{} False{} False{} True{} False{}:
      {==}
    case False{} True{} False{} False{} False{} True{}:
      {==}
    case False{} True{} False{} False{} False{} False{}:
      {==}
    case False{} False{} True{} True{} True{} True{}:
      {==}
    case False{} False{} True{} True{} True{} False{}:
      {==}
    case False{} False{} True{} True{} False{} True{}:
      {==}
    case False{} False{} True{} True{} False{} False{}:
      {==}
    case False{} False{} True{} False{} True{} True{}:
      {==}
    case False{} False{} True{} False{} True{} False{}:
      {==}
    case False{} False{} True{} False{} False{} True{}:
      {==}
    case False{} False{} True{} False{} False{} False{}:
      {==}
    case False{} False{} False{} True{} True{} True{}:
      {==}
    case False{} False{} False{} True{} True{} False{}:
      {==}
    case False{} False{} False{} True{} False{} True{}:
      {==}
    case False{} False{} False{} True{} False{} False{}:
      {==}
    case False{} False{} False{} False{} True{} True{}:
      {==}
    case False{} False{} False{} False{} True{} False{}:
      {==}
    case False{} False{} False{} False{} False{} True{}:
      {==}
    case False{} False{} False{} False{} False{} False{}:
      {==}

def L.side_to_north(i, x, z, l, j, k):
  +x1 = x
  +z1 = z
  +sz = C.Int.same(z1, C.Int.pred(z1))
  +e = C.Int.same(C.Int.succ(x1), x1)
  +w = C.Int.same(C.Int.pred(x1), x1)
  +n = C.Int.same(C.Int.pred(z1), C.Int.pred(z1))
  %Equal.sym(Bool, C.Int.same(x1, x1), True{}, L.int_same_refl(x1)) : {C.side_to.pick(_, sz, e, w, C.Int.same(C.Int.succ(z1), C.Int.pred(z1)), n) == Some{C.North{}} : Maybe<&2, C.Side>}
  %Equal.sym(Bool, C.Int.same(C.Int.succ(z1), C.Int.pred(z1)), False{}, same_succ_pred(z1)) : {C.side_to.pick(True{}, sz, e, w, _, n) == Some{C.North{}} : Maybe<&2, C.Side>}
  %Equal.sym(Bool, n, True{}, L.int_same_refl(C.Int.pred(z1))) : {C.side_to.pick(True{}, sz, e, w, False{}, _) == Some{C.North{}} : Maybe<&2, C.Side>}
  pick_north(sz, e, w)

def L.side_to_south(i, x, z, l, j, k):
  +x1 = x
  +z1 = z
  +sz = C.Int.same(z1, C.Int.succ(z1))
  +e = C.Int.same(C.Int.succ(x1), x1)
  +w = C.Int.same(C.Int.pred(x1), x1)
  +n = C.Int.same(C.Int.pred(z1), C.Int.succ(z1))
  %Equal.sym(Bool, C.Int.same(x1, x1), True{}, L.int_same_refl(x1)) : {C.side_to.pick(_, sz, e, w, C.Int.same(C.Int.succ(z1), C.Int.succ(z1)), n) == Some{C.South{}} : Maybe<&2, C.Side>}
  %Equal.sym(Bool, C.Int.same(C.Int.succ(z1), C.Int.succ(z1)), True{}, L.int_same_refl(C.Int.succ(z1))) : {C.side_to.pick(True{}, sz, e, w, _, n) == Some{C.South{}} : Maybe<&2, C.Side>}
  pick_south(sz, e, w, n)

def L.side_to_east(i, x, z, l, j, k):
  +x1 = x
  +z1 = z
  +w = C.Int.same(C.Int.pred(x1), C.Int.succ(x1))
  +s = C.Int.same(C.Int.succ(z1), z1)
  +n = C.Int.same(C.Int.pred(z1), z1)
  %Equal.sym(Bool, C.Int.same(x1, C.Int.succ(x1)), False{}, same_succ(x1)) : {C.side_to.pick(_, C.Int.same(z1, z1), C.Int.same(C.Int.succ(x1), C.Int.succ(x1)), w, s, n) == Some{C.East{}} : Maybe<&2, C.Side>}
  %Equal.sym(Bool, C.Int.same(z1, z1), True{}, L.int_same_refl(z1)) : {C.side_to.pick(False{}, _, C.Int.same(C.Int.succ(x1), C.Int.succ(x1)), w, s, n) == Some{C.East{}} : Maybe<&2, C.Side>}
  %Equal.sym(Bool, C.Int.same(C.Int.succ(x1), C.Int.succ(x1)), True{}, L.int_same_refl(C.Int.succ(x1))) : {C.side_to.pick(False{}, True{}, _, w, s, n) == Some{C.East{}} : Maybe<&2, C.Side>}
  pick_east(w, s, n)

def L.side_to_west(i, x, z, l, j, k):
  +x1 = x
  +z1 = z
  +s = C.Int.same(C.Int.succ(z1), z1)
  +n = C.Int.same(C.Int.pred(z1), z1)
  %Equal.sym(Bool, C.Int.same(x1, C.Int.pred(x1)), False{}, same_pred(x1)) : {C.side_to.pick(_, C.Int.same(z1, z1), C.Int.same(C.Int.succ(x1), C.Int.pred(x1)), C.Int.same(C.Int.pred(x1), C.Int.pred(x1)), s, n) == Some{C.West{}} : Maybe<&2, C.Side>}
  %Equal.sym(Bool, C.Int.same(z1, z1), True{}, L.int_same_refl(z1)) : {C.side_to.pick(False{}, _, C.Int.same(C.Int.succ(x1), C.Int.pred(x1)), C.Int.same(C.Int.pred(x1), C.Int.pred(x1)), s, n) == Some{C.West{}} : Maybe<&2, C.Side>}
  %Equal.sym(Bool, C.Int.same(C.Int.succ(x1), C.Int.pred(x1)), False{}, same_succ_pred(x1)) : {C.side_to.pick(False{}, True{}, _, C.Int.same(C.Int.pred(x1), C.Int.pred(x1)), s, n) == Some{C.West{}} : Maybe<&2, C.Side>}
  %Equal.sym(Bool, C.Int.same(C.Int.pred(x1), C.Int.pred(x1)), True{}, L.int_same_refl(C.Int.pred(x1))) : {C.side_to.pick(False{}, True{}, False{}, _, s, n) == Some{C.West{}} : Maybe<&2, C.Side>}
  pick_west(s, n)

# What side_to's answer says about the two columns.
law side_sound:
  for +ax: C.Int
  for +az: C.Int
  for +bx: C.Int
  for +bz: C.Int
  for -side: C.Side
  for h: {C.side_to.pick(C.Int.same(ax, bx), C.Int.same(az, bz), C.Int.same(C.Int.succ(ax), bx),
    C.Int.same(C.Int.pred(ax), bx), C.Int.same(C.Int.succ(az), bz), C.Int.same(C.Int.pred(az), bz)) == Some{side} : Maybe<&2, C.Side>}
  {cond(side, C.Int.same(ax, bx), C.Int.same(az, bz), C.Int.same(C.Int.succ(ax), bx),
    C.Int.same(C.Int.pred(ax), bx), C.Int.same(C.Int.succ(az), bz), C.Int.same(C.Int.pred(az), bz)) == True{} : Bool}

def side_sound(ax, az, bx, bz, side, h):
  +sx = C.Int.same(ax, bx)
  +sz = C.Int.same(az, bz)
  +e = C.Int.same(C.Int.succ(ax), bx)
  +w = C.Int.same(C.Int.pred(ax), bx)
  +s = C.Int.same(C.Int.succ(az), bz)
  +n = C.Int.same(C.Int.pred(az), bz)
  %h : {cond_of(_, sx, sz, e, w, s, n) == True{} : Bool}
  pick_cond(sx, sz, e, w, s, n)

law same_both:
  for +p: C.Int
  for +q: C.Int
  for +a: C.Int
  for +b: C.Int
  for +h: {Bool.and(C.Int.same(p, a), C.Int.same(q, b)) == True{} : Bool}
  {p == a : C.Int} & {q == b : C.Int}

def same_both(p, q, a, b, h):
  (L.int_same_eq(p, a, and_l(C.Int.same(p, a), C.Int.same(q, b), h)),
    L.int_same_eq(q, b, and_r(C.Int.same(p, a), C.Int.same(q, b), h)))

def meet(-A: Data, -a: A, -b: A, -c: A, ab: {a == b : A}, ac: {a == c : A}) -> {b == c : A}:
  Equal.trans(A, b, a, c, Equal.sym(A, a, b, ab), ac)

def swap_pair(-x: C.Int, -z: C.Int, -x2: C.Int, -z2: C.Int, p: {z == z2 : C.Int} & {x == x2 : C.Int}) -> {x == x2 : C.Int} & {z == z2 : C.Int}:
  match p:
    case (ez, ex):
      (ex, ez)

def unique.join(
  -x: C.Int, -z: C.Int, -x2: C.Int, -z2: C.Int, -px: C.Int, -pz: C.Int,
  hb: {px == x : C.Int} & {pz == z : C.Int},
  hc: {px == x2 : C.Int} & {pz == z2 : C.Int}
) -> {x == x2 : C.Int} & {z == z2 : C.Int}:
  match hb:
    case (bx, bz):
      match hc:
        case (cx, cz):
          (meet(C.Int, px, x, x2, bx, cx), meet(C.Int, pz, z, z2, bz, cz))

law unique.go:
  for +ax: C.Int
  for +az: C.Int
  for side: C.Side
  for +x: C.Int
  for +z: C.Int
  for +x2: C.Int
  for +z2: C.Int
  for +hb: {cond(side, C.Int.same(ax, x), C.Int.same(az, z), C.Int.same(C.Int.succ(ax), x),
    C.Int.same(C.Int.pred(ax), x), C.Int.same(C.Int.succ(az), z), C.Int.same(C.Int.pred(az), z)) == True{} : Bool}
  for +hc: {cond(side, C.Int.same(ax, x2), C.Int.same(az, z2), C.Int.same(C.Int.succ(ax), x2),
    C.Int.same(C.Int.pred(ax), x2), C.Int.same(C.Int.succ(az), z2), C.Int.same(C.Int.pred(az), z2)) == True{} : Bool}
  {x == x2 : C.Int} & {z == z2 : C.Int}

def unique.go(ax, az, side, x, z, x2, z2, hb, hc):
  match side:
    case C.North{}:
      unique.join(x, z, x2, z2, ax, C.Int.pred(az), same_both(ax, C.Int.pred(az), x, z, hb), same_both(ax, C.Int.pred(az), x2, z2, hc))
    case C.South{}:
      unique.join(x, z, x2, z2, ax, C.Int.succ(az), same_both(ax, C.Int.succ(az), x, z, hb), same_both(ax, C.Int.succ(az), x2, z2, hc))
    case C.East{}:
      swap_pair(x, z, x2, z2, unique.join(z, x, z2, x2, az, C.Int.succ(ax), same_both(az, C.Int.succ(ax), z, x, hb), same_both(az, C.Int.succ(ax), z2, x2, hc)))
    case C.West{}:
      swap_pair(x, z, x2, z2, unique.join(z, x, z2, x2, az, C.Int.pred(ax), same_both(az, C.Int.pred(ax), z, x, hb), same_both(az, C.Int.pred(ax), z2, x2, hc)))

def L.side_to_unique(a, s, i, x, z, l, j, x2, z2, l2, b, c):
  match a:
    case C.Floor{ia, +ax, +az, al}:
      +x1 = x
      +z1 = z
      +x3 = x2
      +z3 = z2
      +hb = side_sound(ax, az, x1, z1, s, b)
      +hc = side_sound(ax, az, x3, z3, s, c)
      unique.go(ax, az, s, x1, z1, x3, z3, hb, hc)

def rev.north(ib: Nat, bl: C.Int, ia: Nat, al: C.Int, +ax: C.Int, +az: C.Int, -bx: C.Int, -bz: C.Int,
  p: {ax == bx : C.Int} & {C.Int.pred(az) == bz : C.Int}
) -> {C.side_to(C.Floor{ib, bx, bz, bl}, C.Floor{ia, ax, az, al}) == Some{C.South{}} : Maybe<&2, C.Side>}:
  match p:
    case (ex, ez):
      %ex : {C.side_to(C.Floor{ib, _, bz, bl}, C.Floor{ia, ax, az, al}) == Some{C.South{}} : Maybe<&2, C.Side>}
      %ez : {C.side_to(C.Floor{ib, ax, _, bl}, C.Floor{ia, ax, az, al}) == Some{C.South{}} : Maybe<&2, C.Side>}
      %L.int_succ_pred(az) : {C.side_to(C.Floor{ib, ax, C.Int.pred(az), bl}, C.Floor{ia, ax, _, al}) == Some{C.South{}} : Maybe<&2, C.Side>}
      L.side_to_south(ib, ax, C.Int.pred(az), bl, ia, al)

def rev.south(ib: Nat, bl: C.Int, ia: Nat, al: C.Int, +ax: C.Int, +az: C.Int, -bx: C.Int, -bz: C.Int,
  p: {ax == bx : C.Int} & {C.Int.succ(az) == bz : C.Int}
) -> {C.side_to(C.Floor{ib, bx, bz, bl}, C.Floor{ia, ax, az, al}) == Some{C.North{}} : Maybe<&2, C.Side>}:
  match p:
    case (ex, ez):
      %ex : {C.side_to(C.Floor{ib, _, bz, bl}, C.Floor{ia, ax, az, al}) == Some{C.North{}} : Maybe<&2, C.Side>}
      %ez : {C.side_to(C.Floor{ib, ax, _, bl}, C.Floor{ia, ax, az, al}) == Some{C.North{}} : Maybe<&2, C.Side>}
      %L.int_pred_succ(az) : {C.side_to(C.Floor{ib, ax, C.Int.succ(az), bl}, C.Floor{ia, ax, _, al}) == Some{C.North{}} : Maybe<&2, C.Side>}
      L.side_to_north(ib, ax, C.Int.succ(az), bl, ia, al)

def rev.east(ib: Nat, bl: C.Int, ia: Nat, al: C.Int, +ax: C.Int, +az: C.Int, -bx: C.Int, -bz: C.Int,
  p: {az == bz : C.Int} & {C.Int.succ(ax) == bx : C.Int}
) -> {C.side_to(C.Floor{ib, bx, bz, bl}, C.Floor{ia, ax, az, al}) == Some{C.West{}} : Maybe<&2, C.Side>}:
  match p:
    case (ez, ex):
      %ex : {C.side_to(C.Floor{ib, _, bz, bl}, C.Floor{ia, ax, az, al}) == Some{C.West{}} : Maybe<&2, C.Side>}
      %ez : {C.side_to(C.Floor{ib, C.Int.succ(ax), _, bl}, C.Floor{ia, ax, az, al}) == Some{C.West{}} : Maybe<&2, C.Side>}
      %L.int_pred_succ(ax) : {C.side_to(C.Floor{ib, C.Int.succ(ax), az, bl}, C.Floor{ia, _, az, al}) == Some{C.West{}} : Maybe<&2, C.Side>}
      L.side_to_west(ib, C.Int.succ(ax), az, bl, ia, al)

def rev.west(ib: Nat, bl: C.Int, ia: Nat, al: C.Int, +ax: C.Int, +az: C.Int, -bx: C.Int, -bz: C.Int,
  p: {az == bz : C.Int} & {C.Int.pred(ax) == bx : C.Int}
) -> {C.side_to(C.Floor{ib, bx, bz, bl}, C.Floor{ia, ax, az, al}) == Some{C.East{}} : Maybe<&2, C.Side>}:
  match p:
    case (ez, ex):
      %ex : {C.side_to(C.Floor{ib, _, bz, bl}, C.Floor{ia, ax, az, al}) == Some{C.East{}} : Maybe<&2, C.Side>}
      %ez : {C.side_to(C.Floor{ib, C.Int.pred(ax), _, bl}, C.Floor{ia, ax, az, al}) == Some{C.East{}} : Maybe<&2, C.Side>}
      %L.int_succ_pred(ax) : {C.side_to(C.Floor{ib, C.Int.pred(ax), az, bl}, C.Floor{ia, _, az, al}) == Some{C.East{}} : Maybe<&2, C.Side>}
      L.side_to_east(ib, C.Int.pred(ax), az, bl, ia, al)

def L.opposite_reverses(a, b, s, beside):
  match a b s:
    case C.Floor{ia, +ax, +az, al} C.Floor{ib, +bx, +bz, bl} C.North{}:
      rev.north(ib, bl, ia, al, ax, az, bx, bz, same_both(ax, C.Int.pred(az), bx, bz, side_sound(ax, az, bx, bz, C.North{}, beside)))
    case C.Floor{ia, +ax, +az, al} C.Floor{ib, +bx, +bz, bl} C.South{}:
      rev.south(ib, bl, ia, al, ax, az, bx, bz, same_both(ax, C.Int.succ(az), bx, bz, side_sound(ax, az, bx, bz, C.South{}, beside)))
    case C.Floor{ia, +ax, +az, al} C.Floor{ib, +bx, +bz, bl} C.East{}:
      rev.east(ib, bl, ia, al, ax, az, bx, bz, same_both(az, C.Int.succ(ax), bz, bx, side_sound(ax, az, bx, bz, C.East{}, beside)))
    case C.Floor{ia, +ax, +az, al} C.Floor{ib, +bx, +bz, bl} C.West{}:
      rev.west(ib, bl, ia, al, ax, az, bx, bz, same_both(az, C.Int.pred(ax), bz, bx, side_sound(ax, az, bx, bz, C.West{}, beside)))

# Elevation
# ---------

law add_succ:
  for a: Nat
  for -b: Nat
  {Nat.add(a, 1n+b) == 1n+Nat.add(a, b) : Nat}

def add_succ(a, b):
  match a:
    case 0n:
      {==}
    case 1n+p:
      %add_succ(p, b) : {1n+Nat.add(p, 1n+b) == 1n+_ : Nat}
      {==}

law add_comm:
  for a: Nat
  for +b: Nat
  {Nat.add(a, b) == Nat.add(b, a) : Nat}

def add_comm(a, b):
  match a:
    case 0n:
      Equal.sym(Nat, Nat.add(b, 0n), b, add_zero(b))
    case 1n+p:
      %Equal.sym(Nat, Nat.add(b, 1n+p), 1n+Nat.add(b, p), add_succ(b, p)) : {1n+Nat.add(p, b) == _ : Nat}
      %add_comm(p, b) : {1n+Nat.add(p, b) == 1n+_ : Nat}
      {==}

def L.dist_sym(a, b):
  match a b:
    case C.Pos{m} C.Pos{n}:
      gap_sym(m, n)
    case C.Neg{m} C.Neg{n}:
      gap_sym(m, n)
    case C.Pos{m} C.Neg{+n}:
      %add_comm(m, n) : {1n+Nat.add(m, n) == 1n+_ : Nat}
      {==}
    case C.Neg{m} C.Pos{+n}:
      %add_comm(m, n) : {1n+Nat.add(m, n) == 1n+_ : Nat}
      {==}

def L.dist_shift(a, b):
  match a b:
    case C.Pos{m} C.Pos{n}:
      {==}
    case C.Neg{0n} C.Neg{0n}:
      {==}
    case C.Neg{0n} C.Neg{1n+n}:
      {==}
    case C.Neg{1n+m} C.Neg{0n}:
      {==}
    case C.Neg{1n+m} C.Neg{1n+n}:
      {==}
    case C.Pos{m} C.Neg{0n}:
      {==}
    case C.Pos{m} C.Neg{1n+n}:
      %Equal.sym(Nat, Nat.add(m, 1n+n), 1n+Nat.add(m, n), add_succ(m, n)) : {2n+Nat.add(m, n) == 1n+_ : Nat}
      {==}
    case C.Neg{0n} C.Pos{n}:
      {==}
    case C.Neg{1n+m} C.Pos{n}:
      %Equal.sym(Nat, Nat.add(m, 1n+n), 1n+Nat.add(m, n), add_succ(m, n)) : {1n+_ == 2n+Nat.add(m, n) : Nat}
      {==}

def L.dist_from_zero(n):
  sub_zero(n)

# Headings
# --------

def L.turn_zero(h):
  %add_zero(h) : {Nat.mod(Nat.add(h, 0n), 32n) == Nat.mod(_, 32n) : Nat}
  {==}

def L.choose_requested(exits, req, max, hit):
  %Equal.sym(Bool, C.member(exits, req), True{}, hit) : {C.choose.pick(exits, req, max, _) == Some{req} : Maybe<&2, Nat>}
  {==}

# Neighbour links
# ---------------

law wall_side:
  for +m: C.Plan
  for +a: C.Floor
  for +b: C.Floor
  for +s: C.Side
  for ok: Bool
  for wall: {Bool.or(C.is_wall(C.face_on(m, C.Plan.boundaries(m), C.edge(a, s))),
    C.is_wall(C.face_on(m, C.Plan.boundaries(m), C.edge(b, C.opposite(s))))) == True{} : Bool}
  {L.is_none(C.step.side(m, a, b, Some{s}, ok)) == True{} : Bool}

def wall_side(m, a, b, s, ok, wall):
  match ok:
    case False{}:
      {==}
    case True{}:
      +fa = C.face_on(m, C.Plan.boundaries(m), C.edge(a, s))
      +fb = C.face_on(m, C.Plan.boundaries(m), C.edge(b, C.opposite(s)))
      %Equal.sym(Bool, Bool.or(C.is_wall(fa), C.is_wall(fb)), True{}, wall) : {L.is_none(C.travel.pick(_, Bool.or(C.is_door(fa), C.is_door(fb)))) == True{} : Bool}
      {==}

def L.wall_blocks(m, a, b, s, beside, wall):
  +m2 = m
  +a2 = a
  +b2 = b
  +s2 = s
  %Equal.sym(Maybe<&2, C.Side>, C.side_to(a2, b2), Some{s2}, beside) : {L.is_none(C.step.side(m2, a2, b2, _,
    C.matches(C.Plan.reach(m2), C.Floor.level(a2), C.Floor.level(b2)))) == True{} : Bool}
  wall_side(m2, a2, b2, s2, C.matches(C.Plan.reach(m2), C.Floor.level(a2), C.Floor.level(b2)), wall)

law far_side:
  for +m: C.Plan
  for +a: C.Floor
  for +b: C.Floor
  for side: Maybe<&2, C.Side>
  {L.is_none(C.step.side(m, a, b, side, False{})) == True{} : Bool}

def far_side(m, a, b, side):
  match side:
    case None{}:
      {==}
    case Some{s}:
      {==}

def L.reach_blocks(m, a, b, far):
  +m2 = m
  +a2 = a
  +b2 = b
  %Equal.sym(Bool, C.matches(C.Plan.reach(m2), C.Floor.level(a2), C.Floor.level(b2)), False{}, far) : {L.is_none(C.step.side(m2, a2, b2, C.side_to(a2, b2), _)) == True{} : Bool}
  far_side(m2, a2, b2, C.side_to(a2, b2))

law apart_side:
  for +m: C.Plan
  for +a: C.Floor
  for +b: C.Floor
  for ok: Bool
  {L.is_none(C.step.side(m, a, b, None{}, ok)) == True{} : Bool}

def apart_side(m, a, b, ok):
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def L.apart_unlinked(m, a, b, apart):
  +m2 = m
  +a2 = a
  +b2 = b
  %Equal.sym(Maybe<&2, C.Side>, C.side_to(a2, b2), None{}, apart) : {L.is_none(C.step.side(m2, a2, b2, _,
    C.matches(C.Plan.reach(m2), C.Floor.level(a2), C.Floor.level(b2)))) == True{} : Bool}
  apart_side(m2, a2, b2, C.matches(C.Plan.reach(m2), C.Floor.level(a2), C.Floor.level(b2)))

law open_pick:
  for door: Bool
  {C.travel.pick(False{}, door) == Some{L.door_or_walk(door)} : Maybe<&2, C.Travel>}

def open_pick(door):
  match door:
    case False{}:
      {==}
    case True{}:
      {==}

def L.open_travel(m, a, b, s, beside, near, clear):
  +m2 = m
  +a2 = a
  +b2 = b
  +s2 = s
  +fa = C.face_on(m2, C.Plan.boundaries(m2), C.edge(a2, s2))
  +fb = C.face_on(m2, C.Plan.boundaries(m2), C.edge(b2, C.opposite(s2)))
  +door = Bool.or(C.is_door(fa), C.is_door(fb))
  %Equal.sym(Maybe<&2, C.Side>, C.side_to(a2, b2), Some{s2}, beside) : {C.step.side(m2, a2, b2, _,
    C.matches(C.Plan.reach(m2), C.Floor.level(a2), C.Floor.level(b2))) == Some{L.door_or_walk(door)} : Maybe<&2, C.Travel>}
  %Equal.sym(Bool, C.matches(C.Plan.reach(m2), C.Floor.level(a2), C.Floor.level(b2)), True{}, near) : {C.step.side(m2, a2, b2, Some{s2}, _)
    == Some{L.door_or_walk(door)} : Maybe<&2, C.Travel>}
  %Equal.sym(Bool, Bool.or(C.is_wall(fa), C.is_wall(fb)), False{}, clear) : {C.travel.pick(_, door) == Some{L.door_or_walk(door)} : Maybe<&2, C.Travel>}
  open_pick(door)

# Directed connections
# --------------------

law put_count:
  for +f: C.Floor
  for +g: C.Floor
  for st: Maybe<&2, C.Travel>
  for +r: List<&2, C.Link>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.count(C.put_step(f, g, st, r), a, b, t)
    == Nat.add(L.one_if(Bool.and(Nat.is_eq(C.Floor.id(f), a), Bool.and(Nat.is_eq(C.Floor.id(g), b), L.travel_is(st, t)))),
      L.count(r, a, b, t)) : Nat}

def put_count(f, g, st, r, a, b, t):
  match st:
    case None{}:
      %and_false2(Nat.is_eq(C.Floor.id(f), a), Nat.is_eq(C.Floor.id(g), b)) : {L.count(r, a, b, t) == Nat.add(L.one_if(_), L.count(r, a, b, t)) : Nat}
      {==}
    case Some{u}:
      {==}

law steps_from_count:
  for +m: C.Plan
  for +f: C.Floor
  for fbs: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.count(C.steps_from(m, f, fbs), a, b, t) == L.pair_count.from(m, f, fbs, a, b, t) : Nat}

def steps_from_count(m, f, fbs, a, b, t):
  match fbs:
    case Nil{}:
      {==}
    case Con{+g, +rest}:
      +lhs = L.count(C.put_step(f, g, C.step(m, f, g), C.steps_from(m, f, rest)), a, b, t)
      %steps_from_count(m, f, rest, a, b, t) : {lhs == Nat.add(L.pair_count.one(m, f, g, a, b, t), _) : Nat}
      put_count(f, g, C.step(m, f, g), C.steps_from(m, f, rest), a, b, t)

law steps_count:
  for +m: C.Plan
  for fas: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.count(C.steps(m, fas), a, b, t) == L.pair_count(m, fas, a, b, t) : Nat}

def steps_count(m, fas, a, b, t):
  match fas:
    case Nil{}:
      {==}
    case Con{+f, +rest}:
      +sf = C.steps_from(m, f, C.Plan.floors(m))
      +st = C.steps(m, rest)
      +lhs = L.count(List.append(&2, C.Link, sf, st), a, b, t)
      %steps_from_count(m, f, C.Plan.floors(m), a, b, t) : {lhs == Nat.add(_, L.pair_count(m, rest, a, b, t)) : Nat}
      %steps_count(m, rest, a, b, t) : {lhs == Nat.add(L.count(sf, a, b, t), _) : Nat}
      count_append(sf, st, a, b, t)

law portal_other:
  for t: C.Travel
  for walk: {L.is_portal(t) == False{} : Bool}
  {L.travel_same(C.Portal{}, t) == False{} : Bool}

def portal_other(t, walk):
  match t:
    case C.Walk{}:
      {==}
    case C.Through{}:
      {==}
    case C.Portal{}:
      Empty.absurd({True{} == False{} : Bool}, clash2(walk))

law jumps_zero:
  for js: List<&2, C.Jump>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  for +walk: {L.is_portal(t) == False{} : Bool}
  {L.count(C.jumps(js), a, b, t) == 0n : Nat}

def jumps_zero(js, a, b, t, walk):
  match js:
    case Nil{}:
      {==}
    case Con{C.Jump{+s, +d}, +rest}:
      +rc = L.count(C.jumps(rest), a, b, t)
      %Equal.sym(Bool, L.travel_same(C.Portal{}, t), False{}, portal_other(t, walk)) : {Nat.add(L.one_if(Bool.and(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), _))), rc) == 0n : Nat}
      %and_false2(Nat.is_eq(s, a), Nat.is_eq(d, b)) : {Nat.add(L.one_if(_), rc) == 0n : Nat}
      jumps_zero(rest, a, b, t, walk)

law bridge:
  for m: C.Plan
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  for +walk: {L.is_portal(t) == False{} : Bool}
  {L.count(C.connect(m), a, b, t) == L.pair_count(m, C.Plan.floors(m), a, b, t) : Nat}

def bridge(m, a, b, t, walk):
  match m:
    case C.Plan{+r, +fs, +bs, +js}:
      +p = {C.Plan{r, fs, bs, js} : C.Plan}
      +st = C.steps(p, fs)
      +jt = C.jumps(js)
      +pc = L.pair_count(p, fs, a, b, t)
      +lhs = L.count(List.append(&2, C.Link, st, jt), a, b, t)
      %add_zero(pc) : {lhs == _ : Nat}
      %steps_count(p, fs, a, b, t) : {lhs == Nat.add(_, 0n) : Nat}
      %jumps_zero(js, a, b, t, walk) : {lhs == Nat.add(L.count(st, a, b, t), _) : Nat}
      count_append(st, jt, a, b, t)

def L.bridge(m, a, b, t, walk):
  +a2 = a
  +b2 = b
  +t2 = t
  +w = walk
  bridge(m, a2, b2, t2, w)

law pick_not_portal:
  for w: Bool
  for d: Bool
  {L.travel_is(C.travel.pick(w, d), C.Portal{}) == False{} : Bool}

def pick_not_portal(w, d):
  match w d:
    case True{} _:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

law side_not_portal:
  for +m: C.Plan
  for +a: C.Floor
  for +b: C.Floor
  for side: Maybe<&2, C.Side>
  for ok: Bool
  {L.travel_is(C.step.side(m, a, b, side, ok), C.Portal{}) == False{} : Bool}

def side_not_portal(m, a, b, side, ok):
  match side ok:
    case None{} _:
      {==}
    case Some{+s} False{}:
      {==}
    case Some{+s} True{}:
      +fa = C.face_on(m, C.Plan.boundaries(m), C.edge(a, s))
      +fb = C.face_on(m, C.Plan.boundaries(m), C.edge(b, C.opposite(s)))
      pick_not_portal(Bool.or(C.is_wall(fa), C.is_wall(fb)), Bool.or(C.is_door(fa), C.is_door(fb)))

law from_zero:
  for +m: C.Plan
  for +f: C.Floor
  for fbs: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  {L.pair_count.from(m, f, fbs, a, b, C.Portal{}) == 0n : Nat}

def from_zero(m, f, fbs, a, b):
  match fbs:
    case Nil{}:
      {==}
    case Con{+g, +rest}:
      +rc = L.pair_count.from(m, f, rest, a, b, C.Portal{})
      +ia = Nat.is_eq(C.Floor.id(f), a)
      +ib = Nat.is_eq(C.Floor.id(g), b)
      %Equal.sym(Bool, L.travel_is(C.step(m, f, g), C.Portal{}), False{},
        side_not_portal(m, f, g, C.side_to(f, g), C.matches(C.Plan.reach(m), C.Floor.level(f), C.Floor.level(g)))) : {Nat.add(L.one_if(Bool.and(ia, Bool.and(ib, _))), rc) == 0n : Nat}
      %and_false2(ia, ib) : {Nat.add(L.one_if(_), rc) == 0n : Nat}
      from_zero(m, f, rest, a, b)

law pc_zero:
  for +m: C.Plan
  for fas: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  {L.pair_count(m, fas, a, b, C.Portal{}) == 0n : Nat}

def pc_zero(m, fas, a, b):
  match fas:
    case Nil{}:
      {==}
    case Con{+f, +rest}:
      %Equal.sym(Nat, L.pair_count.from(m, f, C.Plan.floors(m), a, b, C.Portal{}), 0n, from_zero(m, f, C.Plan.floors(m), a, b)) : {Nat.add(_, L.pair_count(m, rest, a, b, C.Portal{})) == 0n : Nat}
      pc_zero(m, rest, a, b)

law jumps_count:
  for js: List<&2, C.Jump>
  for +a: Nat
  for +b: Nat
  {L.count(C.jumps(js), a, b, C.Portal{}) == L.jump_count(js, a, b) : Nat}

def jumps_count(js, a, b):
  match js:
    case Nil{}:
      {==}
    case Con{C.Jump{+s, +d}, +rest}:
      +x = L.one_if(Bool.and(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), True{})))
      +lhs = Nat.add(x, L.count(C.jumps(rest), a, b, C.Portal{}))
      %and_true(Nat.is_eq(d, b)) : {lhs == Nat.add(L.one_if(Bool.and(Nat.is_eq(s, a), _)), L.jump_count(rest, a, b)) : Nat}
      %jumps_count(rest, a, b) : {lhs == Nat.add(x, _) : Nat}
      {==}

law one_way:
  for m: C.Plan
  for +a: Nat
  for +b: Nat
  {L.count(C.connect(m), a, b, C.Portal{}) == L.jump_count(L.Plan.jumps(m), a, b) : Nat}

def one_way(m, a, b):
  match m:
    case C.Plan{+r, +fs, +bs, +js}:
      +p = {C.Plan{r, fs, bs, js} : C.Plan}
      +st = C.steps(p, fs)
      +jt = C.jumps(js)
      +lhs = L.count(List.append(&2, C.Link, st, jt), a, b, C.Portal{})
      %jumps_count(js, a, b) : {lhs == _ : Nat}
      %Equal.trans(Nat, L.count(st, a, b, C.Portal{}), L.pair_count(p, fs, a, b, C.Portal{}), 0n,
        steps_count(p, fs, a, b, C.Portal{}), pc_zero(p, fs, a, b)) : {lhs == Nat.add(_, L.count(jt, a, b, C.Portal{})) : Nat}
      count_append(st, jt, a, b, C.Portal{})

def L.one_way(m, a, b):
  +a2 = a
  +b2 = b
  one_way(m, a2, b2)

# Continuation
# ------------

def some_eq(-h: Nat, -c: Nat, e: {Some{h} == Some{c} : Maybe<&2, Nat>}) -> {h == c : Nat}:
  Equal.cong(Maybe<&2, Nat>, Nat, mm => Maybe.default(&2, Nat, mm, 0n), Some{h}, Some{c}, e)

def none_some(-c: Nat, e: {None{} == Some{c} : Maybe<&2, Nat>}) -> Empty:
  clash(Equal.cong(Maybe<&2, Nat>, Bool, mm => Maybe.is_some(&2, Nat, mm), None{}, Some{c}, e))

def some_none(-c: Nat, e: {Some{c} == None{} : Maybe<&2, Nat>}) -> Empty:
  none_some(c, Equal.sym(Maybe<&2, Nat>, Some{c}, None{}, e))

law or_true_r:
  for a: Bool
  {Bool.or(a, True{}) == True{} : Bool}

def or_true_r(a):
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

law dist_r:
  for e: Bool
  for m: Bool
  for o: Bool
  {Bool.or(Bool.and(e, o), Bool.and(m, o)) == Bool.and(Bool.or(e, m), o) : Bool}

def dist_r(e, m, o):
  match e m o:
    case True{} True{} True{}:
      {==}
    case True{} True{} False{}:
      {==}
    case True{} False{} True{}:
      {==}
    case True{} False{} False{}:
      {==}
    case False{} _ _:
      {==}

law le_zero:
  for n: Nat
  {Nat.is_le(0n, n) == True{} : Bool}

def le_zero(n):
  match n:
    case 0n:
      {==}
    case 1n+p:
      {==}

law gap_refl:
  for a: Nat
  {C.gap(a, a) == 0n : Nat}

def gap_refl(a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      gap_refl(p)

law keep_member:
  for ok: Bool
  for -x: Nat
  for -n: List<&2, Nat>
  for -c: Nat
  {C.member(C.keep(Nat, ok, x, n), c) == Bool.or(Bool.and(ok, Nat.is_eq(x, c)), C.member(n, c)) : Bool}

def keep_member(ok, x, n, c):
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

law near_swap.go:
  for +x: Nat
  for +c: Nat
  for +req: Nat
  for +max: Nat
  for hit: Bool
  for +e: {Nat.is_eq(x, c) == hit : Bool}
  {Bool.and(Nat.is_le(C.arc(x, req), max), Nat.is_eq(x, c)) == Bool.and(Nat.is_eq(x, c), Nat.is_le(C.arc(c, req), max)) : Bool}

def near_swap.go(x, c, req, max, hit, e):
  match hit:
    case False{}:
      %Equal.sym(Bool, Nat.is_eq(x, c), False{}, e) : {Bool.and(Nat.is_le(C.arc(x, req), max), _) == Bool.and(_, Nat.is_le(C.arc(c, req), max)) : Bool}
      and_false(Nat.is_le(C.arc(x, req), max))
    case True{}:
      %Equal.sym(Bool, Nat.is_eq(x, c), True{}, e) : {Bool.and(Nat.is_le(C.arc(x, req), max), _) == Bool.and(_, Nat.is_le(C.arc(c, req), max)) : Bool}
      %eq_sound(x, c, e) : {Bool.and(Nat.is_le(C.arc(x, req), max), True{}) == Nat.is_le(C.arc(_, req), max) : Bool}
      and_true(Nat.is_le(C.arc(x, req), max))

law near_member:
  for xs: List<&2, Nat>
  for +req: Nat
  for +max: Nat
  for +c: Nat
  {C.member(C.near(xs, req, max), c) == Bool.and(C.member(xs, c), Nat.is_le(C.arc(c, req), max)) : Bool}

def near_member(xs, req, max, c):
  match xs:
    case Nil{}:
      {==}
    case Con{+x, +t}:
      +ok = Nat.is_le(C.arc(x, req), max)
      +eq = Nat.is_eq(x, c)
      +o = Nat.is_le(C.arc(c, req), max)
      +mt = C.member(t, c)
      +lhs = C.member(C.keep(Nat, ok, x, C.near(t, req, max)), c)
      %dist_r(eq, mt, o) : {lhs == _ : Bool}
      %near_swap.go(x, c, req, max, eq, {==}) : {lhs == Bool.or(_, Bool.and(mt, o)) : Bool}
      %near_member(t, req, max, c) : {lhs == Bool.or(Bool.and(ok, eq), _) : Bool}
      keep_member(ok, x, C.near(t, req, max), c)

def meet_nat(-a: Nat, -b: Nat, -c: Nat, ab: {a == b : Nat}, ac: {a == c : Nat}) -> {b == c : Nat}:
  Equal.trans(Nat, b, a, c, Equal.sym(Nat, a, b, ab), ac)

law all_same_mem.go:
  for +y: Nat
  for +r: List<&2, Nat>
  for +h: Nat
  for +d: Nat
  for b: Bool
  for +eb: {Nat.is_eq(y, d) == b : Bool}
  for +ea: {Bool.and(Nat.is_eq(y, h), C.all_same(r, h)) == True{} : Bool}
  for em: {Bool.or(b, C.member(r, d)) == True{} : Bool}
  for ih: {C.all_same(r, h) == True{} : Bool} -> {C.member(r, d) == True{} : Bool} -> {d == h : Nat}
  {d == h : Nat}

def all_same_mem.go(y, r, h, d, b, eb, ea, em, ih):
  match b:
    case True{}:
      meet_nat(y, d, h, eq_sound(y, d, eb), eq_sound(y, h, and_l(Nat.is_eq(y, h), C.all_same(r, h), ea)))
    case False{}:
      ih(and_r(Nat.is_eq(y, h), C.all_same(r, h), ea), em)

law all_same_mem:
  for t: List<&2, Nat>
  for +h: Nat
  for +d: Nat
  for +ea: {C.all_same(t, h) == True{} : Bool}
  for em: {C.member(t, d) == True{} : Bool}
  {d == h : Nat}

def all_same_mem(t, h, d, ea, em):
  match t:
    case Nil{}:
      Empty.absurd({d == h : Nat}, clash(em))
    case Con{+y, +r}:
      all_same_mem.go(y, r, h, d, Nat.is_eq(y, d), {==}, ea, em, ea2 => em2 => all_same_mem(r, h, d, ea2, em2))

law only_unique.go:
  for +h: Nat
  for +t: List<&2, Nat>
  for +c: Nat
  for +d: Nat
  for s: Bool
  for es: {C.all_same(t, h) == s : Bool}
  for e: {C.only.pick(h, s) == Some{c} : Maybe<&2, Nat>}
  for k: Bool
  for +ek: {Nat.is_eq(h, d) == k : Bool}
  for md: {Bool.or(k, C.member(t, d)) == True{} : Bool}
  {d == c : Nat}

def only_unique.go(h, t, c, d, s, es, e, k, ek, md):
  match s:
    case False{}:
      Empty.absurd({d == c : Nat}, none_some(c, e))
    case True{}:
      match k:
        case True{}:
          meet_nat(h, d, c, eq_sound(h, d, ek), some_eq(h, c, e))
        case False{}:
          Equal.trans(Nat, d, h, c, all_same_mem(t, h, d, es, md), some_eq(h, c, e))

law only_unique:
  for xs: List<&2, Nat>
  for +c: Nat
  for +d: Nat
  for e: {C.only(xs) == Some{c} : Maybe<&2, Nat>}
  for md: {C.member(xs, d) == True{} : Bool}
  {d == c : Nat}

def only_unique(xs, c, d, e, md):
  match xs:
    case Nil{}:
      Empty.absurd({d == c : Nat}, none_some(c, e))
    case Con{+h, +t}:
      only_unique.go(h, t, c, d, C.all_same(t, h), {==}, e, Nat.is_eq(h, d), {==}, md)

law only_member.go:
  for +h: Nat
  for +t: List<&2, Nat>
  for +c: Nat
  for s: Bool
  for e: {C.only.pick(h, s) == Some{c} : Maybe<&2, Nat>}
  {C.member(h <> t, c) == True{} : Bool}

def only_member.go(h, t, c, s, e):
  match s:
    case False{}:
      Empty.absurd({C.member(h <> t, c) == True{} : Bool}, none_some(c, e))
    case True{}:
      %some_eq(h, c, e) : {Bool.or(Nat.is_eq(h, _), C.member(t, _)) == True{} : Bool}
      %Equal.sym(Bool, Nat.is_eq(h, h), True{}, eq_refl(h)) : {Bool.or(_, C.member(t, h)) == True{} : Bool}
      {==}

law only_member:
  for xs: List<&2, Nat>
  for +c: Nat
  for e: {C.only(xs) == Some{c} : Maybe<&2, Nat>}
  {C.member(xs, c) == True{} : Bool}

def only_member(xs, c, e):
  match xs:
    case Nil{}:
      Empty.absurd({C.member(Nil{}, c) == True{} : Bool}, none_some(c, e))
    case Con{+h, +t}:
      only_member.go(h, t, c, C.all_same(t, h), e)

law choose_sound.go:
  for +exits: List<&2, Nat>
  for +req: Nat
  for +max: Nat
  for +c: Nat
  for hit: Bool
  for eh: {C.member(exits, req) == hit : Bool}
  for got: {C.choose.pick(exits, req, max, hit) == Some{c} : Maybe<&2, Nat>}
  {Bool.and(C.member(exits, c), Nat.is_le(C.arc(c, req), max)) == True{} : Bool}

def choose_sound.go(exits, req, max, c, hit, eh, got):
  match hit:
    case True{}:
      %some_eq(req, c, got) : {Bool.and(C.member(exits, _), Nat.is_le(C.arc(_, req), max)) == True{} : Bool}
      %Equal.sym(Bool, C.member(exits, req), True{}, eh) : {Bool.and(_, Nat.is_le(C.arc(req, req), max)) == True{} : Bool}
      %Equal.sym(Nat, C.gap(req, req), 0n, gap_refl(req)) : {Nat.is_le(Nat.min(_, Nat.sub(32n, _)), max) == True{} : Bool}
      le_zero(max)
    case False{}:
      Equal.trans(Bool, Bool.and(C.member(exits, c), Nat.is_le(C.arc(c, req), max)), C.member(C.near(exits, req, max), c), True{},
        Equal.sym(Bool, C.member(C.near(exits, req, max), c), Bool.and(C.member(exits, c), Nat.is_le(C.arc(c, req), max)),
          near_member(exits, req, max, c)),
        only_member(C.near(exits, req, max), c, got))

def L.choose_sound(exits, req, max, c, got):
  +exits2 = exits
  +req2 = req
  +max2 = max
  +c2 = c
  choose_sound.go(exits2, req2, max2, c2, C.member(exits2, req2), {==}, got)

def L.choose_unique(exits, req, max, c, d, miss, got, near):
  +exits2 = exits
  +req2 = req
  +max2 = max
  +c2 = c
  +d2 = d
  +n = C.near(exits2, req2, max2)
  +got2 = Equal.trans(Maybe<&2, Nat>, C.only(n), C.choose(exits2, req2, max2), Some{c2},
    Equal.sym(Maybe<&2, Nat>, C.choose(exits2, req2, max2), C.only(n),
      Equal.cong(Bool, Maybe<&2, Nat>, v => C.choose.pick(exits2, req2, max2, v), C.member(exits2, req2), False{}, miss)),
    got)
  +md = Equal.trans(Bool, C.member(n, d2), Bool.and(C.member(exits2, d2), Nat.is_le(C.arc(d2, req2), max2)), True{},
    near_member(exits2, req2, max2, d2), near)
  only_unique(n, c2, d2, got2, md)

# Some w in xs other than h.
def other_in(xs: List<&2, Nat>, h: Nat) -> Type:
  Sigma<&1, &1, Nat, w => {Bool.and(C.member(xs, w), Bool.not(Nat.is_eq(w, h))) == True{} : Bool}>

def all_same_witness.step(
  +y: Nat, +r: List<&2, Nat>, +h: Nat,
  p: other_in(r, h)
) -> other_in(y <> r, h):
  match p:
    case (+w, +pw):
      +mw = and_l(C.member(r, w), Bool.not(Nat.is_eq(w, h)), pw)
      (w, both(Bool.or(Nat.is_eq(y, w), C.member(r, w)), Bool.not(Nat.is_eq(w, h)),
        Equal.trans(Bool, Bool.or(Nat.is_eq(y, w), C.member(r, w)), Bool.or(Nat.is_eq(y, w), True{}), True{},
          Equal.cong(Bool, Bool, v => Bool.or(Nat.is_eq(y, w), v), C.member(r, w), True{}, mw),
          or_true_r(Nat.is_eq(y, w))),
        and_r(C.member(r, w), Bool.not(Nat.is_eq(w, h)), pw)))

law all_same_witness.own:
  for +y: Nat
  for +r: List<&2, Nat>
  for +h: Nat
  for eb: {Nat.is_eq(y, h) == False{} : Bool}
  {Bool.and(C.member(y <> r, y), Bool.not(Nat.is_eq(y, h))) == True{} : Bool}

def all_same_witness.own(y, r, h, eb):
  %Equal.sym(Bool, Nat.is_eq(y, y), True{}, eq_refl(y)) : {Bool.and(Bool.or(_, C.member(r, y)), Bool.not(Nat.is_eq(y, h))) == True{} : Bool}
  %Equal.sym(Bool, Nat.is_eq(y, h), False{}, eb) : {Bool.not(_) == True{} : Bool}
  {==}

def all_same_witness.go(
  +y: Nat, +r: List<&2, Nat>, +h: Nat, b: Bool,
  +eb: {Nat.is_eq(y, h) == b : Bool},
  e: {Bool.and(b, C.all_same(r, h)) == False{} : Bool},
  ih: {C.all_same(r, h) == False{} : Bool} -> other_in(r, h)
) -> other_in(y <> r, h):
  match b:
    case False{}:
      (y, all_same_witness.own(y, r, h, eb))
    case True{}:
      all_same_witness.step(y, r, h, ih(e))

law all_same_witness:
  for t: List<&2, Nat>
  for +h: Nat
  for e: {C.all_same(t, h) == False{} : Bool}
  exs w: Nat
  {Bool.and(C.member(t, w), Bool.not(Nat.is_eq(w, h))) == True{} : Bool}

def all_same_witness(t, h, e):
  match t:
    case Nil{}:
      (0n, Empty.absurd({Bool.and(C.member(Nil{}, 0n), Bool.not(Nat.is_eq(0n, h))) == True{} : Bool}, clash2(e)))
    case Con{+y, +r}:
      all_same_witness.go(y, r, h, Nat.is_eq(y, h), {==}, e, e2 => all_same_witness(r, h, e2))

def only_none.mid(+h: Nat, +t: List<&2, Nat>, -c: Nat, hc: {h == c : Nat}, p: other_in(t, h)) -> other_in(h <> t, c):
  %hc : other_in(h <> t, _)
  all_same_witness.step(h, t, h, p)

def only_none.go(
  +h: Nat, +t: List<&2, Nat>, +c: Nat, s: Bool,
  +es: {C.all_same(t, h) == s : Bool},
  e: {C.only.pick(h, s) == None{} : Maybe<&2, Nat>},
  k: Bool,
  +ek: {Nat.is_eq(h, c) == k : Bool}
) -> other_in(h <> t, c):
  match s:
    case True{}:
      (0n, Empty.absurd({Bool.and(C.member(h <> t, 0n), Bool.not(Nat.is_eq(0n, c))) == True{} : Bool}, some_none(h, e)))
    case False{}:
      match k:
        case True{}:
          only_none.mid(h, t, c, eq_sound(h, c, ek), all_same_witness(t, h, es))
        case False{}:
          (h, all_same_witness.own(h, t, c, ek))

# A list with no single value, holding c, holds some other value.
def only_none(xs: List<&2, Nat>, +c: Nat, e: {C.only(xs) == None{} : Maybe<&2, Nat>}, mc: {C.member(xs, c) == True{} : Bool}) -> other_in(xs, c):
  match xs:
    case Nil{}:
      (0n, Empty.absurd({Bool.and(C.member(Nil{}, 0n), Bool.not(Nat.is_eq(0n, c))) == True{} : Bool}, clash(mc)))
    case Con{+h, +t}:
      only_none.go(h, t, c, C.all_same(t, h), {==}, e, Nat.is_eq(h, c), {==})

def amb(exits: List<&2, Nat>, req: Nat, max: Nat, c: Nat) -> Type:
  Sigma<&1, &1, Nat, d => {Bool.and(Bool.and(C.member(exits, d), Nat.is_le(C.arc(d, req), max)), Bool.not(Nat.is_eq(d, c))) == True{} : Bool}>

def amb.near(+exits: List<&2, Nat>, +req: Nat, +max: Nat, +c: Nat, +d: Nat,
  pd: {Bool.and(C.member(C.near(exits, req, max), d), Bool.not(Nat.is_eq(d, c))) == True{} : Bool}
) -> {Bool.and(Bool.and(C.member(exits, d), Nat.is_le(C.arc(d, req), max)), Bool.not(Nat.is_eq(d, c))) == True{} : Bool}:
  %near_member(exits, req, max, d) : {Bool.and(_, Bool.not(Nat.is_eq(d, c))) == True{} : Bool}
  pd

def amb.conv(+exits: List<&2, Nat>, +req: Nat, +max: Nat, +c: Nat, p: other_in(C.near(exits, req, max), c)) -> amb(exits, req, max, c):
  match p:
    case (+d, pd):
      (d, amb.near(exits, req, max, c, d, pd))

def amb.go(
  +exits: List<&2, Nat>, +req: Nat, +max: Nat, +c: Nat, hit: Bool,
  none: {C.choose.pick(exits, req, max, hit) == None{} : Maybe<&2, Nat>},
  near: {Bool.and(C.member(exits, c), Nat.is_le(C.arc(c, req), max)) == True{} : Bool}
) -> amb(exits, req, max, c):
  match hit:
    case True{}:
      (0n, Empty.absurd({Bool.and(Bool.and(C.member(exits, 0n), Nat.is_le(C.arc(0n, req), max)), Bool.not(Nat.is_eq(0n, c))) == True{} : Bool},
        some_none(req, none)))
    case False{}:
      amb.conv(exits, req, max, c, only_none(C.near(exits, req, max), c, none,
        Equal.trans(Bool, C.member(C.near(exits, req, max), c), Bool.and(C.member(exits, c), Nat.is_le(C.arc(c, req), max)), True{},
          near_member(exits, req, max, c), near)))

def L.choose_ambiguous(exits, req, max, c, none, near):
  +exits2 = exits
  +req2 = req
  +max2 = max
  +c2 = c
  amb.go(exits2, req2, max2, c2, C.member(exits2, req2), none, near)

# Integrity
# ---------

def pos_tr(-x: Nat, -y: Nat, e: {x == y : Nat}, h: {Nat.is_lt(0n, x) == True{} : Bool}) -> {Nat.is_lt(0n, y) == True{} : Bool}:
  %e : {Nat.is_lt(0n, _) == True{} : Bool}
  h

law ids_keep:
  for p: Bool
  for q: Bool
  for r: Bool
  for h: {Bool.and(p, q) == True{} : Bool}
  {Bool.and(p, Bool.or(r, q)) == True{} : Bool}

def ids_keep(p, q, r, h):
  match p q r:
    case True{} True{} True{}:
      {==}
    case True{} True{} False{}:
      {==}
    case True{} False{} _:
      Empty.absurd({Bool.and(True{}, Bool.or(r, False{})) == True{} : Bool}, clash(h))
    case False{} _ _:
      Empty.absurd({Bool.and(False{}, Bool.or(r, q)) == True{} : Bool}, clash(h))

law ids_hit:
  for p: Bool
  for r: Bool
  for u: Bool
  for -q: Bool
  for h: {Bool.and(p, Bool.and(r, u)) == True{} : Bool}
  {Bool.and(p, Bool.or(r, q)) == True{} : Bool}

def ids_hit(p, r, u, q, h):
  match p r:
    case True{} True{}:
      {==}
    case True{} False{}:
      Empty.absurd({Bool.and(True{}, Bool.or(False{}, q)) == True{} : Bool}, clash(h))
    case False{} _:
      Empty.absurd({Bool.and(False{}, Bool.or(r, q)) == True{} : Bool}, clash(h))

law or_left_and:
  for e: Bool
  for p: Bool
  for q: Bool
  for h: {Bool.and(p, q) == True{} : Bool}
  {Bool.and(Bool.or(e, p), q) == True{} : Bool}

def or_left_and(e, p, q, h):
  match e p q:
    case True{} _ True{}:
      {==}
    case False{} True{} True{}:
      {==}
    case _ False{} _:
      Empty.absurd({Bool.and(Bool.or(e, False{}), q) == True{} : Bool}, clash(h))
    case _ True{} False{}:
      Empty.absurd({Bool.and(Bool.or(e, True{}), False{}) == True{} : Bool}, clash(h))

law or_right_and:
  for e: Bool
  for -p: Bool
  for q: Bool
  for h: {Bool.and(e, q) == True{} : Bool}
  {Bool.and(Bool.or(e, p), q) == True{} : Bool}

def or_right_and(e, p, q, h):
  match e q:
    case True{} True{}:
      {==}
    case True{} False{}:
      Empty.absurd({Bool.and(True{}, False{}) == True{} : Bool}, clash(h))
    case False{} _:
      Empty.absurd({Bool.and(Bool.or(False{}, p), q) == True{} : Bool}, clash(h))

def sf_ids.go(
  +m: C.Plan, +f: C.Floor, +g: C.Floor, +rest: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel, c: Bool,
  ec: {Bool.and(Nat.is_eq(C.Floor.id(f), a), Bool.and(Nat.is_eq(C.Floor.id(g), b), L.travel_is(C.step(m, f, g), t))) == c : Bool},
  hit: {Nat.is_lt(0n, Nat.add(L.one_if(c), L.count(C.steps_from(m, f, rest), a, b, t))) == True{} : Bool},
  ih: {Nat.is_lt(0n, L.count(C.steps_from(m, f, rest), a, b, t)) == True{} : Bool} -> {Bool.and(Nat.is_eq(C.Floor.id(f), a), C.has_id(rest, b)) == True{} : Bool}
) -> {Bool.and(Nat.is_eq(C.Floor.id(f), a), Bool.or(Nat.is_eq(C.Floor.id(g), b), C.has_id(rest, b))) == True{} : Bool}:
  match c:
    case True{}:
      ids_hit(Nat.is_eq(C.Floor.id(f), a), Nat.is_eq(C.Floor.id(g), b), L.travel_is(C.step(m, f, g), t), C.has_id(rest, b), ec)
    case False{}:
      ids_keep(Nat.is_eq(C.Floor.id(f), a), C.has_id(rest, b), Nat.is_eq(C.Floor.id(g), b), ih(hit))

def sf_ids(+m: C.Plan, +f: C.Floor, fbs: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel,
  hit: {Nat.is_lt(0n, L.count(C.steps_from(m, f, fbs), a, b, t)) == True{} : Bool}
) -> {Bool.and(Nat.is_eq(C.Floor.id(f), a), C.has_id(fbs, b)) == True{} : Bool}:
  match fbs:
    case Nil{}:
      Empty.absurd({Bool.and(Nat.is_eq(C.Floor.id(f), a), False{}) == True{} : Bool}, clash(hit))
    case Con{+g, +rest}:
      +sr = C.steps_from(m, f, rest)
      +cond = Bool.and(Nat.is_eq(C.Floor.id(f), a), Bool.and(Nat.is_eq(C.Floor.id(g), b), L.travel_is(C.step(m, f, g), t)))
      sf_ids.go(m, f, g, rest, a, b, t, cond, {==},
        pos_tr(L.count(C.put_step(f, g, C.step(m, f, g), sr), a, b, t), Nat.add(L.one_if(cond), L.count(sr, a, b, t)),
          put_count(f, g, C.step(m, f, g), sr, a, b, t), hit),
        h => sf_ids(m, f, rest, a, b, t, h))

def st_ids.go(
  +m: C.Plan, +f: C.Floor, +rest: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel, x: Nat,
  ex: {L.count(C.steps_from(m, f, C.Plan.floors(m)), a, b, t) == x : Nat},
  hit: {Nat.is_lt(0n, Nat.add(x, L.count(C.steps(m, rest), a, b, t))) == True{} : Bool},
  ih: {Nat.is_lt(0n, L.count(C.steps(m, rest), a, b, t)) == True{} : Bool} -> {Bool.and(C.has_id(rest, a), C.has_id(C.Plan.floors(m), b)) == True{} : Bool}
) -> {Bool.and(Bool.or(Nat.is_eq(C.Floor.id(f), a), C.has_id(rest, a)), C.has_id(C.Plan.floors(m), b)) == True{} : Bool}:
  match x:
    case 0n:
      or_left_and(Nat.is_eq(C.Floor.id(f), a), C.has_id(rest, a), C.has_id(C.Plan.floors(m), b), ih(hit))
    case 1n+k:
      or_right_and(Nat.is_eq(C.Floor.id(f), a), C.has_id(rest, a), C.has_id(C.Plan.floors(m), b),
        sf_ids(m, f, C.Plan.floors(m), a, b, t,
          pos_tr(1n+k, L.count(C.steps_from(m, f, C.Plan.floors(m)), a, b, t), Equal.sym(Nat, L.count(C.steps_from(m, f, C.Plan.floors(m)), a, b, t), 1n+k, ex), {==})))

def st_ids(+m: C.Plan, fas: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel,
  hit: {Nat.is_lt(0n, L.count(C.steps(m, fas), a, b, t)) == True{} : Bool}
) -> {Bool.and(C.has_id(fas, a), C.has_id(C.Plan.floors(m), b)) == True{} : Bool}:
  match fas:
    case Nil{}:
      Empty.absurd({Bool.and(False{}, C.has_id(C.Plan.floors(m), b)) == True{} : Bool}, clash(hit))
    case Con{+f, +rest}:
      +sf = C.steps_from(m, f, C.Plan.floors(m))
      +sr = C.steps(m, rest)
      st_ids.go(m, f, rest, a, b, t, L.count(sf, a, b, t), {==},
        pos_tr(L.count(List.append(&2, C.Link, sf, sr), a, b, t), Nat.add(L.count(sf, a, b, t), L.count(sr, a, b, t)),
          count_append(sf, sr, a, b, t), hit),
        h => st_ids(m, rest, a, b, t, h))

def jt_ids.go(
  +fs: List<&2, C.Floor>, +s: Nat, +d: Nat, +rest: List<&2, C.Jump>, +a: Nat, +b: Nat, +t: C.Travel, c: Bool,
  +ec: {Bool.and(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), L.travel_same(C.Portal{}, t))) == c : Bool},
  +okj: {Bool.and(Bool.and(C.has_id(fs, s), C.has_id(fs, d)), C.jumps_ok(fs, rest)) == True{} : Bool},
  hit: {Nat.is_lt(0n, Nat.add(L.one_if(c), L.count(C.jumps(rest), a, b, t))) == True{} : Bool},
  ih: {C.jumps_ok(fs, rest) == True{} : Bool} -> {Nat.is_lt(0n, L.count(C.jumps(rest), a, b, t)) == True{} : Bool} -> {Bool.and(C.has_id(fs, a), C.has_id(fs, b)) == True{} : Bool}
) -> {Bool.and(C.has_id(fs, a), C.has_id(fs, b)) == True{} : Bool}:
  match c:
    case True{}:
      +sa = and_l(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), L.travel_same(C.Portal{}, t)), ec)
      +db = and_l(Nat.is_eq(d, b), L.travel_same(C.Portal{}, t), and_r(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), L.travel_same(C.Portal{}, t)), ec))
      %eq_sound(s, a, sa) : {Bool.and(C.has_id(fs, _), C.has_id(fs, b)) == True{} : Bool}
      %eq_sound(d, b, db) : {Bool.and(C.has_id(fs, s), C.has_id(fs, _)) == True{} : Bool}
      and_l(Bool.and(C.has_id(fs, s), C.has_id(fs, d)), C.jumps_ok(fs, rest), okj)
    case False{}:
      ih(and_r(Bool.and(C.has_id(fs, s), C.has_id(fs, d)), C.jumps_ok(fs, rest), okj), hit)

def jt_ids(+fs: List<&2, C.Floor>, js: List<&2, C.Jump>, +a: Nat, +b: Nat, +t: C.Travel,
  +okj: {C.jumps_ok(fs, js) == True{} : Bool},
  hit: {Nat.is_lt(0n, L.count(C.jumps(js), a, b, t)) == True{} : Bool}
) -> {Bool.and(C.has_id(fs, a), C.has_id(fs, b)) == True{} : Bool}:
  match js:
    case Nil{}:
      Empty.absurd({Bool.and(C.has_id(fs, a), C.has_id(fs, b)) == True{} : Bool}, clash(hit))
    case Con{C.Jump{+s, +d}, +rest}:
      jt_ids.go(fs, s, d, rest, a, b, t, Bool.and(Nat.is_eq(s, a), Bool.and(Nat.is_eq(d, b), L.travel_same(C.Portal{}, t))), {==},
        okj, hit, ok2 => h => jt_ids(fs, rest, a, b, t, ok2, h))

def ri.go(
  +p: C.Plan, +fs: List<&2, C.Floor>, +js: List<&2, C.Jump>, +a: Nat, +b: Nat, +t: C.Travel, x: Nat,
  ex: {L.count(C.steps(p, fs), a, b, t) == x : Nat},
  +okj: {C.jumps_ok(fs, js) == True{} : Bool},
  hit: {Nat.is_lt(0n, Nat.add(x, L.count(C.jumps(js), a, b, t))) == True{} : Bool},
  same_floors: {C.Plan.floors(p) == fs : List<&2, C.Floor>}
) -> {Bool.and(C.has_id(fs, a), C.has_id(fs, b)) == True{} : Bool}:
  match x:
    case 0n:
      jt_ids(fs, js, a, b, t, okj, hit)
    case 1n+k:
      %same_floors : {Bool.and(C.has_id(fs, a), C.has_id(_, b)) == True{} : Bool}
      st_ids(p, fs, a, b, t, pos_tr(1n+k, L.count(C.steps(p, fs), a, b, t), Equal.sym(Nat, L.count(C.steps(p, fs), a, b, t), 1n+k, ex), {==}))

law ri:
  for m: C.Plan
  for ok: {C.valid(m) == True{} : Bool}
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  for hit: {Nat.is_lt(0n, L.count(C.connect(m), a, b, t)) == True{} : Bool}
  {Bool.and(C.has_id(C.Plan.floors(m), a), C.has_id(C.Plan.floors(m), b)) == True{} : Bool}

def ri(m, ok, a, b, t, hit):
  match m:
    case C.Plan{+r, +fs, +bs, +js}:
      +p = {C.Plan{r, fs, bs, js} : C.Plan}
      +st = C.steps(p, fs)
      +jt = C.jumps(js)
      +rest = Bool.and(C.boundaries_ok(fs, bs), C.jumps_ok(fs, js))
      ri.go(p, fs, js, a, b, t, L.count(st, a, b, t), {==},
        and_r(C.boundaries_ok(fs, bs), C.jumps_ok(fs, js), and_r(C.floors_ok(fs), rest, ok)),
        pos_tr(L.count(List.append(&2, C.Link, st, jt), a, b, t), Nat.add(L.count(st, a, b, t), L.count(jt, a, b, t)),
          count_append(st, jt, a, b, t), hit),
        {==})

def L.reference_integrity(m, ok, a, b, t, hit):
  +a2 = a
  +b2 = b
  +t2 = t
  ri(m, ok, a2, b2, t2, hit)

# Reciprocity
# -----------

law or_comm:
  for a: Bool
  for b: Bool
  {Bool.or(a, b) == Bool.or(b, a) : Bool}

def or_comm(a, b):
  match a b:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

law travel_sym:
  for +x: Maybe<&2, C.Face>
  for +y: Maybe<&2, C.Face>
  {C.travel(x, y) == C.travel(y, x) : Maybe<&2, C.Travel>}

def travel_sym(x, y):
  +wx = C.is_wall(x)
  +wy = C.is_wall(y)
  +dx = C.is_door(x)
  +dy = C.is_door(y)
  %or_comm(wx, wy) : {C.travel.pick(Bool.or(wx, wy), Bool.or(dx, dy)) == C.travel.pick(_, Bool.or(dy, dx)) : Maybe<&2, C.Travel>}
  %or_comm(dx, dy) : {C.travel.pick(Bool.or(wx, wy), Bool.or(dx, dy)) == C.travel.pick(Bool.or(wx, wy), _) : Maybe<&2, C.Travel>}
  {==}

law opp_opp:
  for s: C.Side
  {C.opposite(C.opposite(s)) == s : C.Side}

def opp_opp(s):
  match s:
    case C.North{}:
      {==}
    case C.East{}:
      {==}
    case C.South{}:
      {==}
    case C.West{}:
      {==}

law side_sym:
  for +m: C.Plan
  for +f: C.Floor
  for +g: C.Floor
  for +s: C.Side
  for ok: Bool
  {C.step.side(m, f, g, Some{s}, ok) == C.step.side(m, g, f, Some{C.opposite(s)}, ok) : Maybe<&2, C.Travel>}

def side_sym(m, f, g, s, ok):
  match ok:
    case False{}:
      {==}
    case True{}:
      +x = C.face_on(m, C.Plan.boundaries(m), C.edge(f, s))
      +y = C.face_on(m, C.Plan.boundaries(m), C.edge(g, C.opposite(s)))
      %Equal.sym(C.Side, C.opposite(C.opposite(s)), s, opp_opp(s)) : {C.travel(x, y) == C.travel(y, C.face_on(m, C.Plan.boundaries(m), C.edge(f, _))) : Maybe<&2, C.Travel>}
      travel_sym(x, y)

law side_none:
  for +m: C.Plan
  for +f: C.Floor
  for +g: C.Floor
  for ok: Bool
  {C.step.side(m, f, g, None{}, ok) == None{} : Maybe<&2, C.Travel>}

def side_none(m, f, g, ok):
  match ok:
    case False{}:
      {==}
    case True{}:
      {==}

def side_clash(-s: C.Side, e: {None{} == Some{s} : Maybe<&2, C.Side>}) -> Empty:
  clash(Equal.cong(Maybe<&2, C.Side>, Bool, mm => Maybe.is_some(&2, C.Side, mm), None{}, Some{s}, e))

law step_sym.none:
  for +m: C.Plan
  for +f: C.Floor
  for +g: C.Floor
  for +ok: Bool
  for e1: {C.side_to(f, g) == None{} : Maybe<&2, C.Side>}
  for sd: Maybe<&2, C.Side>
  for e2: {C.side_to(g, f) == sd : Maybe<&2, C.Side>}
  {C.step.side(m, f, g, None{}, ok) == C.step.side(m, g, f, sd, ok) : Maybe<&2, C.Travel>}

def step_sym.none(m, f, g, ok, e1, sd, e2):
  match sd:
    case None{}:
      Equal.trans(Maybe<&2, C.Travel>, C.step.side(m, f, g, None{}, ok), None{}, C.step.side(m, g, f, None{}, ok),
        side_none(m, f, g, ok), Equal.sym(Maybe<&2, C.Travel>, C.step.side(m, g, f, None{}, ok), None{}, side_none(m, g, f, ok)))
    case Some{s}:
      Empty.absurd({C.step.side(m, f, g, None{}, ok) == C.step.side(m, g, f, Some{s}, ok) : Maybe<&2, C.Travel>},
        side_clash(C.opposite(s), Equal.trans(Maybe<&2, C.Side>, None{}, C.side_to(f, g), Some{C.opposite(s)},
          Equal.sym(Maybe<&2, C.Side>, C.side_to(f, g), None{}, e1), L.opposite_reverses(g, f, s, e2))))

law step_sym.go:
  for +m: C.Plan
  for +f: C.Floor
  for +g: C.Floor
  for +ok: Bool
  for sd: Maybe<&2, C.Side>
  for e1: {C.side_to(f, g) == sd : Maybe<&2, C.Side>}
  {C.step.side(m, f, g, sd, ok) == C.step.side(m, g, f, C.side_to(g, f), ok) : Maybe<&2, C.Travel>}

def step_sym.go(m, f, g, ok, sd, e1):
  match sd:
    case None{}:
      step_sym.none(m, f, g, ok, e1, C.side_to(g, f), {==})
    case Some{+s}:
      %Equal.sym(Maybe<&2, C.Side>, C.side_to(g, f), Some{C.opposite(s)}, L.opposite_reverses(f, g, s, e1)) : {C.step.side(m, f, g, Some{s}, ok) == C.step.side(m, g, f, _, ok) : Maybe<&2, C.Travel>}
      side_sym(m, f, g, s, ok)

law step_sym:
  for +m: C.Plan
  for +f: C.Floor
  for +g: C.Floor
  {C.step(m, f, g) == C.step(m, g, f) : Maybe<&2, C.Travel>}

def step_sym(m, f, g):
  +lf = C.Floor.level(f)
  +lg = C.Floor.level(g)
  +r = C.Plan.reach(m)
  %L.dist_sym(lf, lg) : {C.step(m, f, g) == C.step.side(m, g, f, C.side_to(g, f), Nat.is_le(_, r)) : Maybe<&2, C.Travel>}
  step_sym.go(m, f, g, Nat.is_le(C.dist(lf, lg), r), C.side_to(f, g), {==})

law and_swap3:
  for p: Bool
  for q: Bool
  for -r: Bool
  {Bool.and(p, Bool.and(q, r)) == Bool.and(q, Bool.and(p, r)) : Bool}

def and_swap3(p, q, r):
  match p q:
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}

law one_swap:
  for +m: C.Plan
  for +f: C.Floor
  for +g: C.Floor
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.pair_count.one(m, f, g, a, b, t) == L.pair_count.one(m, g, f, b, a, t) : Nat}

def one_swap(m, f, g, a, b, t):
  +ia = Nat.is_eq(C.Floor.id(f), a)
  +ib = Nat.is_eq(C.Floor.id(g), b)
  +x = L.travel_is(C.step(m, f, g), t)
  %step_sym(m, f, g) : {L.one_if(Bool.and(ia, Bool.and(ib, x))) == L.one_if(Bool.and(ib, Bool.and(ia, L.travel_is(_, t)))) : Nat}
  %and_swap3(ia, ib, x) : {L.one_if(Bool.and(ia, Bool.and(ib, x))) == L.one_if(_) : Nat}
  {==}

# Pairs counted row by row: each fa against every fb.
def rows(+m: C.Plan, fas: List<&2, C.Floor>, +fbs: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel) -> Nat:
  match fas:
    case Nil{}:
      0n
    case Con{+f, r}:
      Nat.add(L.pair_count.from(m, f, fbs, a, b, t), rows(m, r, fbs, a, b, t))

def col(+m: C.Plan, +g: C.Floor, fas: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel) -> Nat:
  match fas:
    case Nil{}:
      0n
    case Con{+f, r}:
      Nat.add(L.pair_count.one(m, f, g, a, b, t), col(m, g, r, a, b, t))

# The same pairs counted column by column.
def cols(+m: C.Plan, +fas: List<&2, C.Floor>, fbs: List<&2, C.Floor>, +a: Nat, +b: Nat, +t: C.Travel) -> Nat:
  match fbs:
    case Nil{}:
      0n
    case Con{+g, r}:
      Nat.add(col(m, g, fas, a, b, t), cols(m, fas, r, a, b, t))

law left_swap:
  for +x: Nat
  for +y: Nat
  for +z: Nat
  {Nat.add(x, Nat.add(y, z)) == Nat.add(y, Nat.add(x, z)) : Nat}

def left_swap(x, y, z):
  Equal.trans(Nat, Nat.add(x, Nat.add(y, z)), Nat.add(Nat.add(x, y), z), Nat.add(y, Nat.add(x, z)),
    add_assoc(x, y, z),
    Equal.trans(Nat, Nat.add(Nat.add(x, y), z), Nat.add(Nat.add(y, x), z), Nat.add(y, Nat.add(x, z)),
      Equal.cong(Nat, Nat, n => Nat.add(n, z), Nat.add(x, y), Nat.add(y, x), add_comm(x, y)),
      Equal.sym(Nat, Nat.add(y, Nat.add(x, z)), Nat.add(Nat.add(y, x), z), add_assoc(y, x, z))))

law swap4:
  for +a: Nat
  for +b: Nat
  for +c: Nat
  for +d: Nat
  {Nat.add(Nat.add(a, b), Nat.add(c, d)) == Nat.add(Nat.add(a, c), Nat.add(b, d)) : Nat}

def swap4(a, b, c, d):
  %add_assoc(a, b, Nat.add(c, d)) : {_ == Nat.add(Nat.add(a, c), Nat.add(b, d)) : Nat}
  %add_assoc(a, c, Nat.add(b, d)) : {Nat.add(a, Nat.add(b, Nat.add(c, d))) == _ : Nat}
  %left_swap(b, c, d) : {Nat.add(a, Nat.add(b, Nat.add(c, d))) == Nat.add(a, _) : Nat}
  {==}

law pc_rows:
  for +m: C.Plan
  for fas: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.pair_count(m, fas, a, b, t) == rows(m, fas, C.Plan.floors(m), a, b, t) : Nat}

def pc_rows(m, fas, a, b, t):
  match fas:
    case Nil{}:
      {==}
    case Con{+f, +r}:
      %pc_rows(m, r, a, b, t) : {Nat.add(L.pair_count.from(m, f, C.Plan.floors(m), a, b, t), L.pair_count(m, r, a, b, t))
        == Nat.add(L.pair_count.from(m, f, C.Plan.floors(m), a, b, t), _) : Nat}
      {==}

law rows_nil:
  for +m: C.Plan
  for fas: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {rows(m, fas, Nil{}, a, b, t) == 0n : Nat}

def rows_nil(m, fas, a, b, t):
  match fas:
    case Nil{}:
      {==}
    case Con{+f, +r}:
      rows_nil(m, r, a, b, t)

law split_rows:
  for +m: C.Plan
  for fas: List<&2, C.Floor>
  for +g: C.Floor
  for +gs: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {rows(m, fas, g <> gs, a, b, t) == Nat.add(col(m, g, fas, a, b, t), rows(m, fas, gs, a, b, t)) : Nat}

def split_rows(m, fas, g, gs, a, b, t):
  match fas:
    case Nil{}:
      {==}
    case Con{+f, +r}:
      +o = L.pair_count.one(m, f, g, a, b, t)
      +fr = L.pair_count.from(m, f, gs, a, b, t)
      +c = col(m, g, r, a, b, t)
      +d = rows(m, r, gs, a, b, t)
      +lhs = Nat.add(Nat.add(o, fr), rows(m, r, g <> gs, a, b, t))
      %swap4(o, fr, c, d) : {lhs == _ : Nat}
      %split_rows(m, r, g, gs, a, b, t) : {lhs == Nat.add(Nat.add(o, fr), _) : Nat}
      {==}

law fubini:
  for +m: C.Plan
  for +fas: List<&2, C.Floor>
  for fbs: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {rows(m, fas, fbs, a, b, t) == cols(m, fas, fbs, a, b, t) : Nat}

def fubini(m, fas, fbs, a, b, t):
  match fbs:
    case Nil{}:
      rows_nil(m, fas, a, b, t)
    case Con{+g, +gs}:
      %fubini(m, fas, gs, a, b, t) : {rows(m, fas, g <> gs, a, b, t) == Nat.add(col(m, g, fas, a, b, t), _) : Nat}
      split_rows(m, fas, g, gs, a, b, t)

law col_sym:
  for +m: C.Plan
  for +g: C.Floor
  for fas: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {col(m, g, fas, a, b, t) == L.pair_count.from(m, g, fas, b, a, t) : Nat}

def col_sym(m, g, fas, a, b, t):
  match fas:
    case Nil{}:
      {==}
    case Con{+f, +r}:
      +lhs = Nat.add(L.pair_count.one(m, f, g, a, b, t), col(m, g, r, a, b, t))
      %col_sym(m, g, r, a, b, t) : {lhs == Nat.add(L.pair_count.one(m, g, f, b, a, t), _) : Nat}
      %one_swap(m, f, g, a, b, t) : {lhs == Nat.add(_, col(m, g, r, a, b, t)) : Nat}
      {==}

law cols_sym:
  for +m: C.Plan
  for +fas: List<&2, C.Floor>
  for fbs: List<&2, C.Floor>
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {cols(m, fas, fbs, a, b, t) == rows(m, fbs, fas, b, a, t) : Nat}

def cols_sym(m, fas, fbs, a, b, t):
  match fbs:
    case Nil{}:
      {==}
    case Con{+g, +r}:
      +lhs = Nat.add(col(m, g, fas, a, b, t), cols(m, fas, r, a, b, t))
      %cols_sym(m, fas, r, a, b, t) : {lhs == Nat.add(L.pair_count.from(m, g, fas, b, a, t), _) : Nat}
      %col_sym(m, g, fas, a, b, t) : {lhs == Nat.add(_, cols(m, fas, r, a, b, t)) : Nat}
      {==}

law pc_sym:
  for +m: C.Plan
  for +a: Nat
  for +b: Nat
  for +t: C.Travel
  {L.pair_count(m, C.Plan.floors(m), a, b, t) == L.pair_count(m, C.Plan.floors(m), b, a, t) : Nat}

def pc_sym(m, a, b, t):
  +fs = C.Plan.floors(m)
  +r1 = rows(m, fs, fs, a, b, t)
  +c1 = cols(m, fs, fs, a, b, t)
  +r2 = rows(m, fs, fs, b, a, t)
  Equal.trans(Nat, L.pair_count(m, fs, a, b, t), r1, L.pair_count(m, fs, b, a, t), pc_rows(m, fs, a, b, t),
    Equal.trans(Nat, r1, c1, L.pair_count(m, fs, b, a, t), fubini(m, fs, fs, a, b, t),
      Equal.trans(Nat, c1, r2, L.pair_count(m, fs, b, a, t), cols_sym(m, fs, fs, a, b, t),
        Equal.sym(Nat, L.pair_count(m, fs, b, a, t), r2, pc_rows(m, fs, b, a, t)))))

def L.reciprocal(m, a, b, t, walk):
  +m2 = m
  +a2 = a
  +b2 = b
  +t2 = t
  +w = walk
  +fs = C.Plan.floors(m2)
  Equal.trans(Nat, L.count(C.connect(m2), a2, b2, t2), L.pair_count(m2, fs, a2, b2, t2), L.count(C.connect(m2), b2, a2, t2),
    bridge(m2, a2, b2, t2, w),
    Equal.trans(Nat, L.pair_count(m2, fs, a2, b2, t2), L.pair_count(m2, fs, b2, a2, t2), L.count(C.connect(m2), b2, a2, t2),
      pc_sym(m2, a2, b2, t2),
      Equal.sym(Nat, L.count(C.connect(m2), b2, a2, t2), L.pair_count(m2, fs, b2, a2, t2), bridge(m2, b2, a2, t2, w))))

# Headings modulo 32
# ------------------

# Nat.mod by 32 counts up from 0 and wraps after 31. bump.go(r, k) is 0
# when r is k and r + 1 otherwise; it uses r once, so iterating it stays small.
def bump.nz(n: Nat) -> Nat:
  match n:
    case 0n:
      0n
    case 1n+p:
      2n+p

def bump.go(r: Nat, k: Nat) -> Nat:
  match r k:
    case 0n 0n:
      0n
    case 0n 1n+q:
      1n
    case 1n+p 0n:
      2n+p
    case 1n+p 1n+q:
      bump.nz(bump.go(p, q))

def bump(r: Nat) -> Nat:
  bump.go(r, 31n)

def iter(n: Nat, +r: Nat) -> Nat:
  match n:
    case 0n:
      r
    case 1n+p:
      iter(p, bump(r))

def md(x: Nat) -> Nat:
  Nat.mod(x, 32n)

def pred(n: Nat) -> Nat:
  match n:
    case 0n:
      0n
    case 1n+p:
      p

law never_above:
  for +m: Nat
  for k: Nat
  for e: {1n+Nat.add(m, k) == k : Nat}
  {0n == 1n : Nat}

def never_above(m, k, e):
  match k:
    case 0n:
      Empty.absurd({0n == 1n : Nat}, clash(Equal.cong(Nat, Bool, n => Nat.is_eq(n, 0n), 1n+Nat.add(m, 0n), 0n, e)))
    case 1n+q:
      never_above(m, q, Equal.cong(Nat, Nat, n => pred(n), 2n+Nat.add(m, q), 1n+q,
        Equal.trans(Nat, 2n+Nat.add(m, q), 1n+Nat.add(m, 1n+q), 1n+q,
          Equal.cong(Nat, Nat, n => 1n+n, 1n+Nat.add(m, q), Nat.add(m, 1n+q), Equal.sym(Nat, Nat.add(m, 1n+q), 1n+Nat.add(m, q), add_succ(m, q))),
          e)))

def zero_one(e: {0n == 1n : Nat}) -> Empty:
  clash(Equal.cong(Nat, Bool, n => Nat.is_eq(n, 1n), 0n, 1n, e))

law no_wrap:
  for +m: Nat
  for +r: Nat
  for e: {1n+Nat.add(m, r) == 31n : Nat}
  {Nat.is_eq(r, 31n) == False{} : Bool}

def no_wrap(m, r, e):
  not_true(Nat.is_eq(r, 31n), h => zero_one(never_above(m, 31n,
    Equal.trans(Nat, 1n+Nat.add(m, 31n), 1n+Nat.add(m, r), 31n,
      Equal.cong(Nat, Nat, x => 1n+Nat.add(m, x), 31n, r, Equal.sym(Nat, r, 31n, eq_sound(r, 31n, h))), e))))

law bump_go_no:
  for r: Nat
  for k: Nat
  for e: {Nat.is_eq(r, k) == False{} : Bool}
  {bump.go(r, k) == 1n+r : Nat}

def bump_go_no(r, k, e):
  match r k:
    case 0n 0n:
      Empty.absurd({0n == 1n : Nat}, clash2(e))
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      %Equal.sym(Nat, bump.go(p, q), 1n+p, bump_go_no(p, q, e)) : {bump.nz(_) == 2n+p : Nat}
      {==}

law bump_no:
  for r: Nat
  for e: {Nat.is_eq(r, 31n) == False{} : Bool}
  {bump(r) == 1n+r : Nat}

def bump_no(r, e):
  bump_go_no(r, 31n, e)

law go_iter:
  for n: Nat
  for +m: Nat
  for +d: Nat
  for +r: Nat
  for +inv: {Nat.add(m, r) == 31n : Nat}
  {Pair.snd(Nat, Nat, Nat.divmod.go(n, m, d, r)) == iter(n, r) : Nat}

def go_iter(n, m, d, r, inv):
  match n m:
    case 0n _:
      {==}
    case 1n+p 0n:
      %Equal.sym(Nat, bump(r), 0n,
        Equal.trans(Nat, bump(r), bump(31n), 0n, Equal.cong(Nat, Nat, x => bump(x), r, 31n, inv), {==})) : {Pair.snd(Nat, Nat, Nat.divmod.go(p, r, 1n+d, 0n)) == iter(p, _) : Nat}
      go_iter(p, r, 1n+d, 0n, Equal.trans(Nat, Nat.add(r, 0n), r, 31n, add_zero(r), inv))
    case 1n+p 1n+q:
      %Equal.sym(Nat, bump(r), 1n+r, bump_no(r, no_wrap(q, r, inv))) : {Pair.snd(Nat, Nat, Nat.divmod.go(p, q, d, 1n+r)) == iter(p, _) : Nat}
      go_iter(p, q, d, 1n+r, Equal.trans(Nat, Nat.add(q, 1n+r), 1n+Nat.add(q, r), 31n, add_succ(q, r), inv))

law md_iter:
  for x: Nat
  {md(x) == iter(x, 0n) : Nat}

def md_iter(x):
  go_iter(x, 31n, 0n, 0n, {==})

law iter_bump:
  for n: Nat
  for +r: Nat
  {iter(n, bump(r)) == bump(iter(n, r)) : Nat}

def iter_bump(n, r):
  match n:
    case 0n:
      {==}
    case 1n+p:
      iter_bump(p, bump(r))

law md_succ:
  for +x: Nat
  {md(1n+x) == bump(md(x)) : Nat}

def md_succ(x):
  Equal.trans(Nat, md(1n+x), iter(x, bump(0n)), bump(md(x)), md_iter(1n+x),
    Equal.trans(Nat, iter(x, bump(0n)), bump(iter(x, 0n)), bump(md(x)), iter_bump(x, 0n),
      Equal.cong(Nat, Nat, v => bump(v), iter(x, 0n), md(x), Equal.sym(Nat, md(x), iter(x, 0n), md_iter(x)))))

law lt_zero:
  for p: Nat
  {Nat.is_lt(p, 0n) == False{} : Bool}

def lt_zero(p):
  match p:
    case 0n:
      {==}
    case 1n+q:
      {==}

law lt_step:
  for r: Nat
  for k: Nat
  for h1: {Nat.is_lt(r, 1n+k) == True{} : Bool}
  for h2: {Nat.is_eq(r, k) == False{} : Bool}
  {Nat.is_lt(r, k) == True{} : Bool}

def lt_step(r, k, h1, h2):
  match r k:
    case 0n 0n:
      Empty.absurd({Nat.is_lt(0n, 0n) == True{} : Bool}, clash2(h2))
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      Empty.absurd({Nat.is_lt(1n+p, 0n) == True{} : Bool},
        clash(Equal.trans(Bool, False{}, Nat.is_lt(p, 0n), True{}, Equal.sym(Bool, Nat.is_lt(p, 0n), False{}, lt_zero(p)), h1)))
    case 1n+p 1n+q:
      lt_step(p, q, h1, h2)

law bump_lt.go:
  for +r: Nat
  for hit: Bool
  for +e: {Nat.is_eq(r, 31n) == hit : Bool}
  for h: {Nat.is_lt(r, 32n) == True{} : Bool}
  {Nat.is_lt(bump(r), 32n) == True{} : Bool}

def bump_lt.go(r, hit, e, h):
  match hit:
    case True{}:
      %Equal.sym(Nat, r, 31n, eq_sound(r, 31n, e)) : {Nat.is_lt(bump(_), 32n) == True{} : Bool}
      {==}
    case False{}:
      %Equal.sym(Nat, bump(r), 1n+r, bump_no(r, e)) : {Nat.is_lt(_, 32n) == True{} : Bool}
      lt_step(r, 31n, h, e)

law bump_lt:
  for +r: Nat
  for h: {Nat.is_lt(r, 32n) == True{} : Bool}
  {Nat.is_lt(bump(r), 32n) == True{} : Bool}

def bump_lt(r, h):
  bump_lt.go(r, Nat.is_eq(r, 31n), {==}, h)

law iter_lt:
  for n: Nat
  for +r: Nat
  for h: {Nat.is_lt(r, 32n) == True{} : Bool}
  {Nat.is_lt(iter(n, r), 32n) == True{} : Bool}

def iter_lt(n, r, h):
  match n:
    case 0n:
      h
    case 1n+p:
      iter_lt(p, bump(r), bump_lt(r, h))

law md_lt:
  for +x: Nat
  {Nat.is_lt(md(x), 32n) == True{} : Bool}

def md_lt(x):
  %Equal.sym(Nat, md(x), iter(x, 0n), md_iter(x)) : {Nat.is_lt(_, 32n) == True{} : Bool}
  iter_lt(x, 0n, {==})

law lt_ne:
  for r: Nat
  for k: Nat
  for h: {Nat.is_lt(r, k) == True{} : Bool}
  {Nat.is_eq(r, k) == False{} : Bool}

def lt_ne(r, k, h):
  match r k:
    case 0n 0n:
      Empty.absurd({Nat.is_eq(0n, 0n) == False{} : Bool}, clash(h))
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      lt_ne(p, q, h)

law lt_mono:
  for r: Nat
  for k: Nat
  for h: {Nat.is_lt(r, k) == True{} : Bool}
  {Nat.is_lt(r, 1n+k) == True{} : Bool}

def lt_mono(r, k, h):
  match r k:
    case 0n _:
      {==}
    case 1n+p 0n:
      Empty.absurd({Nat.is_lt(1n+p, 1n) == True{} : Bool}, clash(h))
    case 1n+p 1n+q:
      lt_mono(p, q, h)

law iter_small:
  for +r: Nat
  for +h: {Nat.is_lt(r, 32n) == True{} : Bool}
  {iter(r, 0n) == r : Nat}

def iter_small(r, h):
  match r:
    case 0n:
      {==}
    case 1n+p:
      +b = bump(iter(p, 0n))
      Equal.trans(Nat, iter(p, 1n), b, 1n+p, iter_bump(p, 0n),
        Equal.trans(Nat, b, bump(p), 1n+p,
          Equal.cong(Nat, Nat, v => bump(v), iter(p, 0n), p, iter_small(p, lt_mono(p, 31n, h))),
          bump_no(p, lt_ne(p, 31n, h))))

law md_md:
  for +x: Nat
  {md(md(x)) == md(x) : Nat}

def md_md(x):
  Equal.trans(Nat, md(md(x)), iter(md(x), 0n), md(x), md_iter(md(x)), iter_small(md(x), md_lt(x)))

law iter_add:
  for x: Nat
  for +k: Nat
  for +r: Nat
  {iter(Nat.add(x, k), r) == iter(k, iter(x, r)) : Nat}

def iter_add(x, k, r):
  match x:
    case 0n:
      {==}
    case 1n+p:
      iter_add(p, k, bump(r))

law iter32:
  for +r: Nat
  for +h: {Nat.is_lt(r, 32n) == True{} : Bool}
  {iter(32n, r) == r : Nat}

def iter32(r, h):
  +small = iter_small(r, h)
  %small : {iter(32n, _) == r : Nat}
  %iter_add(r, 32n, 0n) : {_ == r : Nat}
  %add_comm(32n, r) : {iter(_, 0n) == r : Nat}
  small

law md_32:
  for +x: Nat
  {md(Nat.add(x, 32n)) == md(x) : Nat}

def md_32(x):
  Equal.trans(Nat, md(Nat.add(x, 32n)), iter(32n, iter(x, 0n)), md(x),
    Equal.trans(Nat, md(Nat.add(x, 32n)), iter(Nat.add(x, 32n), 0n), iter(32n, iter(x, 0n)), md_iter(Nat.add(x, 32n)), iter_add(x, 32n, 0n)),
    Equal.trans(Nat, iter(32n, iter(x, 0n)), iter(32n, md(x)), md(x),
      Equal.cong(Nat, Nat, v => iter(32n, v), iter(x, 0n), md(x), Equal.sym(Nat, md(x), iter(x, 0n), md_iter(x))),
      iter32(md(x), md_lt(x))))

def L.turn_range(h, t):
  match t:
    case C.Pos{n}:
      md_lt(Nat.add(h, n))
    case C.Neg{n}:
      md_lt(Nat.add(h, Nat.sub(32n, md(1n+n))))

law lt_le:
  for q: Nat
  for k: Nat
  for h: {Nat.is_lt(q, 1n+k) == True{} : Bool}
  {Nat.is_le(q, k) == True{} : Bool}

def lt_le(q, k, h):
  match q k:
    case 0n _:
      le_zero(k)
    case 1n+p 0n:
      Empty.absurd({Nat.is_le(1n+p, 0n) == True{} : Bool},
        clash(Equal.trans(Bool, False{}, Nat.is_lt(p, 0n), True{}, Equal.sym(Bool, Nat.is_lt(p, 0n), False{}, lt_zero(p)), h)))
    case 1n+p 1n+j:
      lt_le(p, j, h)

law sub_succ:
  for a: Nat
  for b: Nat
  for le: {Nat.is_le(b, a) == True{} : Bool}
  {Nat.sub(1n+a, b) == 1n+Nat.sub(a, b) : Nat}

def sub_succ(a, b, le):
  match a b:
    case _ 0n:
      Equal.cong(Nat, Nat, n => 1n+n, a, Nat.sub(a, 0n), Equal.sym(Nat, Nat.sub(a, 0n), a, sub_zero(a)))
    case 0n 1n+q:
      Empty.absurd({Nat.sub(1n, 1n+q) == 1n : Nat}, clash(le))
    case 1n+p 1n+q:
      sub_succ(p, q, le)

law tsn.go:
  for +h: Nat
  for +q: Nat
  for k: Bool
  for +ek: {Nat.is_eq(q, 31n) == k : Bool}
  for +lt: {Nat.is_lt(q, 32n) == True{} : Bool}
  {md(Nat.add(h, Nat.sub(32n, q))) == bump(md(Nat.add(h, Nat.sub(32n, bump(q))))) : Nat}

def tsn.go(h, q, k, ek, lt):
  match k:
    case True{}:
      %Equal.sym(Nat, q, 31n, eq_sound(q, 31n, ek)) : {md(Nat.add(h, Nat.sub(32n, _))) == bump(md(Nat.add(h, Nat.sub(32n, bump(_))))) : Nat}
      Equal.trans(Nat, md(Nat.add(h, 1n)), md(1n+h), bump(md(Nat.add(h, 32n))),
        Equal.cong(Nat, Nat, z => md(z), Nat.add(h, 1n), 1n+h,
          Equal.trans(Nat, Nat.add(h, 1n), 1n+Nat.add(h, 0n), 1n+h, add_succ(h, 0n),
            Equal.cong(Nat, Nat, z => 1n+z, Nat.add(h, 0n), h, add_zero(h)))),
        Equal.trans(Nat, md(1n+h), bump(md(h)), bump(md(Nat.add(h, 32n))), md_succ(h),
          Equal.cong(Nat, Nat, z => bump(z), md(h), md(Nat.add(h, 32n)), Equal.sym(Nat, md(Nat.add(h, 32n)), md(h), md_32(h)))))
    case False{}:
      %Equal.sym(Nat, bump(q), 1n+q, bump_no(q, ek)) : {md(Nat.add(h, Nat.sub(32n, q))) == bump(md(Nat.add(h, Nat.sub(32n, _)))) : Nat}
      +s = Nat.sub(31n, q)
      Equal.trans(Nat, md(Nat.add(h, Nat.sub(32n, q))), md(Nat.add(h, 1n+s)), bump(md(Nat.add(h, s))),
        Equal.cong(Nat, Nat, z => md(Nat.add(h, z)), Nat.sub(32n, q), 1n+s, sub_succ(31n, q, lt_le(q, 31n, lt))),
        Equal.trans(Nat, md(Nat.add(h, 1n+s)), md(1n+Nat.add(h, s)), bump(md(Nat.add(h, s))),
          Equal.cong(Nat, Nat, z => md(z), Nat.add(h, 1n+s), 1n+Nat.add(h, s), add_succ(h, s)),
          md_succ(Nat.add(h, s))))

law turn_succ.go:
  for +h: Nat
  for +t: C.Int
  {C.turn(h, C.Int.succ(t)) == md(1n+C.turn(h, t)) : Nat}

def turn_succ.go(h, t):
  match t:
    case C.Pos{+n}:
      +y = Nat.add(h, n)
      Equal.trans(Nat, md(Nat.add(h, 1n+n)), bump(md(y)), md(1n+md(y)),
        Equal.trans(Nat, md(Nat.add(h, 1n+n)), md(1n+y), bump(md(y)),
          Equal.cong(Nat, Nat, z => md(z), Nat.add(h, 1n+n), 1n+y, add_succ(h, n)), md_succ(y)),
        Equal.sym(Nat, md(1n+md(y)), bump(md(y)),
          Equal.trans(Nat, md(1n+md(y)), bump(md(md(y))), bump(md(y)), md_succ(md(y)),
            Equal.cong(Nat, Nat, z => bump(z), md(md(y)), md(y), md_md(y)))))
    case C.Neg{0n}:
      +y = Nat.add(h, 31n)
      Equal.trans(Nat, md(Nat.add(h, 0n)), md(h), md(1n+md(y)),
        Equal.cong(Nat, Nat, z => md(z), Nat.add(h, 0n), h, add_zero(h)),
        Equal.trans(Nat, md(h), md(Nat.add(h, 32n)), md(1n+md(y)), Equal.sym(Nat, md(Nat.add(h, 32n)), md(h), md_32(h)),
          Equal.trans(Nat, md(Nat.add(h, 32n)), bump(md(y)), md(1n+md(y)),
            Equal.trans(Nat, md(Nat.add(h, 32n)), md(1n+y), bump(md(y)),
              Equal.cong(Nat, Nat, z => md(z), Nat.add(h, 32n), 1n+y, add_succ(h, 31n)), md_succ(y)),
            Equal.sym(Nat, md(1n+md(y)), bump(md(y)),
              Equal.trans(Nat, md(1n+md(y)), bump(md(md(y))), bump(md(y)), md_succ(md(y)),
                Equal.cong(Nat, Nat, z => bump(z), md(md(y)), md(y), md_md(y)))))))
    case C.Neg{1n+n}:
      +q = md(1n+n)
      +y = Nat.add(h, Nat.sub(32n, md(2n+n)))
      +w = bump(md(Nat.add(h, Nat.sub(32n, bump(q)))))
      Equal.trans(Nat, md(Nat.add(h, Nat.sub(32n, q))), w, md(1n+md(y)),
        tsn.go(h, q, Nat.is_eq(q, 31n), {==}, md_lt(1n+n)),
        Equal.sym(Nat, md(1n+md(y)), w,
          Equal.trans(Nat, md(1n+md(y)), bump(md(md(y))), w, md_succ(md(y)),
            Equal.trans(Nat, bump(md(md(y))), bump(md(y)), w, Equal.cong(Nat, Nat, z => bump(z), md(md(y)), md(y), md_md(y)),
              Equal.cong(Nat, Nat, z => bump(md(Nat.add(h, Nat.sub(32n, z)))), md(2n+n), bump(q), md_succ(1n+n))))))

def L.turn_succ(h, t):
  +h2 = h
  +t2 = t
  turn_succ.go(h2, t2)
