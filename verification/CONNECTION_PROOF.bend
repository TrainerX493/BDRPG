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
